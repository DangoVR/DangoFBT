use std::collections::BTreeMap;

use dangofbt_domain::{
    DongleHardwareMeta, HardwareTrackerId, RoutingOutput, SkeletonProportions, TrackerHardwareMeta,
};
#[cfg(not(any(target_os = "android", target_os = "ios")))]
use dangofbt_host::serial_console::{
    SerialConsoleSnapshot, SerialDeviceKind, SerialLineEntry, SerialPortInfo, SerialSystemEvent,
};
use dangofbt_host::{
    AutoBonePhase, AutoBoneStatusSnapshot, DiscoveredOfficialConfig, FirmwareJobSnapshot,
    FirmwareTargetInfo, FirmwareTargetMethod, FirmwareTransferStage, OfficialImportMode,
    OfficialImportResult, VrcSpineMode, VrcWarningReport, VrcWarningValue,
};
use dangofbt_native_core::ui_prefs::{BONE_DISPLAY_ORDER, autobone_failure_str, recording_cue};
use dangofbt_solver::{
    AutoBoneAvailability, AutoBoneRecordingSubPhase, AutoBoneResult, BoneSupport,
    HeightCalibrationStatus, ResetLifecycle, StepMountingStatus, StepProgress,
};
use dangofbt_state::{
    DongleConfig, OfficialConfigKind, OfficialImportSummary, RoutingCell, TrackerConfig,
};
use nsh_core::JsonValue;
use serde_json::{Map, json};

use super::wire::wire_object;

#[cfg(not(any(target_os = "android", target_os = "ios")))]
#[derive(Debug, Default)]
pub(super) struct SerialDeviceMatchIndex {
    /// Uppercase USB serial -> (canonical DongleId, preferred display name if any).
    pub(super) dongles: BTreeMap<String, (String, Option<String>)>,
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
fn serial_device_kind_str(kind: SerialDeviceKind) -> &'static str {
    match kind {
        SerialDeviceKind::EspBridge => "esp-bridge",
        SerialDeviceKind::SlimeNrfReceiver => "slimenrf-receiver",
        SerialDeviceKind::SlimeNrfTracker => "slimenrf-tracker",
        SerialDeviceKind::NativeUsbNrf => "native-nrf",
        SerialDeviceKind::Other => "other",
    }
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
fn serial_kind_display_name(kind: SerialDeviceKind) -> &'static str {
    match kind {
        SerialDeviceKind::SlimeNrfReceiver => "SlimeNRF Receiver",
        SerialDeviceKind::SlimeNrfTracker => "SlimeNRF Tracker",
        SerialDeviceKind::NativeUsbNrf => "Native nRF USB",
        SerialDeviceKind::EspBridge => "ESP serial bridge",
        SerialDeviceKind::Other => "USB Serial",
    }
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
fn short_serial_suffix(serial: &str) -> &str {
    let trimmed = serial.trim();
    if trimmed.len() <= 10 {
        return trimmed;
    }
    let start = trimmed
        .char_indices()
        .rev()
        .nth(7)
        .map_or(0, |(idx, _)| idx);
    &trimmed[start..]
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
fn port_json(
    port: SerialPortInfo,
    matches: &SerialDeviceMatchIndex,
    log_counts: &BTreeMap<String, usize>,
    online: bool,
) -> JsonValue {
    let log_count = log_counts.get(&port.id).copied().unwrap_or(0);
    let matched = port
        .serial_number
        .as_deref()
        .and_then(|sn| matches.dongles.get(&sn.trim().to_ascii_uppercase()));
    let matched_dongle_id = matched.map(|(id, _)| id.as_str());
    let matched_name = matched.and_then(|(_, name)| name.as_deref());

    let label = if let Some(dongle_id) = matched_dongle_id {
        let kind_label = serial_kind_display_name(port.kind);
        if let Some(custom) = matched_name.filter(|s| !s.trim().is_empty()) {
            if port.id.starts_with('/') {
                format!("{custom} — {} ({kind_label})", port.id)
            } else {
                format!("{} — {custom} ({kind_label})", port.id)
            }
        } else {
            let base = port.product.as_deref().unwrap_or(kind_label);
            let sn = short_serial_suffix(dongle_id);
            if port.id.starts_with('/') {
                format!("{base} — {} (S/N {sn})", port.id)
            } else {
                format!("{} — {base} (S/N {sn})", port.id)
            }
        }
    } else {
        port.label
    };

    let transport = if super::session_devices::hid_serial(&port.id).is_some() {
        "hidConsole"
    } else {
        "cdc"
    };
    wire_object([
        ("id", port.id.into()),
        ("transport", transport.into()),
        ("label", label.into()),
        ("commands", port.commands.into()),
        ("kind", serial_device_kind_str(port.kind).into()),
        ("serialNumber", port.serial_number.into()),
        ("matchedDongleId", matched_dongle_id.into()),
        ("matchedName", matched_name.into()),
        ("online", online.into()),
        ("logCount", (log_count as u64).into()),
    ])
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
fn system_event_json(event: &SerialSystemEvent) -> JsonValue {
    match event {
        SerialSystemEvent::Connected { port_id, baud }
        | SerialSystemEvent::Reconnected { port_id, baud }
        | SerialSystemEvent::ResumedAfterTool { port_id, baud } => wire_object([
            ("code", event.code().into()),
            ("portId", port_id.as_str().into()),
            ("baud", u64::from(*baud).into()),
        ]),
        SerialSystemEvent::ConnectionLost { reason } | SerialSystemEvent::ScanFailed { reason } => {
            wire_object([
                ("code", event.code().into()),
                ("reason", reason.as_str().into()),
            ])
        }
        SerialSystemEvent::ReconnectFailed { port_id, reason }
        | SerialSystemEvent::OpenFailed { port_id, reason } => wire_object([
            ("code", event.code().into()),
            ("portId", port_id.as_str().into()),
            ("reason", reason.as_str().into()),
        ]),
        SerialSystemEvent::Disconnected | SerialSystemEvent::PausedForTool => {
            wire_object([("code", event.code().into())])
        }
    }
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
fn serial_line_json(entry: SerialLineEntry) -> JsonValue {
    wire_object([
        ("id", entry.id.to_string().into()),
        ("text", entry.text.into()),
        ("timeMs", (entry.time_ms as f64).into()),
        ("kind", entry.kind.as_str().into()),
        (
            "systemEvent",
            entry
                .event
                .as_ref()
                .map(system_event_json)
                .unwrap_or(JsonValue::Null),
        ),
    ])
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
pub(super) fn serial_json(
    snapshot: SerialConsoleSnapshot,
    matches: &SerialDeviceMatchIndex,
) -> JsonValue {
    let counts = snapshot.port_log_counts;
    wire_object([
        (
            "ports",
            JsonValue::Array(
                snapshot
                    .ports
                    .into_iter()
                    .map(|port| port_json(port, matches, &counts, true))
                    .collect(),
            ),
        ),
        (
            "offlineLoggedPorts",
            JsonValue::Array(
                snapshot
                    .offline_logged_ports
                    .into_iter()
                    .map(|port| port_json(port, matches, &counts, false))
                    .collect(),
            ),
        ),
        ("selection", snapshot.selection.into()),
        ("viewedPort", snapshot.viewed_port.into()),
        (
            "openedPort",
            snapshot
                .opened_port
                .map(|port| port_json(port, matches, &counts, true))
                .into(),
        ),
        ("reconnecting", snapshot.reconnecting.into()),
        ("linesRevision", (snapshot.lines_revision as f64).into()),
        ("lineCount", (snapshot.line_count as u64).into()),
        (
            "lines",
            JsonValue::Array(snapshot.lines.into_iter().map(serial_line_json).collect()),
        ),
        (
            "wifiScan",
            wire_object([
                ("status", snapshot.wifi_scan.status.as_str().into()),
                (
                    "networks",
                    JsonValue::Array(
                        snapshot
                            .wifi_scan
                            .networks
                            .into_iter()
                            .map(|net| {
                                wire_object([
                                    ("ssid", net.ssid.into()),
                                    ("rssi", net.rssi.into()),
                                    ("authMode", net.auth_mode.as_str().into()),
                                ])
                            })
                            .collect(),
                    ),
                ),
            ]),
        ),
    ])
}

fn official_summary_json(summary: &OfficialImportSummary) -> JsonValue {
    let model_version = match summary.kind {
        OfficialConfigKind::ClassicVrConfigYaml { model_version } => JsonValue::from(model_version),
        _ => JsonValue::Null,
    };
    wire_object([
        ("kind", summary.kind.wire_name().into()),
        ("modelVersion", model_version),
        (
            "userHeightM",
            summary.user_height_m.map_or(JsonValue::Null, |h| json!(h)),
        ),
        (
            "standingHeightM",
            summary
                .standing_height_m
                .map_or(JsonValue::Null, |h| json!(h)),
        ),
        ("customBoneCount", summary.custom_bone_count.into()),
        (
            "assignedTrackerCount",
            summary.assigned_tracker_count.into(),
        ),
        ("totalTrackerCount", summary.total_tracker_count.into()),
        ("allowedUdpCount", summary.allowed_udp_count.into()),
        (
            "settingsProfileNames",
            summary.settings_profile_names.clone().into(),
        ),
        (
            "userProfileNames",
            summary.user_profile_names.clone().into(),
        ),
        ("vrcOscEnabled", summary.vrc_osc_enabled.into()),
        ("vmcEnabled", summary.vmc_enabled.into()),
        (
            "continuousCalibrationEnabled",
            summary.continuous_calibration_enabled.into(),
        ),
    ])
}

pub(super) fn discovered_official_json(item: DiscoveredOfficialConfig) -> JsonValue {
    wire_object([
        ("path", item.path.display().to_string().into()),
        ("label", item.label.into()),
        ("kind", item.kind.wire_name().into()),
        (
            "modifiedUnixSecs",
            item.modified_unix_secs
                .map_or(JsonValue::Null, JsonValue::from),
        ),
        ("summary", official_summary_json(&item.summary)),
    ])
}

pub(super) fn official_import_result_json(res: OfficialImportResult) -> JsonValue {
    wire_object([
        ("activeSettingsProfile", res.active_settings_profile.into()),
        ("activeUserProfile", res.active_user_profile.into()),
        (
            "importedSettingsProfiles",
            res.imported_settings_profiles.into(),
        ),
        ("importedUserProfiles", res.imported_user_profiles.into()),
        ("summary", official_summary_json(&res.summary)),
    ])
}

pub(super) fn official_import_mode(
    create_new_profile: bool,
    profile_name: Option<String>,
) -> OfficialImportMode {
    if create_new_profile {
        OfficialImportMode::CreateImportedProfile { profile_name }
    } else {
        OfficialImportMode::MergeIntoActiveProfile
    }
}

pub(super) fn profile_is_user(kind: &str) -> Result<bool, String> {
    match kind {
        "user" => Ok(true),
        "settings" => Ok(false),
        _ => Err(format!("unknown profile kind: {kind}")),
    }
}

pub(super) fn include_active(profiles: &mut Vec<String>, active: &str) {
    if let Err(index) = profiles.binary_search_by(|id| id.as_str().cmp(active)) {
        profiles.insert(index, active.to_owned());
    }
}

pub(super) const EYE_HEIGHT_RATIO: f64 = 0.936;

pub(super) fn routing_cell_str(cell: RoutingCell) -> &'static str {
    match cell {
        RoutingCell::Unsupported => "unsupported",
        RoutingCell::Off => "off",
        RoutingCell::On => "on",
        RoutingCell::Required => "required",
    }
}

pub(super) fn parse_routing_output(value: &str) -> Result<RoutingOutput, String> {
    match value {
        "driver" => Ok(RoutingOutput::Driver),
        "vrchat" => Ok(RoutingOutput::VrChat),
        "vmc" => Ok(RoutingOutput::Vmc),
        _ => Err(format!("unknown routing output: {value}")),
    }
}

fn vrc_warning_value_json(value: VrcWarningValue) -> JsonValue {
    match value {
        VrcWarningValue::Bool(b) => JsonValue::Bool(b),
        VrcWarningValue::HeightMetres(h) => json!(h),
        VrcWarningValue::TrackerModel(m) => JsonValue::String(m.as_str().to_owned()),
        VrcWarningValue::SpineMode(mode) => mode.as_str().into(),
        VrcWarningValue::SpineModes(modes) => json!(modes.map(VrcSpineMode::as_str)),
        VrcWarningValue::AvatarMeasurementType(a) => JsonValue::String(a.as_str().to_owned()),
        VrcWarningValue::Unknown => JsonValue::Null,
    }
}

pub(super) fn vrc_warning_json(report: &VrcWarningReport) -> JsonValue {
    wire_object([
        ("id", report.id.into()),
        ("kind", report.kind.as_str().into()),
        ("current", vrc_warning_value_json(report.current)),
        ("recommended", vrc_warning_value_json(report.recommended)),
        ("valid", report.valid.into()),
        ("muted", report.muted.into()),
    ])
}

pub(super) fn firmware_target_json(target: FirmwareTargetInfo) -> JsonValue {
    let mut map = Map::new();
    map.insert("id".into(), target.id.as_ref().into());
    map.insert("label".into(), target.label.as_ref().into());
    map.insert("boardId".into(), target.board_id.as_deref().into());
    map.insert(
        "currentVersion".into(),
        target.current_version.as_deref().into(),
    );
    map.insert("online".into(), target.online.into());
    map.insert("batteryPct".into(), target.battery_pct.into());
    map.insert("otaEligible".into(), target.ota_eligible.into());
    map.insert(
        "ineligibleReason".into(),
        target.ineligible_reason.as_deref().into(),
    );
    match target.method {
        FirmwareTargetMethod::Ota { host, port } => {
            map.insert("method".into(), "ota".into());
            map.insert("host".into(), host.as_ref().into());
            map.insert("port".into(), port.into());
        }
        FirmwareTargetMethod::Serial { port } => {
            map.insert("method".into(), "serial".into());
            map.insert("port".into(), port.as_ref().into());
        }
    }
    JsonValue::Object(map)
}

pub(super) fn firmware_job_json(job: FirmwareJobSnapshot) -> JsonValue {
    let mut map = Map::new();
    map.insert("id".into(), job.id.as_ref().into());
    map.insert("target".into(), firmware_target_json(job.target));
    map.insert("version".into(), job.version.as_ref().into());
    match job.stage {
        FirmwareTransferStage::Queued => {
            map.insert("stage".into(), "queued".into());
        }
        FirmwareTransferStage::Connecting => {
            map.insert("stage".into(), "connecting".into());
        }
        FirmwareTransferStage::Uploading { percent } => {
            map.insert("stage".into(), "uploading".into());
            map.insert("percent".into(), percent.into());
        }
        FirmwareTransferStage::Verifying => {
            map.insert("stage".into(), "verifying".into());
        }
        FirmwareTransferStage::Rebooting { detail } => {
            map.insert("stage".into(), "rebooting".into());
            map.insert("detail".into(), detail.as_ref().into());
        }
        FirmwareTransferStage::Complete => {
            map.insert("stage".into(), "complete".into());
        }
        FirmwareTransferStage::Failed { error, percent } => {
            map.insert("stage".into(), "failed".into());
            map.insert("error".into(), error.as_ref().into());
            if let Some(pct) = percent {
                map.insert("percent".into(), pct.into());
            }
        }
    }
    JsonValue::Object(map)
}

pub(super) fn proportion_entries(p: &SkeletonProportions) -> [(&'static str, f32, f32, f32); 17] {
    [
        ("NECK", p.neck, 0.0, 2.5),
        ("UPPER_CHEST", p.upper_chest, 0.0, 2.5),
        ("LOWER_CHEST", p.lower_chest, 0.0, 2.5),
        ("UPPER_WAIST", p.upper_waist, 0.0, 2.5),
        ("LOWER_WAIST", p.lower_waist, 0.0, 2.5),
        ("HIP", p.hip, 0.0, 2.5),
        ("HIPS_WIDTH", p.hips_width, 0.0, 2.5),
        ("UPPER_LEG", p.upper_leg, 0.0, 2.5),
        ("LOWER_LEG", p.lower_leg, 0.0, 2.5),
        ("FOOT_DISTANCE", p.foot_distance, 0.0, 0.25),
        ("FOOT_LENGTH", p.foot_length, 0.0, 2.5),
        ("FOOT_SHIFT", p.foot_shift, -0.5, 0.5),
        ("SHOULDERS_DISTANCE", p.shoulders_distance, 0.0, 2.5),
        ("SHOULDERS_WIDTH", p.shoulders_width, 0.0, 2.5),
        ("UPPER_ARM", p.upper_arm, 0.0, 2.5),
        ("LOWER_ARM", p.lower_arm, 0.0, 2.5),
        ("HAND", p.hand, 0.0, 2.5),
    ]
}

pub(super) fn height_status_str(status: HeightCalibrationStatus) -> &'static str {
    match status {
        HeightCalibrationStatus::None => "None",
        HeightCalibrationStatus::RecordingFloor => "RecordingFloor",
        HeightCalibrationStatus::WaitingForControllerPitch => "WaitingForControllerPitch",
        HeightCalibrationStatus::WaitingForRise => "WaitingForRise",
        HeightCalibrationStatus::WaitingForForwardLook => "WaitingForForwardLook",
        HeightCalibrationStatus::RecordingHeight => "RecordingHeight",
        HeightCalibrationStatus::Done => "Done",
        HeightCalibrationStatus::ErrorTooSmall => "ErrorTooSmall",
        HeightCalibrationStatus::ErrorTooHigh => "ErrorTooHigh",
        HeightCalibrationStatus::ErrorTimeout => "ErrorTimeout",
    }
}

pub(super) fn step_mounting_status_str(
    lifecycle: ResetLifecycle,
    status: StepMountingStatus,
) -> &'static str {
    if lifecycle == ResetLifecycle::Canceled && status == StepMountingStatus::None {
        return "Canceled";
    }
    match status {
        StepMountingStatus::None => "None",
        StepMountingStatus::WaitingForMovement => "WaitingForMovement",
        StepMountingStatus::Recording => "Recording",
        StepMountingStatus::NeedMoreMovement => "NeedMoreMovement",
        StepMountingStatus::Processing => "Processing",
        StepMountingStatus::Done => "Done",
        StepMountingStatus::Partial => "Partial",
        StepMountingStatus::ErrorHeadTracking => "ErrorHeadTracking",
        StepMountingStatus::ErrorNoData => "ErrorNoData",
        StepMountingStatus::ErrorThresholdExceeded => "ErrorThresholdExceeded",
        StepMountingStatus::ErrorTimeout => "ErrorTimeout",
    }
}

pub(super) fn step_mounting_json(
    lifecycle: ResetLifecycle,
    status: StepMountingStatus,
    attempt_id: u64,
    progress: StepProgress,
    applied_yaw_deg: &[Option<f32>; dangofbt_domain::BONE_COUNT],
    needs_full_reset: bool,
) -> JsonValue {
    let bones = BONE_DISPLAY_ORDER
        .into_iter()
        .filter_map(|bone| {
            progress.bones[bone.index()].map(|issue| {
                wire_object([
                    ("bone", format!("{bone:?}").into()),
                    (
                        "issue",
                        if issue == dangofbt_solver::StepIssue::ReadyEstimate {
                            "Ready".into()
                        } else {
                            format!("{issue:?}").into()
                        },
                    ),
                    (
                        "mountingYawDeg",
                        applied_yaw_deg[bone.index()].map_or(JsonValue::Null, |v| json!(v)),
                    ),
                ])
            })
        })
        .collect();
    wire_object([
        ("status", step_mounting_status_str(lifecycle, status).into()),
        ("attemptId", attempt_id.into()),
        ("algorithm", format!("{:?}", progress.algorithm).into()),
        ("needsFullReset", needs_full_reset.into()),
        ("motion", format!("{:?}", progress.motion).into()),
        ("retry", progress.retry.into()),
        ("prepareSeconds", progress.prepare_seconds.into()),
        ("bones", JsonValue::Array(bones)),
    ])
}

fn autobone_availability_str(availability: AutoBoneAvailability) -> &'static str {
    match availability {
        AutoBoneAvailability::Available => "available",
        AutoBoneAvailability::Unavailable => "unavailable",
    }
}

fn autobone_phase_str(phase: AutoBonePhase) -> &'static str {
    match phase {
        AutoBonePhase::Idle => "idle",
        AutoBonePhase::Recording => "recording",
        AutoBonePhase::Processing => "processing",
        AutoBonePhase::Ready => "ready",
        AutoBonePhase::Failed => "failed",
    }
}

fn autobone_subphase_str(sub_phase: AutoBoneRecordingSubPhase) -> &'static str {
    match sub_phase {
        AutoBoneRecordingSubPhase::StartNeutral => "startNeutral",
        AutoBoneRecordingSubPhase::Moving => "moving",
        AutoBoneRecordingSubPhase::EndNeutral => "endNeutral",
    }
}

fn autobone_support_str(support: BoneSupport) -> &'static str {
    match support {
        BoneSupport::DataDriven => "dataDriven",
        BoneSupport::BandCoupled => "bandCoupled",
        BoneSupport::PriorGuided => "priorGuided",
        BoneSupport::Clamped => "clamped",
    }
}

fn autobone_result_json(res: &AutoBoneResult) -> JsonValue {
    let estimates: Vec<JsonValue> = res
        .estimates
        .iter()
        .map(|est| {
            let delta = f64::from(est.estimated_metres) - f64::from(est.previous_metres);
            wire_object([
                ("bone", est.bone_key.into()),
                ("previousMetres", json!(est.previous_metres)),
                ("estimatedMetres", json!(est.estimated_metres)),
                ("deltaMetres", json!(delta)),
                ("support", autobone_support_str(est.support).into()),
            ])
        })
        .collect();
    wire_object([
        (
            "updatedEyeHeightMetres",
            res.updated_eye_height.map(|v| json!(v)).into(),
        ),
        (
            "heightEstimationFallback",
            res.height_estimation_fallback.into(),
        ),
        (
            "ankleSlideRmsBeforeMetres",
            json!(res.ankle_slide_rms_before_m),
        ),
        (
            "ankleSlideRmsAfterMetres",
            json!(res.ankle_slide_rms_after_m),
        ),
        (
            "ankleSlideP90AfterMetres",
            json!(res.ankle_slide_p90_after_m),
        ),
        ("fkSlideRmsBeforeMetres", json!(res.fk_slide_rms_before_m)),
        ("fkSlideRmsAfterMetres", json!(res.fk_slide_rms_after_m)),
        ("contactUncertain", res.contact_uncertain.into()),
        ("inlierRatioLeft", json!(res.inlier_ratio_left)),
        ("inlierRatioRight", json!(res.inlier_ratio_right)),
        ("usableFrames", json!(res.usable_frames)),
        ("totalFrames", json!(res.total_frames)),
        ("spineBandCount", json!(res.spine_band_count)),
        ("estimates", JsonValue::Array(estimates)),
    ])
}

fn autobone_readiness_json(readiness: &dangofbt_solver::AutoBoneReadiness) -> JsonValue {
    wire_object([
        ("workerAvailable", readiness.worker_available.into()),
        ("hasHeadPosition", readiness.has_head_position.into()),
        ("hasHeadRotation", readiness.has_head_rotation.into()),
        ("hasTorso", readiness.has_torso.into()),
        ("hasLegs", readiness.has_legs.into()),
        (
            "busyOtherCalibration",
            readiness.busy_other_calibration.into(),
        ),
        ("paused", readiness.paused.into()),
        ("isReady", readiness.is_ready().into()),
    ])
}

fn autobone_recording_json(rec: &dangofbt_host::AutoBoneRecordingProgressSnapshot) -> JsonValue {
    let (cue, seconds) = recording_cue(rec);
    wire_object([
        ("subPhase", autobone_subphase_str(rec.sub_phase).into()),
        ("cue", cue.into()),
        ("cueSeconds", json!(seconds)),
        ("elapsedSecs", json!(rec.elapsed_secs)),
        ("totalSecs", json!(rec.total_secs)),
        ("progressRatio", json!(rec.progress_ratio)),
        ("usableFrames", json!(rec.usable_frames)),
        ("hmdExcursionMetres", json!(rec.hmd_excursion_m)),
        ("kneeExcursionDeg", json!(rec.knee_excursion_deg)),
        (
            "torsoPitchExcursionDeg",
            json!(rec.torso_pitch_excursion_deg),
        ),
        ("canFinishEarly", rec.can_finish_early.into()),
        ("preserveUserHeight", rec.preserve_user_height.into()),
    ])
}

fn autobone_processing_json(proc_state: &dangofbt_solver::AutoBoneProgress) -> JsonValue {
    wire_object([
        ("step", json!(proc_state.step)),
        ("totalSteps", json!(proc_state.total_steps)),
        ("slideRmsMetres", json!(proc_state.slide_rms_m)),
    ])
}

pub(super) fn autobone_status_json(ab: &AutoBoneStatusSnapshot) -> JsonValue {
    let readiness = autobone_readiness_json(&ab.readiness);
    let recording = ab.recording.as_ref().map(autobone_recording_json);
    let processing = ab.processing.as_ref().map(autobone_processing_json);
    wire_object([
        (
            "availability",
            autobone_availability_str(ab.availability).into(),
        ),
        ("phase", autobone_phase_str(ab.phase).into()),
        ("jobId", ab.job_id.map(|j| json!(j.0.get())).into()),
        ("epoch", ab.epoch.map(|e| json!(e.0)).into()),
        ("readiness", readiness),
        ("recording", recording.into()),
        ("processing", processing.into()),
        (
            "result",
            ab.result.as_ref().map(autobone_result_json).into(),
        ),
        (
            "failure",
            ab.failure
                .map(|f| JsonValue::from(autobone_failure_str(f)))
                .into(),
        ),
    ])
}

// SolarXR schema/datatypes/hardware_info.fbs. Code zero is UNKNOWN in all three enums.
const BOARDS: &[&str] = &[
    "SLIMEVR_LEGACY",
    "SLIMEVR_DEV",
    "NODEMCU",
    "CUSTOM",
    "WROOM32",
    "WEMOSD1MINI",
    "TTGO_TBASE",
    "ESP01",
    "SLIMEVR",
    "LOLIN_C3_MINI",
    "BEETLE32C3",
    "ESP32C3DEVKITM1",
    "OWOTRACK",
    "WRANGLER",
    "MOCOPI",
    "WEMOSWROOM02",
    "XIAO_ESP32C3",
    "HARITORA",
    "ESP32C6DEVKITC1",
    "GLOVE_IMU_SLIMEVR_DEV",
    "GESTURES",
    "SLIMEVR_V1_2",
    "ESP32S3_SUPERMINI",
    "GENERIC_NRF",
    "SLIMEVR_BUTTERFLY_DEV",
    "SLIMEVR_BUTTERFLY",
];
const IMUS: &[&str] = &[
    "MPU9250",
    "MPU6500",
    "BNO080",
    "BNO085",
    "BNO055",
    "MPU6050",
    "BNO086",
    "BMI160",
    "ICM20948",
    "ICM42688",
    "BMI270",
    "LSM6DS3TRC",
    "LSM6DSV",
    "LSM6DSO",
    "LSM6DSR",
    "ICM45686",
    "ICM45605",
    "ADC_RESISTANCE",
    "ICM-56686",
    "ISM330BX",
];
const MCUS: &[&str] = &[
    "ESP8266",
    "ESP32",
    "OWOTRACK_ANDROID",
    "WRANGLER",
    "OWOTRACK_IOS",
    "ESP32_C3",
    "MOCOPI",
    "HARITORA",
    "NRF52",
    "NRF54L",
];

fn hardware_label(code: u16, names: &[&str], _prefix: &str, fallback: &str) -> Option<String> {
    let index = usize::from(code.checked_sub(1)?);
    Some(if code == 250 {
        "DEV_RESERVED".to_owned()
    } else if let Some(name) = names.get(index) {
        (*name).to_owned()
    } else {
        format!("{fallback} #{code}")
    })
}

// Gregorian civil date from days since 1970-01-01 (Howard Hinnant's civil_from_days).
fn utc_date(seconds: i64) -> Option<String> {
    let days = seconds.div_euclid(86_400) + 719_468;
    let era = days.div_euclid(146_097);
    let day_of_era = days.rem_euclid(146_097);
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month + 2) / 5 + 1;
    let year = era * 400 + year_of_era + i64::from(month >= 10);
    let month = month + if month < 10 { 3 } else { -9 };
    (1..=9999)
        .contains(&year)
        .then(|| format!("{year:04}-{month:02}-{day:02}"))
}

fn looks_like_mac(value: &str) -> bool {
    let parts: Vec<&str> = value.split(':').collect();
    parts.len() == 6
        && parts
            .iter()
            .all(|part| part.len() == 2 && part.bytes().all(|b| b.is_ascii_hexdigit()))
}

pub(super) fn tracker_network_addresses(
    hardware_id: Option<&HardwareTrackerId>,
    udp_peers: &BTreeMap<Box<str>, std::net::IpAddr>,
) -> (Option<String>, Option<String>) {
    let Some(hardware_id) = hardware_id else {
        return (None, None);
    };
    match hardware_id {
        HardwareTrackerId::Udp {
            device_mac_or_host, ..
        } => {
            let ip = udp_peers
                .iter()
                .find(|(key, _)| key.eq_ignore_ascii_case(device_mac_or_host))
                .map(|(_, ip)| format!("udp://{ip}"))
                .or_else(|| {
                    device_mac_or_host
                        .parse::<std::net::IpAddr>()
                        .ok()
                        .map(|ip| format!("udp://{ip}"))
                });
            let mac =
                looks_like_mac(device_mac_or_host).then(|| device_mac_or_host.to_ascii_uppercase());
            (ip, mac)
        }
        HardwareTrackerId::HidRadio { .. } | HardwareTrackerId::HidRadioV3 { .. } => (None, None),
        HardwareTrackerId::Driver { .. } => (None, None),
        HardwareTrackerId::External { .. } => (None, None),
    }
}

pub(super) fn tracker_metadata(
    config: Option<&TrackerConfig>,
    hw: Option<&TrackerHardwareMeta>,
    ip_address: Option<&str>,
    mac_address: Option<&str>,
) -> JsonValue {
    let mut bone_offsets = Map::new();
    if let Some(hw) = hw
        && let (Some(role), Some([x, y, z])) = (hw.intended_role, hw.intended_bone_offset)
    {
        bone_offsets.insert(format!("{role:?}"), json!({ "x": x, "y": y, "z": z }));
    }
    if let Some(config) = config {
        for (&bone, &[x, y, z]) in &config.bone_offsets {
            bone_offsets.insert(format!("{bone:?}"), json!({ "x": x, "y": y, "z": z }));
        }
    }
    json!({
        "customName": config.and_then(|c| c.custom_name.as_deref()),
        "allowMag": config.and_then(|c| c.mag_enabled),
        "hasMag": hw.map(|h| h.has_mag),
        "magEnabled": hw.map(|h| h.mag_enabled),
        "mountingOrientation": config.map(|c| c.mounting_orientation),
        "boneOffsets": bone_offsets,
        "board": hw.and_then(|h| hardware_label(h.board_type, BOARDS, "BOARD", "Board")),
        "customBoard": hw.and_then(|h| h.custom_board.as_deref()).filter(|s| !s.is_empty()),
        "imu": hw.and_then(|h| hardware_label(h.imu_type, IMUS, "IMU", "IMU")),
        "mcu": hw.and_then(|h| hardware_label(h.mcu_type, MCUS, "MCU", "MCU")),
        "manufacturer": hw.and_then(|h| h.manufacturer.as_deref()).filter(|s| !s.is_empty()),
        "model": hw.and_then(|h| h.model.as_deref()).filter(|s| !s.is_empty()),
        "firmwareVersion": hw.map(|h| h.firmware.as_ref()).filter(|s| !s.is_empty()),
        "firmwareDate": hw.and_then(|h| h.firmware_date.as_deref()),
        "bootloaderVersion": hw.and_then(|h| h.bootloader_version)
            .map(|[major, minor, patch]| format!("{major}.{minor}.{patch}")),
        "protocolVersion": hw.and_then(|h| h.protocol_version),
        "pairingId": hw.and_then(|h| h.pairing_id),
        "ipAddress": ip_address,
        "macAddress": mac_address,
    })
}

pub(super) fn dongle_metadata(
    config: Option<&DongleConfig>,
    hw: Option<&DongleHardwareMeta>,
) -> JsonValue {
    json!({
        "customName": config.and_then(|c| c.custom_name.as_deref()),
        "firmwareVersion": hw.map(|h| h.firmware.as_ref()).filter(|s| !s.is_empty()),
        "firmwareDate": hw.and_then(|h| h.firmware_date_unix).and_then(utc_date),
        "protocolVersion": hw.and_then(|h| h.protocol_version),
        "board": hw.and_then(|h| h.board_type.and_then(|code| hardware_label(code, BOARDS, "BOARD", "Board"))),
        "hardwareRevision": hw.and_then(|h| h.hardware_revision.as_deref()).filter(|s| !s.is_empty()),
        "model": hw.and_then(|h| h.model.as_deref()).filter(|s| !s.is_empty()),
        "manufacturer": hw.and_then(|h| h.manufacturer.as_deref()).filter(|s| !s.is_empty()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn external_tracker_has_no_udp_network_addresses() {
        let id = HardwareTrackerId::External {
            scheme: "ble".into(),
            id: "AA:BB:CC:DD:EE:FF".into(),
        };
        assert_eq!(
            tracker_network_addresses(Some(&id), &BTreeMap::new()),
            (None, None)
        );
    }
}
