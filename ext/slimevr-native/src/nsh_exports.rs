//! NSH `#[module]` and `#[class]` exports bridging `ext/slimevr-native` into TSX (`slimevr-native`).

use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::fs;
use std::num::NonZeroU64;
use std::path::PathBuf;
use std::process::Command as ProcessCommand;
use std::rc::Rc;
use std::sync::{Arc, LazyLock, Mutex};
use std::time::{Duration, Instant};

use nsh_core::JsonValue;
use nsh_core::element::{CallCx, Callback, Instance, Stop, blocking, class, module, timer};
use serde::{Deserialize, Serialize, Serializer};
use serde_json::{Map, json};
use slimevr_domain::{
    ActiveStatus, AutoBoneCommand, Bone, Command, CommandReceipt, DongleHardwareMeta,
    EphemeralOrigin, HardwareTrackerId, JobId, Metres, ProfileEpoch, ResetKind, Revision,
    RoutingOutput, SkeletonProportions, StayAlignedPreset, TrackerHardwareMeta, TrackerIdentity,
    TrackerKey, TrackerStatus,
};
use slimevr_host::serial_console::{SerialConsoleManager, SerialConsoleSnapshot, SerialPortInfo};
use slimevr_host::{
    AutoBonePhase, AutoBoneStatusSnapshot, ConnectionEventReason, DiscordActivity,
    DiscordPresenceClient, DiscoveredOfficialConfig, FirmwareJobSnapshot, FirmwareOtaTarget,
    FirmwareTargetInfo, FirmwareTargetMethod, FirmwareTransferStage, GamepadPoller, LogLevel,
    OfficialImportMode, OfficialImportResult, StayAlignedRecordingPhase, TelemetrySample,
    TelemetryTopic, VrcWarningReport, VrcWarningValue, discover_official_configs,
    external_logs_fingerprint, import_official_config_from_path, import_official_config_from_str,
    install_local_crash_hook, list_external_log_files, list_log_files, merge_logs_chronologically,
    read_log_file_full, read_log_file_tail_since,
};
use slimevr_protocol::vmc::{VrmOffsets, glb_json};
use slimevr_solver::{
    AutoBoneAvailability, AutoBoneFailure, AutoBoneRecordingSubPhase, AutoBoneResult, BoneSupport,
    HeightCalibrationStatus, ResetLifecycle, StepMountingStatus,
};
use slimevr_state::{
    ChecklistStep, ConfigStore, DongleConfig, DongleSummary, OfficialConfigKind,
    OfficialImportSummary, PersistentSnapshot, ResetFeedbackEvent, ResetFeedbackKind, RoutingCell,
    TrackerConfig, TrackerSummary, TrackerWarmupState, UiSettingValue,
};

use crate::engine_bridge::{EngineBridge, OverviewDelta, OverviewRate, SubscriptionToken};
use crate::i18n::{FluentI18n, FluentValue, UiLocaleSpan, load_with_fallback};
use crate::runtime_singleton::{
    StartupFailure, config_dir, retry_shared_engine_handle, shared_engine_handle, shutdown_runtime,
    try_shared_engine_handle,
};
use crate::viewport_presenter::ViewportPresenter;

thread_local! {
    static ACTIVE_OVERVIEW: RefCell<std::rc::Weak<RefCell<OverviewListeners>>> =
        const { RefCell::new(std::rc::Weak::new()) };
}

fn notify_active_overview() {
    ACTIVE_OVERVIEW.with(|slot| {
        if let Some(overview) = slot.borrow().upgrade() {
            overview.borrow_mut().poll(true);
        }
    });
}

fn discover_i18n_override_dir() -> Option<PathBuf> {
    if let Some(dir) = std::env::var_os("SLIMEVR_I18N_DIR").filter(|v| !v.is_empty()) {
        let path = PathBuf::from(dir);
        if path.is_dir() {
            return Some(path);
        }
    }
    let sibling = std::env::current_exe().ok()?.parent()?.join("i18n");
    sibling.is_dir().then_some(sibling)
}

static I18N_STORE: LazyLock<(Vec<String>, FluentI18n)> = LazyLock::new(|| {
    let override_dir = discover_i18n_override_dir();
    load_with_fallback(override_dir.as_deref())
});

enum OwnedArg {
    Text(String),
    Number(f64),
}

fn parse_fluent_args(args: Option<JsonValue>) -> Vec<(String, OwnedArg)> {
    let mut out = Vec::new();
    let Some(JsonValue::Object(map)) = args else {
        return out;
    };
    for (key, value) in map {
        match value {
            JsonValue::String(s) => out.push((key, OwnedArg::Text(s))),
            JsonValue::Number(n) => {
                if let Some(f) = n.as_f64() {
                    out.push((key, OwnedArg::Number(f)));
                }
            }
            JsonValue::Bool(b) => out.push((key, OwnedArg::Text(b.to_string()))),
            _ => {}
        }
    }
    out
}

fn borrow_args(owned: &[(String, OwnedArg)]) -> Vec<(&str, FluentValue<'_>)> {
    owned
        .iter()
        .map(|(k, v)| match v {
            OwnedArg::Text(s) => (k.as_str(), FluentValue::Text(s.as_str())),
            OwnedArg::Number(n) => (k.as_str(), FluentValue::Number(*n)),
        })
        .collect()
}

#[derive(Serialize)]
#[serde(tag = "kind")]
enum JsLocaleSpan<'a> {
    Text {
        text: &'a str,
    },
    Bold {
        text: &'a str,
    },
    DocsLink {
        label: &'a str,
        path: Option<&'a str>,
    },
    DiscordLink {
        label: &'a str,
    },
    ExternalLink {
        label: &'a str,
        tag: &'a str,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
struct JsImuSample {
    t_ms: f64,
    raw_accel_mps2: Option<[f32; 3]>,
    linear_accel_mps2: Option<[f32; 3]>,
    raw_rotation_deg: Option<[f32; 3]>,
    adjusted_rotation_deg: Option<[f32; 3]>,
}

fn decimate_imu_samples(raw: &[TelemetrySample], min_interval_ms: f64) -> Vec<JsImuSample> {
    let interval = if min_interval_ms.is_finite() {
        min_interval_ms.clamp(16.0, 1000.0)
    } else {
        33.0
    };
    let mut out = Vec::new();
    let mut bucket: Option<(f64, JsImuSample)> = None;
    for sample in raw {
        let TelemetrySample::Imu {
            t_ms,
            raw_accel,
            linear_accel,
            raw_rotation_deg,
            adjusted_rotation_deg,
            ..
        } = *sample
        else {
            continue;
        };
        if let Some((start_ms, current)) = &mut bucket {
            if t_ms - *start_ms >= interval {
                let flushed = current.clone();
                out.push(flushed);
                *start_ms = t_ms;
                *current = JsImuSample {
                    t_ms,
                    raw_accel_mps2: raw_accel,
                    linear_accel_mps2: linear_accel,
                    raw_rotation_deg,
                    adjusted_rotation_deg,
                };
            } else {
                current.t_ms = t_ms;
                if raw_accel.is_some() {
                    current.raw_accel_mps2 = raw_accel;
                }
                if linear_accel.is_some() {
                    current.linear_accel_mps2 = linear_accel;
                }
                if raw_rotation_deg.is_some() {
                    current.raw_rotation_deg = raw_rotation_deg;
                }
                if adjusted_rotation_deg.is_some() {
                    current.adjusted_rotation_deg = adjusted_rotation_deg;
                }
            }
        } else {
            bucket = Some((
                t_ms,
                JsImuSample {
                    t_ms,
                    raw_accel_mps2: raw_accel,
                    linear_accel_mps2: linear_accel,
                    raw_rotation_deg,
                    adjusted_rotation_deg,
                },
            ));
        }
    }
    if let Some((_, last)) = bucket {
        out.push(last);
    }
    out
}

/// Fluent `.ftl` localization catalog evaluated in Rust over `assets/i18n/`.
#[derive(Debug)]
#[module]
pub struct NativeI18n;

#[module]
impl NativeI18n {
    /// Lists all discovered locale codes in `assets/i18n/`.
    pub fn locales() -> Vec<String> {
        I18N_STORE.0.clone()
    }

    /// Formats a Fluent message or `.attribute` with locale fallback.
    pub fn format(locale: String, key: String, args: Option<JsonValue>) -> String {
        let owned = parse_fluent_args(args);
        let borrowed = borrow_args(&owned);
        I18N_STORE.1.format(&locale, &key, &borrowed)
    }

    /// Formats a Fluent message into structured rich-text spans (`Text`, `Bold`, `DocsLink`, `DiscordLink`, `ExternalLink`).
    pub fn format_rich(locale: String, key: String, args: Option<JsonValue>) -> JsonValue {
        let owned = parse_fluent_args(args);
        let borrowed = borrow_args(&owned);
        let spans = I18N_STORE.1.format_rich(&locale, &key, &borrowed);
        let js_spans: Vec<JsLocaleSpan<'_>> = spans
            .iter()
            .map(|span| match span {
                UiLocaleSpan::Text(text) => JsLocaleSpan::Text { text },
                UiLocaleSpan::Bold(text) => JsLocaleSpan::Bold { text },
                UiLocaleSpan::DocsLink { label, path } => JsLocaleSpan::DocsLink {
                    label,
                    path: path.as_deref(),
                },
                UiLocaleSpan::DiscordLink { label } => JsLocaleSpan::DiscordLink { label },
                UiLocaleSpan::ExternalLink { label, tag } => {
                    JsLocaleSpan::ExternalLink { label, tag }
                }
            })
            .collect();
        serde_json::to_value(js_spans).unwrap_or(JsonValue::Array(Vec::new()))
    }
}

// Wire types mirror src/store/types.ts, not the persistence or SolarXR encodings.
#[derive(Serialize, Deserialize)]
#[serde(remote = "Bone")]
enum BoneDef {
    Head,
    Neck,
    UpperChest,
    LowerChest,
    UpperWaist,
    LowerWaist,
    Hip,
    LeftUpperLeg,
    LeftLowerLeg,
    LeftFoot,
    RightUpperLeg,
    RightLowerLeg,
    RightFoot,
    LeftShoulder,
    LeftUpperArm,
    LeftLowerArm,
    LeftHand,
    RightShoulder,
    RightUpperArm,
    RightLowerArm,
    RightHand,
    LeftThumbMetacarpal,
    LeftThumbProximal,
    LeftThumbDistal,
    LeftIndexProximal,
    LeftIndexIntermediate,
    LeftIndexDistal,
    LeftMiddleProximal,
    LeftMiddleIntermediate,
    LeftMiddleDistal,
    LeftRingProximal,
    LeftRingIntermediate,
    LeftRingDistal,
    LeftLittleProximal,
    LeftLittleIntermediate,
    LeftLittleDistal,
    RightThumbMetacarpal,
    RightThumbProximal,
    RightThumbDistal,
    RightIndexProximal,
    RightIndexIntermediate,
    RightIndexDistal,
    RightMiddleProximal,
    RightMiddleIntermediate,
    RightMiddleDistal,
    RightRingProximal,
    RightRingIntermediate,
    RightRingDistal,
    RightLittleProximal,
    RightLittleIntermediate,
    RightLittleDistal,
    LeftBigToe,
    LeftIndexToe,
    LeftMiddleToe,
    LeftRingToe,
    LeftLittleToe,
    RightBigToe,
    RightIndexToe,
    RightMiddleToe,
    RightRingToe,
    RightLittleToe,
}

#[derive(Serialize, Deserialize)]
#[serde(transparent)]
struct WireBone(#[serde(with = "BoneDef")] Bone);

#[derive(Serialize, Deserialize)]
#[serde(remote = "TrackerKey")]
struct TrackerKeyDef {
    slot: u32,
    generation: NonZeroU64,
}

#[derive(Serialize, Deserialize)]
#[serde(transparent)]
struct WireTrackerKey(#[serde(with = "TrackerKeyDef")] TrackerKey);

#[derive(Deserialize)]
#[serde(tag = "kind")]
enum WireReset {
    Full,
    Yaw,
    MountingPose { parts: Option<Vec<WireBone>> },
    MountingStep,
    ClearMounting,
}

impl From<WireReset> for ResetKind {
    fn from(reset: WireReset) -> Self {
        match reset {
            WireReset::Full => Self::Full,
            WireReset::Yaw => Self::Yaw,
            WireReset::MountingPose { parts } => Self::MountingPose {
                parts: parts.map(|parts| parts.into_iter().map(|part| part.0).collect()),
            },
            WireReset::MountingStep => Self::MountingStep,
            WireReset::ClearMounting => Self::ClearMounting,
        }
    }
}

#[derive(Deserialize)]
#[serde(remote = "StayAlignedPreset")]
enum StayAlignedPresetDef {
    Standing,
    SittingChair,
    FlatGround,
}

#[derive(Deserialize)]
#[serde(tag = "kind")]
enum WireCommand {
    Reset {
        reset: WireReset,
    },
    AssignTracker {
        tracker: WireTrackerKey,
        epoch: u64,
        #[serde(deserialize_with = "Deserialize::deserialize")]
        bone: Option<WireBone>,
    },
    SetManualMounting {
        tracker: WireTrackerKey,
        epoch: u64,
        #[serde(rename = "rotationXyzw")]
        rotation_xyzw: [f32; 4],
    },
    SetPauseTracking {
        paused: bool,
    },
    SwitchSettingsProfile {
        profile: Box<str>,
    },
    SwitchUserProfile {
        profile: Box<str>,
    },
    StartBvhRecording {
        path: PathBuf,
    },
    StopBvhRecording,
    StartHeightCalibration,
    RecenterMocap,
    SetTapSetupMode {
        enabled: bool,
    },
    StayAlignedRecordPose {
        #[serde(with = "StayAlignedPresetDef")]
        pose: StayAlignedPreset,
    },
    ResetTrackerAssignments {
        epoch: u64,
    },
}

fn parse_command(value: JsonValue) -> Result<Command, String> {
    let command: WireCommand = serde_json::from_value(value)
        .map_err(|error| format!("invalid engine command: {error}"))?;
    Ok(match command {
        WireCommand::Reset { reset } => Command::Reset(reset.into()),
        WireCommand::AssignTracker {
            tracker,
            epoch,
            bone,
        } => Command::AssignTracker {
            tracker: tracker.0,
            epoch: ProfileEpoch(epoch),
            bone: bone.map(|bone| bone.0),
        },
        WireCommand::SetManualMounting {
            tracker,
            epoch,
            rotation_xyzw,
        } => Command::ManualMountingAtEpoch {
            tracker: tracker.0,
            epoch: ProfileEpoch(epoch),
            mounting: slimevr_domain::Rotation::try_from_xyzw(rotation_xyzw)
                .map_err(|err| err.to_string())?,
        },
        WireCommand::SetPauseTracking { paused } => Command::SetPauseTracking(paused),
        WireCommand::SwitchSettingsProfile { profile } => Command::SwitchSettingsProfile(profile),
        WireCommand::SwitchUserProfile { profile } => Command::SwitchUserProfile(profile),
        WireCommand::StartBvhRecording { path } => Command::StartBvhRecording { path },
        WireCommand::StopBvhRecording => Command::StopBvhRecording,
        WireCommand::StartHeightCalibration => Command::StartHeightCalibration,
        WireCommand::RecenterMocap => Command::RecenterMocap,
        WireCommand::SetTapSetupMode { enabled } => Command::SetTapSetupMode(enabled),
        WireCommand::StayAlignedRecordPose { pose } => Command::StayAlignedRecordPose { pose },
        WireCommand::ResetTrackerAssignments { epoch } => Command::ResetTrackerAssignments {
            epoch: ProfileEpoch(epoch),
        },
    })
}

fn receipt_json(receipt: CommandReceipt) -> JsonValue {
    match receipt {
        CommandReceipt::Applied { accepted_rev } => {
            json!({ "kind": "Applied", "acceptedRev": accepted_rev.0 })
        }
        CommandReceipt::Unchanged { current_rev } => {
            json!({ "kind": "Unchanged", "currentRev": current_rev.0 })
        }
        CommandReceipt::JobStarted { job, accepted_rev } => {
            json!({ "kind": "JobStarted", "job": job.0.get(), "acceptedRev": accepted_rev.0 })
        }
    }
}

#[derive(Serialize)]
#[serde(tag = "kind", rename_all_fields = "camelCase")]
enum WireHardwareId<'a> {
    Udp {
        device_mac_or_host: &'a str,
        sensor_index: u8,
    },
    HidRadio {
        wireless_addr: &'a [u8; 6],
    },
    HidRadioV3 {
        hardware_id: &'a [u8; 8],
    },
    Driver {
        hardware_id: &'a str,
    },
}

impl<'a> From<&'a HardwareTrackerId> for WireHardwareId<'a> {
    fn from(id: &'a HardwareTrackerId) -> Self {
        match id {
            HardwareTrackerId::Udp {
                device_mac_or_host,
                sensor_index,
            } => Self::Udp {
                device_mac_or_host,
                sensor_index: *sensor_index,
            },
            HardwareTrackerId::HidRadio { wireless_addr } => Self::HidRadio { wireless_addr },
            HardwareTrackerId::HidRadioV3 { hardware_id } => Self::HidRadioV3 { hardware_id },
            HardwareTrackerId::Driver { hardware_id } => Self::Driver { hardware_id },
        }
    }
}

#[derive(Serialize)]
#[serde(tag = "kind", rename_all_fields = "camelCase")]
enum WireIdentity<'a> {
    Persistent { hardware_id: WireHardwareId<'a> },
    Ephemeral { origin: &'static str, name: &'a str },
}

impl<'a> From<&'a TrackerIdentity> for WireIdentity<'a> {
    fn from(identity: &'a TrackerIdentity) -> Self {
        match identity {
            TrackerIdentity::Persistent(id) => Self::Persistent {
                hardware_id: id.into(),
            },
            TrackerIdentity::Ephemeral { origin, name } => Self::Ephemeral {
                origin: match origin {
                    EphemeralOrigin::VrChatOsc => "VrChatOsc",
                    EphemeralOrigin::Vmc => "Vmc",
                    EphemeralOrigin::SessionOnlyHardware => "SessionOnlyHardware",
                },
                name,
            },
        }
    }
}

#[derive(Serialize)]
#[serde(tag = "kind")]
enum WireStatus {
    Active { status: &'static str },
    Occluded,
    Disconnected,
    Busy,
    Error,
}

impl From<TrackerStatus> for WireStatus {
    fn from(status: TrackerStatus) -> Self {
        match status {
            TrackerStatus::Active(status) => Self::Active {
                status: match status {
                    ActiveStatus::Ok => "Ok",
                    ActiveStatus::Sleeping => "Sleeping",
                    ActiveStatus::TimedOut => "TimedOut",
                },
            },
            TrackerStatus::Occluded => Self::Occluded,
            TrackerStatus::Disconnected => Self::Disconnected,
            TrackerStatus::Busy => Self::Busy,
            TrackerStatus::Error => Self::Error,
        }
    }
}

#[derive(Serialize)]
#[serde(tag = "kind", rename_all_fields = "camelCase")]
enum WireWarmupState {
    Unknown,
    StartupHold { remaining_secs: u8 },
    ColdStart,
    WarmingUp { elapsed_mins: u16 },
    Stable,
}

impl From<TrackerWarmupState> for WireWarmupState {
    fn from(state: TrackerWarmupState) -> Self {
        match state {
            TrackerWarmupState::Unknown => Self::Unknown,
            TrackerWarmupState::StartupHold { remaining_secs } => {
                Self::StartupHold { remaining_secs }
            }
            TrackerWarmupState::ColdStart => Self::ColdStart,
            TrackerWarmupState::WarmingUp { elapsed_mins } => Self::WarmingUp { elapsed_mins },
            TrackerWarmupState::Stable => Self::Stable,
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct WireTrackerSummary<'a> {
    key: WireTrackerKey,
    row_revision: u64,
    identity: WireIdentity<'a>,
    dongle_id: Option<&'a str>,
    assigned_bone: Option<WireBone>,
    status: WireStatus,
    tps: u16,
    battery_pct: Option<f32>,
    battery_volts: Option<f32>,
    battery_runtime_us: Option<i64>,
    temp_c: Option<f32>,
    rssi_dbm: Option<i8>,
    ping_ms: Option<u16>,
    rotation_deg: Option<[f32; 3]>,
    raw_rotation_deg: Option<[f32; 3]>,
    rotation_xyzw: Option<[f32; 4]>,
    accel_mps2: Option<[f32; 3]>,
    position_m: Option<[f32; 3]>,
    mag_ut: Option<[f32; 3]>,
    packet_loss_pct: Option<f32>,
    packets_received: Option<u32>,
    packets_lost: Option<u32>,
    total_packets_received: Option<u32>,
    total_packets_lost: Option<u32>,
    stay_aligned_yaw_deg: Option<f32>,
    stay_aligned_locked: bool,
    warmup_state: WireWarmupState,
    drift_rate_deg_per_min: Option<f32>,
    drift_stability_deg_per_min: Option<f32>,
    fallback_active: bool,
}

impl<'a> From<&'a TrackerSummary> for WireTrackerSummary<'a> {
    fn from(row: &'a TrackerSummary) -> Self {
        Self {
            key: WireTrackerKey(row.key),
            row_revision: row.row_revision.0,
            identity: (&row.identity).into(),
            dongle_id: row.dongle_id.as_ref().map(|id| id.0.as_ref()),
            assigned_bone: row.assigned_bone.map(WireBone),
            status: row.status.into(),
            tps: row.tps,
            battery_pct: row.battery_pct,
            battery_volts: row.battery_volts,
            battery_runtime_us: row.battery_runtime_us,
            temp_c: row.temp_c,
            rssi_dbm: row.rssi_dbm,
            ping_ms: row.ping_ms,
            rotation_deg: row.rotation_deg,
            raw_rotation_deg: row.raw_rotation_deg,
            rotation_xyzw: row.rotation_xyzw,
            accel_mps2: row.accel_mps2,
            position_m: row.position_m,
            mag_ut: row.mag_ut,
            packet_loss_pct: row.packet_loss_pct,
            packets_received: row.packets_received,
            packets_lost: row.packets_lost,
            total_packets_received: row.total_packets_received,
            total_packets_lost: row.total_packets_lost,
            stay_aligned_yaw_deg: row.stay_aligned_yaw_deg,
            stay_aligned_locked: row.stay_aligned_locked,
            warmup_state: row.warmup_state.into(),
            drift_rate_deg_per_min: row.drift_rate_deg_per_min,
            drift_stability_deg_per_min: row.drift_stability_deg_per_min,
            fallback_active: row.fallback_active,
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct WireDongleSummary<'a> {
    id: &'a str,
    connected: bool,
    paired_count: u16,
}

struct WireDongles<'a>(&'a [DongleSummary]);

impl Serialize for WireDongles<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_seq(self.0.iter().map(|dongle| WireDongleSummary {
            id: &dongle.id.0,
            connected: dongle.connected,
            paired_count: dongle.paired_count,
        }))
    }
}

fn serialize_tracker_rows<S: Serializer>(
    rows: &[&TrackerSummary],
    serializer: S,
) -> Result<S::Ok, S::Error> {
    serializer.collect_seq(rows.iter().copied().map(WireTrackerSummary::from))
}

fn serialize_tracker_keys<S: Serializer>(
    keys: &[TrackerKey],
    serializer: S,
) -> Result<S::Ok, S::Error> {
    serializer.collect_seq(keys.iter().copied().map(WireTrackerKey))
}

#[derive(Serialize)]
struct WireRevisions {
    accepted: u64,
    applied: u64,
    durable: u64,
}

#[derive(Serialize)]
struct WireResetFeedback {
    seq: u64,
    kind: &'static str,
}

impl From<ResetFeedbackEvent> for WireResetFeedback {
    fn from(event: ResetFeedbackEvent) -> Self {
        Self {
            seq: event.seq,
            kind: match event.kind {
                ResetFeedbackKind::Full => "full",
                ResetFeedbackKind::Yaw => "yaw",
                ResetFeedbackKind::Mounting => "mounting",
            },
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct WireOverview<'delta, 'snapshot> {
    initial: bool,
    revisions: Option<WireRevisions>,
    profile_epoch: Option<u64>,
    active_settings_profile: Option<&'snapshot str>,
    active_user_profile: Option<&'snapshot str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    tracking_paused: Option<bool>,
    #[serde(serialize_with = "serialize_tracker_rows")]
    updated_trackers: &'delta [&'snapshot TrackerSummary],
    #[serde(serialize_with = "serialize_tracker_keys")]
    removed_trackers: &'delta [TrackerKey],
    dongles: Option<WireDongles<'snapshot>>,
    checklist_bits: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    last_reset: Option<WireResetFeedback>,
}

fn overview_json(delta: &OverviewDelta<'_>) -> JsonValue {
    serde_json::to_value(WireOverview {
        initial: delta.initial,
        revisions: delta.revisions.map(|revs| WireRevisions {
            accepted: revs.accepted.0,
            applied: revs.applied.0,
            durable: revs.durable.0,
        }),
        profile_epoch: delta.profile_epoch.map(|epoch| epoch.0),
        active_settings_profile: delta.active_settings_profile,
        active_user_profile: delta.active_user_profile,
        tracking_paused: delta.tracking_paused,
        updated_trackers: &delta.updated_trackers,
        removed_trackers: &delta.removed_trackers,
        dongles: delta.dongles.map(WireDongles),
        checklist_bits: delta.checklist_bits,
        last_reset: delta.last_reset.map(WireResetFeedback::from),
    })
    .expect("the overview wire format contains only JSON values")
}

fn supported_locale<'a>(requested: &str, available: &'a [String]) -> Option<&'a str> {
    let tag = requested.split(['.', '@']).next()?.trim();
    let normalized = tag.contains('_').then(|| tag.replace('_', "-"));
    let tag = normalized.as_deref().unwrap_or(tag);
    let exact = |tag: &str| {
        available
            .iter()
            .find(|locale| locale.eq_ignore_ascii_case(tag))
            .map(String::as_str)
    };
    if let Some(locale) =
        std::iter::successors(Some(tag), |tag| tag.rsplit_once('-').map(|(base, _)| base))
            .find_map(exact)
    {
        return Some(locale);
    }

    let mut parts = tag.split('-');
    if !parts.next()?.eq_ignore_ascii_case("zh") {
        return None;
    }
    // An explicit script takes precedence over the region.
    let script = parts.clone().find_map(|part| {
        if part.eq_ignore_ascii_case("Hans") {
            Some("zh-Hans")
        } else if part.eq_ignore_ascii_case("Hant") {
            Some("zh-Hant")
        } else {
            None
        }
    });
    let preferred = script.unwrap_or_else(|| {
        if parts.any(|part| {
            ["TW", "HK", "MO"]
                .iter()
                .any(|region| part.eq_ignore_ascii_case(region))
        }) {
            "zh-Hant"
        } else {
            "zh-Hans"
        }
    });
    exact(preferred)
}

#[cfg(windows)]
fn windows_locale() -> Option<String> {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetUserDefaultLocaleName(locale_name: *mut u16, length: i32) -> i32;
    }

    // LOCALE_NAME_MAX_LENGTH includes the terminating NUL.
    const MAX_LOCALE_NAME: usize = 85;
    let mut name = [0; MAX_LOCALE_NAME];
    // SAFETY: name has room for exactly the number of UTF-16 code units passed to Windows.
    let length = unsafe { GetUserDefaultLocaleName(name.as_mut_ptr(), MAX_LOCALE_NAME as i32) };
    if length == 0 {
        return None;
    }
    String::from_utf16(&name[..length as usize - 1]).ok()
}

fn default_locale() -> String {
    let read_env = |name| {
        std::env::var(name)
            .ok()
            .filter(|value| !value.trim().is_empty())
    };
    let requested = read_env("SLIMEVR_LOCALE").or_else(|| {
        #[cfg(windows)]
        {
            windows_locale().or_else(|| read_env("LANG"))
        }
        #[cfg(not(windows))]
        {
            ["LC_ALL", "LC_MESSAGES", "LANG"]
                .into_iter()
                .find_map(read_env)
        }
    });
    requested
        .as_deref()
        .and_then(|locale| supported_locale(locale, &I18N_STORE.0))
        .map(str::to_owned)
        .unwrap_or_else(|| "en".into())
}

// Completing or bypassing setup changes where the GUI opens, not tracking configuration.
const SETUP_WIZARD_HANDLED: &str = "setupWizardHandled";
const DEFAULT_PREFERENCE_KEYS: [&str; 4] = ["themeId", "locale", "fastMode", SETUP_WIZARD_HANDLED];

fn normalized_preference(key: &str, value: JsonValue) -> JsonValue {
    match key {
        "themeId" if !value.as_str().is_some_and(|theme| !theme.trim().is_empty()) => {
            json!("slime")
        }
        "locale" => {
            let requested = value.as_str();
            match requested.and_then(|locale| supported_locale(locale, &I18N_STORE.0)) {
                Some(locale) if Some(locale) == requested => value,
                Some(locale) => JsonValue::String(locale.to_owned()),
                None => JsonValue::String(default_locale()),
            }
        }
        "fastMode" | SETUP_WIZARD_HANDLED => JsonValue::Bool(value.as_bool().unwrap_or(false)),
        _ => value,
    }
}

fn load_preferences(config: &ConfigStore) -> Map<String, JsonValue> {
    let mut preferences: Map<_, _> = config
        .load_ui_preferences()
        .ok()
        .flatten()
        .and_then(|raw| serde_json::from_str(&raw).ok())
        .unwrap_or_default();
    for key in DEFAULT_PREFERENCE_KEYS {
        let value = preferences.remove(key).unwrap_or_default();
        preferences.insert(key.to_owned(), normalized_preference(key, value));
    }
    preferences
}

fn overview_rate(fast_mode: bool, window_visible: bool, window_focused: bool) -> OverviewRate {
    if !window_visible {
        OverviewRate::Background
    } else if fast_mode && window_focused {
        OverviewRate::Fast
    } else if fast_mode {
        OverviewRate::UnfocusedFast
    } else {
        OverviewRate::Normal
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct UiState {
    bvh_recording: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    bvh_error: Option<String>,
    steamvr_running: bool,
    steamvr_exit_seq: u64,
    theme_id: String,
    locale: String,
    fast_mode: bool,
}

impl UiState {
    fn from_preferences(preferences: &Map<String, JsonValue>) -> Self {
        Self {
            bvh_recording: false,
            bvh_error: None,
            steamvr_running: false,
            steamvr_exit_seq: 0,
            theme_id: preferences["themeId"]
                .as_str()
                .expect("normalized theme")
                .to_owned(),
            locale: preferences["locale"]
                .as_str()
                .expect("normalized locale")
                .to_owned(),
            fast_mode: preferences["fastMode"]
                .as_bool()
                .expect("normalized fast mode"),
        }
    }

    fn json(&self) -> JsonValue {
        serde_json::to_value(self).expect("the UI wire format contains only JSON values")
    }
}

fn broadcast_ui_state(
    ui: &UiState,
    ui_listeners: &Rc<RefCell<BTreeMap<u64, Callback<JsonValue>>>>,
) {
    let listeners = ui_listeners.borrow();
    let mut listeners = listeners.values();
    if let Some(last) = listeners.next_back() {
        let state = ui.json();
        for listener in listeners {
            listener.post(state.clone());
        }
        last.post(state);
    }
}

#[derive(Default)]
struct PollWake {
    seq: u64,
    waker: Option<std::task::Waker>,
}

async fn sleep_or_wake(interval: Duration, wake: &Rc<RefCell<PollWake>>, expected_seq: u64) {
    use std::future::Future as _;
    let mut sleeper = std::pin::pin!(timer(interval));
    std::future::poll_fn(|cx| {
        if wake.borrow().seq != expected_seq {
            return std::task::Poll::Ready(());
        }
        wake.borrow_mut().waker = Some(cx.waker().clone());
        match sleeper.as_mut().poll(cx) {
            std::task::Poll::Ready(()) => {
                wake.borrow_mut().waker = None;
                std::task::Poll::Ready(())
            }
            std::task::Poll::Pending => std::task::Poll::Pending,
        }
    })
    .await;
}

// NSH callbacks are !Send. The bridge's listener writes snapshots to this outbox;
// the NSH timer task drains it and posts callbacks on the engine thread.
struct OverviewListeners {
    bridge: EngineBridge,
    listeners: BTreeMap<u64, (Callback<JsonValue>, SubscriptionToken)>,
    outbox: Arc<Mutex<Vec<(u64, JsonValue)>>>,
    poll_running: bool,
    poll_wake: Rc<RefCell<PollWake>>,
    ui: Rc<RefCell<UiState>>,
    ui_listeners: Rc<RefCell<BTreeMap<u64, Callback<JsonValue>>>>,
    last_bvh_generation: u64,
    last_steamvr_running: bool,
    last_steamvr_exit_seq: u64,
}

impl OverviewListeners {
    fn new(
        bridge: EngineBridge,
        ui: Rc<RefCell<UiState>>,
        ui_listeners: Rc<RefCell<BTreeMap<u64, Callback<JsonValue>>>>,
    ) -> Self {
        Self {
            bridge,
            listeners: BTreeMap::new(),
            outbox: Arc::default(),
            poll_running: false,
            poll_wake: Rc::default(),
            ui,
            ui_listeners,
            last_bvh_generation: 0,
            last_steamvr_running: false,
            last_steamvr_exit_seq: 0,
        }
    }

    fn wake_poll(&self) {
        let waker = {
            let mut wake = self.poll_wake.borrow_mut();
            wake.seq = wake.seq.wrapping_add(1);
            wake.waker.take()
        };
        if let Some(waker) = waker {
            waker.wake();
        }
    }

    fn subscribe(&mut self, id: u64, listener: Callback<JsonValue>) {
        let outbox = Arc::clone(&self.outbox);
        let token = self.bridge.subscribe(move |delta| {
            outbox
                .lock()
                .expect("overview outbox poisoned")
                .push((id, overview_json(delta)));
        });
        self.listeners.insert(id, (listener, token));
        self.poll(true);
    }

    fn sync_bvh_status(&mut self) {
        let Some(engine) = self.bridge.engine() else {
            return;
        };
        let status = engine.bvh_status();
        if status.generation == self.last_bvh_generation {
            return;
        }
        self.last_bvh_generation = status.generation;
        let changed = {
            let mut ui = self.ui.borrow_mut();
            let diff = ui.bvh_recording != status.active || ui.bvh_error != status.last_error;
            if diff {
                ui.bvh_recording = status.active;
                ui.bvh_error = status.last_error;
            }
            diff
        };
        if changed {
            let ui = self.ui.borrow();
            broadcast_ui_state(&ui, &self.ui_listeners);
        }
    }

    fn sync_steamvr_lifecycle(&mut self) {
        let Some(engine) = self.bridge.engine() else {
            return;
        };
        let running = engine.is_steamvr_running();
        let exit_seq = engine.steamvr_exit_generation();
        if running == self.last_steamvr_running && exit_seq == self.last_steamvr_exit_seq {
            return;
        }
        self.last_steamvr_running = running;
        self.last_steamvr_exit_seq = exit_seq;
        let changed = {
            let mut ui = self.ui.borrow_mut();
            let diff = ui.steamvr_running != running || ui.steamvr_exit_seq != exit_seq;
            if diff {
                ui.steamvr_running = running;
                ui.steamvr_exit_seq = exit_seq;
            }
            diff
        };
        if changed {
            let ui = self.ui.borrow();
            broadcast_ui_state(&ui, &self.ui_listeners);
        }
    }

    fn poll(&mut self, immediate: bool) {
        self.sync_bvh_status();
        self.sync_steamvr_lifecycle();
        let now = Instant::now();
        let delivered = if immediate {
            self.bridge.poll_now(now)
        } else {
            self.bridge.poll(now)
        };
        if delivered == 0 {
            return;
        }
        for (id, delta) in self
            .outbox
            .lock()
            .expect("overview outbox poisoned")
            .drain(..)
        {
            if let Some((listener, _)) = self.listeners.get(&id) {
                listener.post(delta);
            }
        }
    }

    fn interval(&self) -> Duration {
        self.bridge.rate().interval()
    }
}

#[derive(Clone, Copy)]
enum UiCommand {
    BvhRecording(bool),
}

impl UiCommand {
    fn from_command(command: &Command) -> Option<Self> {
        match command {
            Command::StartBvhRecording { .. } => Some(Self::BvhRecording(true)),
            Command::StopBvhRecording => Some(Self::BvhRecording(false)),
            _ => None,
        }
    }
}

// SolarXR discriminants are not ChecklistStep::bit() positions; three additional
// steps belong to platform integrations rather than the tracking core.
const CHECKLIST_NAMES: [&str; 15] = [
    ChecklistStep::TrackersRestCalibration.name(),
    ChecklistStep::FullReset.name(),
    ChecklistStep::VrChatSettings.name(),
    "STEAMVR_DISCONNECTED",
    ChecklistStep::UnassignedHmd.name(),
    ChecklistStep::TrackerError.name(),
    ChecklistStep::NetworkProfilePublic.name(),
    ChecklistStep::MountingCalibration.name(),
    ChecklistStep::FeetMountingCalibration.name(),
    ChecklistStep::StayAlignedConfigured.name(),
    ChecklistStep::SteamVrHandsEnabled.name(),
    "STANDABLE_INSTALLED",
    ChecklistStep::VrChatOscTrackingDisabled.name(),
    ChecklistStep::MountingMethod.name(),
    "FIRMWARE_UPDATE",
];

fn configured_sentry_dsn() -> Option<String> {
    std::env::var("SLIMEVR_SENTRY_DSN")
        .ok()
        .map(|raw| raw.trim().to_owned())
        .filter(|dsn| !dsn.is_empty())
}

fn wire_object<const N: usize>(fields: [(&str, JsonValue); N]) -> JsonValue {
    JsonValue::Object(
        fields
            .into_iter()
            .map(|(key, value)| (key.to_owned(), value))
            .collect(),
    )
}

fn port_json(port: SerialPortInfo) -> JsonValue {
    wire_object([
        ("id", port.id.into()),
        ("label", port.label.into()),
        ("commands", port.commands.into()),
    ])
}

fn serial_json(snapshot: SerialConsoleSnapshot) -> JsonValue {
    wire_object([
        (
            "ports",
            JsonValue::Array(snapshot.ports.into_iter().map(port_json).collect()),
        ),
        ("selection", snapshot.selection.into()),
        ("openedPort", snapshot.opened_port.map(port_json).into()),
        (
            "lines",
            JsonValue::Array(
                snapshot
                    .lines
                    .into_iter()
                    .enumerate()
                    .map(|(idx, (id, text))| {
                        let time_ms = snapshot.line_timestamps_ms.get(idx).copied().unwrap_or(0);
                        wire_object([
                            ("id", id.to_string().into()),
                            ("text", text.into()),
                            ("timeMs", (time_ms as f64).into()),
                        ])
                    })
                    .collect(),
            ),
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
        ("customBoneCount", summary.custom_bone_count.into()),
        (
            "assignedTrackerCount",
            summary.assigned_tracker_count.into(),
        ),
        ("totalTrackerCount", summary.total_tracker_count.into()),
        ("allowedUdpCount", summary.allowed_udp_count.into()),
        (
            "stayAlignedPoseCount",
            summary.stay_aligned_pose_count.into(),
        ),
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
        ("stayAlignedEnabled", summary.stay_aligned_enabled.into()),
    ])
}

fn discovered_official_json(item: DiscoveredOfficialConfig) -> JsonValue {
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

fn official_import_result_json(res: OfficialImportResult) -> JsonValue {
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

fn official_import_mode(
    create_new_profile: bool,
    profile_name: Option<String>,
) -> OfficialImportMode {
    if create_new_profile {
        OfficialImportMode::CreateImportedProfile { profile_name }
    } else {
        OfficialImportMode::MergeIntoActiveProfile
    }
}

fn open_file_in_os(file: &std::path::Path) -> Result<(), String> {
    if !file.is_file() {
        return Err(format!("file not found: {}", file.display()));
    }
    let launcher = if cfg!(target_os = "windows") {
        "explorer.exe"
    } else if cfg!(target_os = "macos") {
        "open"
    } else if cfg!(target_os = "linux") {
        "xdg-open"
    } else {
        return Err("opening files is not supported on this platform".into());
    };
    let resolved = std::path::absolute(file)
        .map_err(|error| format!("could not resolve {}: {error}", file.display()))?;
    let mut child = ProcessCommand::new(launcher)
        .arg(resolved)
        .spawn()
        .map_err(|error| format!("could not launch {launcher}: {error}"))?;
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(())
}

fn discover_app_directory() -> Option<std::path::PathBuf> {
    std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(std::path::Path::to_path_buf))
}

fn discover_maintenance_tools_launcher() -> Option<std::path::PathBuf> {
    let dir = discover_app_directory()?;
    let primary = format!("{}-Tools.cmd", env!("SLIMEVR_APP_NAME"));
    for name in [primary.as_str(), "SlimeVR-Rust-Tools.cmd"] {
        let cand = dir.join(name);
        if cand.is_file() {
            return Some(cand);
        }
    }
    None
}

fn read_steamvr_settings_driver_state(
    path: &std::path::Path,
    driver_id: &str,
) -> (Option<bool>, bool) {
    let Ok(raw) = fs::read_to_string(path) else {
        return (None, false);
    };
    let Ok(JsonValue::Object(root)) = serde_json::from_str::<JsonValue>(&raw) else {
        return (None, false);
    };
    let target_key = format!("driver_{driver_id}");
    let Some((_, JsonValue::Object(section))) = root
        .iter()
        .find(|(k, _)| k.eq_ignore_ascii_case(&target_key))
    else {
        return (None, false);
    };
    let enabled = section.get("enable").and_then(JsonValue::as_bool);
    let blocked = section
        .get("blocked_by_safe_mode")
        .and_then(JsonValue::as_bool)
        .unwrap_or(false);
    (enabled, blocked)
}

fn write_steamvr_settings_driver_enable(
    path: &std::path::Path,
    driver_id: &str,
    enable: bool,
) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|err| format!("could not create {}: {err}", parent.display()))?;
    }
    let mut root = if path.is_file() {
        let raw = fs::read_to_string(path)
            .map_err(|err| format!("could not read {}: {err}", path.display()))?;
        if raw.trim().is_empty() {
            serde_json::Map::new()
        } else {
            match serde_json::from_str::<JsonValue>(&raw)
                .map_err(|err| format!("invalid JSON in {}: {err}", path.display()))?
            {
                JsonValue::Object(map) => map,
                _ => return Err(format!("{} root must be a JSON object", path.display())),
            }
        }
    } else {
        serde_json::Map::new()
    };

    let default_key = format!("driver_{driver_id}");
    let target_key = root
        .keys()
        .find(|k| k.eq_ignore_ascii_case(&default_key))
        .cloned()
        .unwrap_or(default_key);

    let entry = root
        .entry(target_key)
        .or_insert_with(|| JsonValue::Object(serde_json::Map::new()));
    if !entry.is_object() {
        *entry = JsonValue::Object(serde_json::Map::new());
    }
    if let Some(section) = entry.as_object_mut() {
        section.insert("enable".into(), JsonValue::Bool(enable));
        if enable && section.contains_key("blocked_by_safe_mode") {
            section.insert("blocked_by_safe_mode".into(), JsonValue::Bool(false));
        }
    }
    let serialized = serde_json::to_string_pretty(&JsonValue::Object(root))
        .map_err(|err| format!("could not serialize steamvr.vrsettings: {err}"))?;
    fs::write(path, serialized).map_err(|err| format!("could not write {}: {err}", path.display()))
}

fn set_steamvr_driver_enabled_any(
    driver_id: &str,
    enable: bool,
    settings_path: Option<&std::path::Path>,
) -> Result<&'static str, String> {
    let http_res = if enable {
        slimevr_host::steamvr_status::enable_steamvr_driver_at(
            slimevr_host::steamvr_status::STEAMVR_WEB_ADDR,
            driver_id,
        )
    } else {
        slimevr_host::steamvr_status::disable_steamvr_driver_at(
            slimevr_host::steamvr_status::STEAMVR_WEB_ADDR,
            driver_id,
        )
    };
    if http_res.is_ok() {
        return Ok("http");
    }
    if let Some(path) = settings_path {
        write_steamvr_settings_driver_enable(path, driver_id, enable)?;
        return Ok("file");
    }
    http_res.map(|()| "http")
}

fn run_steamvr_driver_action(action: &str) -> Result<String, String> {
    use slimevr_host::steamvr_driver::{
        inspect_steamvr_driver_paths, register_bundled_driver_clean, unregister_all_bundled_drivers,
    };
    use slimevr_host::steamvr_status::{BUNDLED_DRIVER_ID, UPSTREAM_DRIVER_ID};

    let paths = inspect_steamvr_driver_paths();
    let settings = paths.steamvr_settings_file.as_deref();
    match action {
        "register" => {
            let registered = register_bundled_driver_clean()?;
            let _ = set_steamvr_driver_enabled_any(BUNDLED_DRIVER_ID, true, settings);
            if !paths.official_detected_paths.is_empty() {
                let _ = set_steamvr_driver_enabled_any(UPSTREAM_DRIVER_ID, false, settings);
            }
            Ok(format!("Registered {}", registered.display()))
        }
        "unregister" => {
            let removed = unregister_all_bundled_drivers()?;
            let _ = set_steamvr_driver_enabled_any(BUNDLED_DRIVER_ID, false, settings);
            Ok(format!("Unregistered {} entry(ies)", removed.len()))
        }
        "switch_rust" => {
            if paths.bundled_dir.is_some() && paths.bundled_registered_paths.is_empty() {
                let _ = register_bundled_driver_clean()?;
            }
            let mode = set_steamvr_driver_enabled_any(BUNDLED_DRIVER_ID, true, settings)?;
            let _ = set_steamvr_driver_enabled_any(UPSTREAM_DRIVER_ID, false, settings);
            Ok(format!(
                "Switched to {} ({mode})",
                slimevr_host::brand::BUNDLED_DRIVER_ID
            ))
        }
        "switch_official" => {
            let mode = set_steamvr_driver_enabled_any(UPSTREAM_DRIVER_ID, true, settings)?;
            let _ = set_steamvr_driver_enabled_any(BUNDLED_DRIVER_ID, false, settings);
            Ok(format!("Switched to slimevr ({mode})"))
        }
        other => Err(format!("unknown SteamVR driver action: {other}")),
    }
}

fn open_directory_in_os(directory: &std::path::Path) -> Result<(), String> {
    let launcher = if cfg!(target_os = "windows") {
        "explorer.exe"
    } else if cfg!(target_os = "macos") {
        "open"
    } else if cfg!(target_os = "linux") {
        "xdg-open"
    } else {
        return Err("opening folders is not supported on this platform".into());
    };
    fs::create_dir_all(directory)
        .map_err(|error| format!("could not create {}: {error}", directory.display()))?;
    let resolved = std::path::absolute(directory)
        .map_err(|error| format!("could not resolve {}: {error}", directory.display()))?;
    let mut child = ProcessCommand::new(launcher)
        .arg(resolved)
        .spawn()
        .map_err(|error| format!("could not launch {launcher}: {error}"))?;
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(())
}

#[cfg(target_os = "windows")]
fn pick_directory_in_os(title: &str) -> Result<Option<String>, String> {
    use windows::Win32::Foundation::{ERROR_CANCELLED, RPC_E_CHANGED_MODE, S_FALSE, S_OK};
    use windows::Win32::System::Com::{
        CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, COINIT_DISABLE_OLE1DDE, CoCreateInstance,
        CoInitializeEx, CoTaskMemFree, CoUninitialize,
    };
    use windows::Win32::UI::Shell::{
        FOS_FORCEFILESYSTEM, FOS_PICKFOLDERS, FileOpenDialog, IFileOpenDialog, SIGDN_FILESYSPATH,
    };
    use windows::core::{HRESULT, HSTRING};

    struct ComGuard(bool);
    impl Drop for ComGuard {
        fn drop(&mut self) {
            if self.0 {
                // SAFETY: matches the successful CoInitializeEx on this thread.
                unsafe { CoUninitialize() };
            }
        }
    }

    // SAFETY: initializes COM on the current blocking worker thread before creating FileOpenDialog.
    let hr = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE) };
    let needs_uninit = if hr == S_OK || hr == S_FALSE {
        true
    } else if hr == RPC_E_CHANGED_MODE {
        false
    } else {
        return Err(format!(
            "could not initialize COM for folder picker: {hr:?}"
        ));
    };
    let _guard = ComGuard(needs_uninit);

    // SAFETY: COM is initialized on this thread; dialog and shell item stay thread-local.
    unsafe {
        let dialog: IFileOpenDialog = CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER)
            .map_err(|err| err.to_string())?;
        let opts = dialog.GetOptions().map_err(|err| err.to_string())?;
        dialog
            .SetOptions(opts | FOS_PICKFOLDERS | FOS_FORCEFILESYSTEM)
            .map_err(|err| err.to_string())?;
        if !title.trim().is_empty() {
            dialog
                .SetTitle(&HSTRING::from(title))
                .map_err(|err| err.to_string())?;
        }
        match dialog.Show(None) {
            Ok(()) => {}
            Err(err) if err.code() == HRESULT::from_win32(ERROR_CANCELLED.0) => return Ok(None),
            Err(err) => return Err(err.to_string()),
        }
        let item = dialog.GetResult().map_err(|err| err.to_string())?;
        let raw_name = item
            .GetDisplayName(SIGDN_FILESYSPATH)
            .map_err(|err| err.to_string())?;
        let path = raw_name.to_string().map_err(|err| err.to_string());
        CoTaskMemFree(Some(raw_name.0.cast()));
        Ok(Some(path?))
    }
}

#[cfg(target_os = "linux")]
fn pick_directory_in_os(title: &str) -> Result<Option<String>, String> {
    let prompt = if title.trim().is_empty() {
        "Select directory"
    } else {
        title
    };
    for (bin, args) in [
        (
            "zenity",
            vec!["--file-selection", "--directory", "--title", prompt],
        ),
        (
            "kdialog",
            vec!["--getexistingdirectory", ".", "--title", prompt],
        ),
    ] {
        match ProcessCommand::new(bin).args(&args).output() {
            Ok(out) if out.status.success() => {
                let picked = String::from_utf8_lossy(&out.stdout).trim().to_owned();
                return Ok((!picked.is_empty()).then_some(picked));
            }
            Ok(out) if out.status.code() == Some(1) => return Ok(None),
            Ok(out) => {
                let stderr = String::from_utf8_lossy(&out.stderr).trim().to_owned();
                return Err(if stderr.is_empty() {
                    format!("{bin} exited with status {}", out.status)
                } else {
                    stderr
                });
            }
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => continue,
            Err(err) => return Err(format!("could not launch {bin}: {err}")),
        }
    }
    Err("no supported folder picker found (install zenity or kdialog)".into())
}

#[cfg(target_os = "macos")]
fn pick_directory_in_os(title: &str) -> Result<Option<String>, String> {
    let escaped = title.replace('\\', "\\\\").replace('"', "\\\"");
    let script = if escaped.trim().is_empty() {
        "POSIX path of (choose folder)".to_owned()
    } else {
        format!("POSIX path of (choose folder with prompt \"{escaped}\")")
    };
    let out = ProcessCommand::new("osascript")
        .args(["-e", &script])
        .output()
        .map_err(|err| format!("could not launch osascript: {err}"))?;
    if out.status.success() {
        let picked = String::from_utf8_lossy(&out.stdout).trim().to_owned();
        return Ok((!picked.is_empty()).then_some(picked));
    }
    let stderr = String::from_utf8_lossy(&out.stderr);
    if stderr.contains("-128") {
        return Ok(None);
    }
    Err(stderr.trim().to_owned())
}

#[cfg(not(any(target_os = "windows", target_os = "linux", target_os = "macos")))]
fn pick_directory_in_os(_title: &str) -> Result<Option<String>, String> {
    Err("picking folders is not supported on this platform".into())
}

#[cfg(target_os = "windows")]
fn pick_save_file_in_os(
    title: &str,
    default_name: &str,
    extension: &str,
) -> Result<Option<String>, String> {
    use windows::Win32::Foundation::{ERROR_CANCELLED, RPC_E_CHANGED_MODE, S_FALSE, S_OK};
    use windows::Win32::System::Com::{
        CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, COINIT_DISABLE_OLE1DDE, CoCreateInstance,
        CoInitializeEx, CoTaskMemFree, CoUninitialize,
    };
    use windows::Win32::UI::Shell::{
        FOS_FORCEFILESYSTEM, FOS_OVERWRITEPROMPT, FileSaveDialog, IFileSaveDialog,
        SIGDN_FILESYSPATH,
    };
    use windows::core::{HRESULT, HSTRING};

    struct ComGuard(bool);
    impl Drop for ComGuard {
        fn drop(&mut self) {
            if self.0 {
                // SAFETY: matches the successful CoInitializeEx on this thread.
                unsafe { CoUninitialize() };
            }
        }
    }

    // SAFETY: initializes COM on the current blocking worker thread before creating FileSaveDialog.
    let hr = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE) };
    let needs_uninit = if hr == S_OK || hr == S_FALSE {
        true
    } else if hr == RPC_E_CHANGED_MODE {
        false
    } else {
        return Err(format!(
            "could not initialize COM for save file picker: {hr:?}"
        ));
    };
    let _guard = ComGuard(needs_uninit);

    // SAFETY: COM is initialized on this thread; dialog and shell item stay thread-local.
    unsafe {
        let dialog: IFileSaveDialog = CoCreateInstance(&FileSaveDialog, None, CLSCTX_INPROC_SERVER)
            .map_err(|err| err.to_string())?;
        let opts = dialog.GetOptions().map_err(|err| err.to_string())?;
        dialog
            .SetOptions(opts | FOS_FORCEFILESYSTEM | FOS_OVERWRITEPROMPT)
            .map_err(|err| err.to_string())?;
        if !title.trim().is_empty() {
            dialog
                .SetTitle(&HSTRING::from(title))
                .map_err(|err| err.to_string())?;
        }
        if !default_name.trim().is_empty() {
            dialog
                .SetFileName(&HSTRING::from(default_name))
                .map_err(|err| err.to_string())?;
        }
        if !extension.trim().is_empty() {
            let ext = extension.trim().trim_start_matches('.');
            dialog
                .SetDefaultExtension(&HSTRING::from(ext))
                .map_err(|err| err.to_string())?;
        }
        match dialog.Show(None) {
            Ok(()) => {}
            Err(err) if err.code() == HRESULT::from_win32(ERROR_CANCELLED.0) => return Ok(None),
            Err(err) => return Err(err.to_string()),
        }
        let item = dialog.GetResult().map_err(|err| err.to_string())?;
        let raw_name = item
            .GetDisplayName(SIGDN_FILESYSPATH)
            .map_err(|err| err.to_string())?;
        let path = raw_name.to_string().map_err(|err| err.to_string());
        CoTaskMemFree(Some(raw_name.0.cast()));
        Ok(Some(path?))
    }
}

#[cfg(target_os = "linux")]
fn pick_save_file_in_os(
    title: &str,
    default_name: &str,
    extension: &str,
) -> Result<Option<String>, String> {
    let prompt = if title.trim().is_empty() {
        "Save file"
    } else {
        title
    };
    let ext = extension.trim().trim_start_matches('.');
    let pattern = if ext.is_empty() {
        "*".to_owned()
    } else {
        format!("*.{ext}")
    };
    let mut zenity_args = vec![
        "--file-selection".to_owned(),
        "--save".to_owned(),
        "--confirm-overwrite".to_owned(),
        "--title".to_owned(),
        prompt.to_owned(),
    ];
    if !default_name.trim().is_empty() {
        zenity_args.push("--filename".to_owned());
        zenity_args.push(default_name.to_owned());
    }
    if !ext.is_empty() {
        zenity_args.push("--file-filter".to_owned());
        zenity_args.push(pattern.clone());
    }
    let kdialog_default = if default_name.trim().is_empty() {
        ".".to_owned()
    } else {
        default_name.to_owned()
    };
    let kdialog_args = vec![
        "--getsavefilename".to_owned(),
        kdialog_default,
        pattern,
        "--title".to_owned(),
        prompt.to_owned(),
    ];
    for (bin, args) in [("zenity", zenity_args), ("kdialog", kdialog_args)] {
        match ProcessCommand::new(bin).args(&args).output() {
            Ok(out) if out.status.success() => {
                let picked = String::from_utf8_lossy(&out.stdout).trim().to_owned();
                return Ok((!picked.is_empty()).then_some(picked));
            }
            Ok(out) if out.status.code() == Some(1) => return Ok(None),
            Ok(out) => {
                let stderr = String::from_utf8_lossy(&out.stderr).trim().to_owned();
                return Err(if stderr.is_empty() {
                    format!("{bin} exited with status {}", out.status)
                } else {
                    stderr
                });
            }
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => continue,
            Err(err) => return Err(format!("could not launch {bin}: {err}")),
        }
    }
    Err("no supported save dialog found (install zenity or kdialog)".into())
}

#[cfg(target_os = "macos")]
fn pick_save_file_in_os(
    title: &str,
    default_name: &str,
    _extension: &str,
) -> Result<Option<String>, String> {
    let esc = |s: &str| s.replace('\\', "\\\\").replace('"', "\\\"");
    let mut parts = vec!["choose file name".to_owned()];
    if !title.trim().is_empty() {
        parts.push(format!("with prompt \"{}\"", esc(title)));
    }
    if !default_name.trim().is_empty() {
        parts.push(format!("default name \"{}\"", esc(default_name)));
    }
    let script = format!("POSIX path of ({})", parts.join(" "));
    let out = ProcessCommand::new("osascript")
        .args(["-e", &script])
        .output()
        .map_err(|err| format!("could not launch osascript: {err}"))?;
    if out.status.success() {
        let picked = String::from_utf8_lossy(&out.stdout).trim().to_owned();
        return Ok((!picked.is_empty()).then_some(picked));
    }
    let stderr = String::from_utf8_lossy(&out.stderr);
    if stderr.contains("-128") {
        return Ok(None);
    }
    Err(stderr.trim().to_owned())
}

#[cfg(not(any(target_os = "windows", target_os = "linux", target_os = "macos")))]
fn pick_save_file_in_os(
    _title: &str,
    _default_name: &str,
    _extension: &str,
) -> Result<Option<String>, String> {
    Err("save file picker is not supported on this platform".into())
}

fn profile_is_user(kind: &str) -> Result<bool, String> {
    match kind {
        "user" => Ok(true),
        "settings" => Ok(false),
        _ => Err(format!("unknown profile kind: {kind}")),
    }
}

fn include_active(profiles: &mut Vec<String>, active: &str) {
    if let Err(index) = profiles.binary_search_by(|id| id.as_str().cmp(active)) {
        profiles.insert(index, active.to_owned());
    }
}

const EYE_HEIGHT_RATIO: f64 = 0.936;

fn routing_cell_str(cell: RoutingCell) -> &'static str {
    match cell {
        RoutingCell::Unsupported => "unsupported",
        RoutingCell::Off => "off",
        RoutingCell::On => "on",
        RoutingCell::Required => "required",
    }
}

fn parse_routing_output(value: &str) -> Result<RoutingOutput, String> {
    match value {
        "driver" => Ok(RoutingOutput::Driver),
        "vrchat" => Ok(RoutingOutput::VrChat),
        "vmc" => Ok(RoutingOutput::Vmc),
        _ => Err(format!("unknown routing output: {value}")),
    }
}

fn parse_stay_aligned_preset(value: &str) -> Result<StayAlignedPreset, String> {
    match value {
        "Standing" => Ok(StayAlignedPreset::Standing),
        "SittingChair" => Ok(StayAlignedPreset::SittingChair),
        "FlatGround" => Ok(StayAlignedPreset::FlatGround),
        "Kneeling" => Ok(StayAlignedPreset::Kneeling),
        _ => Err(format!("unknown Stay Aligned preset: {value}")),
    }
}

fn stay_aligned_preset_wire(pose: StayAlignedPreset) -> &'static str {
    match pose {
        StayAlignedPreset::Standing => "Standing",
        StayAlignedPreset::SittingChair => "SittingChair",
        StayAlignedPreset::FlatGround => "FlatGround",
        StayAlignedPreset::Kneeling => "Kneeling",
    }
}

const MAX_VRM_LIBRARY_ENTRIES: usize = 32;
static VRM_LIBRARY_LOCK: LazyLock<Mutex<()>> = LazyLock::new(|| Mutex::new(()));
const MAX_CUSTOM_SOUND_BYTES: usize = 5 * 1024 * 1024;
const CUSTOM_SOUND_SLOTS: [&str; 7] = [
    "full-reset",
    "yaw-reset",
    "mounting-reset",
    "countdown",
    "tracking-pause",
    "tracking-play",
    "mew",
];

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
struct VrmLibraryEntry {
    id: String,
    name: String,
    added_unix_secs: u64,
}

fn is_safe_storage_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 64
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

fn is_valid_slot_sound_filename(slot: &str, name: &str) -> bool {
    let Some(rest) = name.strip_prefix(slot) else {
        return false;
    };
    let Some((stem, ext)) = rest.rsplit_once('.') else {
        return false;
    };
    if !matches!(ext, "wav" | "ogg" | "flac" | "mp3") {
        return false;
    }
    stem.is_empty()
        || stem
            .strip_prefix('-')
            .is_some_and(|digits| !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit()))
}

fn vrm_library_dir(config: &ConfigStore) -> PathBuf {
    config.directory().join("vrm_models")
}

fn load_vrm_library(config: &ConfigStore) -> Vec<VrmLibraryEntry> {
    let path = vrm_library_dir(config).join("index.json");
    let Ok(raw) = fs::read_to_string(path) else {
        return Vec::new();
    };
    let Ok(entries) = serde_json::from_str::<Vec<VrmLibraryEntry>>(&raw) else {
        return Vec::new();
    };
    entries
        .into_iter()
        .filter(|entry| is_safe_storage_id(&entry.id) && !entry.name.trim().is_empty())
        .take(MAX_VRM_LIBRARY_ENTRIES)
        .collect()
}

fn save_vrm_library(config: &ConfigStore, entries: &[VrmLibraryEntry]) -> Result<(), String> {
    let dir = vrm_library_dir(config);
    fs::create_dir_all(&dir).map_err(|err| err.to_string())?;
    let json = serde_json::to_vec_pretty(entries).map_err(|err| err.to_string())?;
    let path = dir.join("index.json");
    let tmp = dir.join("index.json.tmp");
    fs::write(&tmp, &json).map_err(|err| err.to_string())?;
    fs::rename(&tmp, &path).map_err(|err| err.to_string())
}

fn custom_sounds_dir(config: &ConfigStore) -> PathBuf {
    config.directory().join("sounds")
}

fn detect_audio_extension(bytes: &[u8]) -> Option<&'static str> {
    if bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WAVE" {
        Some("wav")
    } else if bytes.starts_with(b"OggS") {
        Some("ogg")
    } else if bytes.starts_with(b"fLaC") {
        Some("flac")
    } else if bytes.starts_with(b"ID3")
        || (bytes.len() >= 4
            && bytes[0] == 0xFF
            && (bytes[1] & 0xE0) == 0xE0
            && ((bytes[1] >> 3) & 0x03) != 0b01
            && ((bytes[1] >> 1) & 0x03) != 0b00
            && (bytes[2] >> 4) != 0x0F
            && ((bytes[2] >> 2) & 0x03) != 0x03)
    {
        Some("mp3")
    } else {
        None
    }
}

fn vrm_display_name(vrm_json: &str, saved_name: Option<&str>) -> String {
    if let Some(name) = saved_name.map(str::trim).filter(|s| !s.is_empty()) {
        return name.to_owned();
    }
    if let Ok(parsed) = serde_json::from_str::<JsonValue>(vrm_json) {
        if let Some(title) = parsed
            .pointer("/extensions/VRM/meta/title")
            .and_then(JsonValue::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            return title.to_owned();
        }
        if let Some(name) = parsed
            .pointer("/extensions/VRMC_vrm/meta/name")
            .and_then(JsonValue::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            return name.to_owned();
        }
    }
    "VRM Avatar".to_owned()
}

fn vrc_warning_value_json(value: VrcWarningValue) -> JsonValue {
    match value {
        VrcWarningValue::Bool(b) => JsonValue::Bool(b),
        VrcWarningValue::HeightMetres(h) => json!(h),
        VrcWarningValue::TrackerModel(m) => JsonValue::String(m.as_str().to_owned()),
        VrcWarningValue::AvatarMeasurementType(a) => JsonValue::String(a.as_str().to_owned()),
        VrcWarningValue::Unknown => JsonValue::Null,
    }
}

fn vrc_warning_json(report: &VrcWarningReport) -> JsonValue {
    wire_object([
        ("id", report.id.into()),
        ("kind", report.kind.as_str().into()),
        ("current", vrc_warning_value_json(report.current)),
        ("recommended", vrc_warning_value_json(report.recommended)),
        ("valid", report.valid.into()),
        ("muted", report.muted.into()),
    ])
}

fn firmware_target_json(target: FirmwareTargetInfo) -> JsonValue {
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

fn firmware_job_json(job: FirmwareJobSnapshot) -> JsonValue {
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

fn proportion_entries(p: &SkeletonProportions) -> [(&'static str, f32, f32, f32); 17] {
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

fn height_status_str(status: HeightCalibrationStatus) -> &'static str {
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

fn step_mounting_status_str(lifecycle: ResetLifecycle, status: StepMountingStatus) -> &'static str {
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
        StepMountingStatus::ErrorNoData => "ErrorNoData",
        StepMountingStatus::ErrorThresholdExceeded => "ErrorThresholdExceeded",
        StepMountingStatus::ErrorTimeout => "ErrorTimeout",
    }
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

fn autobone_failure_str(failure: AutoBoneFailure) -> &'static str {
    match failure {
        AutoBoneFailure::WorkerUnavailable => "WorkerUnavailable",
        AutoBoneFailure::MissingTrackers => "MissingTrackers",
        AutoBoneFailure::InterruptedByReset => "InterruptedByReset",
        AutoBoneFailure::InterruptedByPause => "InterruptedByPause",
        AutoBoneFailure::InterruptedByConfigChange => "InterruptedByConfigChange",
        AutoBoneFailure::SourceChanged => "SourceChanged",
        AutoBoneFailure::HmdTrackingUnstable => "HmdTrackingUnstable",
        AutoBoneFailure::InsufficientData => "InsufficientData",
        AutoBoneFailure::InsufficientMovement => "InsufficientMovement",
        AutoBoneFailure::ContactInconsistent => "ContactInconsistent",
        AutoBoneFailure::HighResidual => "HighResidual",
        AutoBoneFailure::FkRegression => "FkRegression",
        AutoBoneFailure::InfeasibleBounds => "InfeasibleBounds",
        AutoBoneFailure::NumericalFailure => "NumericalFailure",
        AutoBoneFailure::Cancelled => "Cancelled",
        AutoBoneFailure::WorkerFailed => "WorkerFailed",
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
            "updatedStandingHeightMetres",
            res.updated_eye_height
                .map(|v| json!(f64::from(v) / EYE_HEIGHT_RATIO))
                .into(),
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
        ("inlierRatioLeft", json!(res.inlier_ratio_left)),
        ("inlierRatioRight", json!(res.inlier_ratio_right)),
        ("usableFrames", json!(res.usable_frames)),
        ("totalFrames", json!(res.total_frames)),
        ("spineBandCount", json!(res.spine_band_count)),
        ("estimates", JsonValue::Array(estimates)),
    ])
}

fn autobone_status_json(ab: &AutoBoneStatusSnapshot) -> JsonValue {
    let readiness = wire_object([
        ("workerAvailable", ab.readiness.worker_available.into()),
        ("hasHeadPosition", ab.readiness.has_head_position.into()),
        ("hasHeadRotation", ab.readiness.has_head_rotation.into()),
        ("hasTorso", ab.readiness.has_torso.into()),
        ("hasLegs", ab.readiness.has_legs.into()),
        (
            "busyOtherCalibration",
            ab.readiness.busy_other_calibration.into(),
        ),
        ("paused", ab.readiness.paused.into()),
        ("isReady", ab.readiness.is_ready().into()),
    ]);
    let recording = ab.recording.as_ref().map(|rec| {
        wire_object([
            ("subPhase", autobone_subphase_str(rec.sub_phase).into()),
            ("elapsedSecs", json!(rec.elapsed_secs)),
            ("totalSecs", json!(rec.total_secs)),
            ("progressRatio", json!(rec.progress_ratio)),
            ("usableFrames", json!(rec.usable_frames)),
            ("hmdExcursionMetres", json!(rec.hmd_excursion_m)),
            ("kneeExcursionDeg", json!(rec.knee_excursion_deg)),
            ("canFinishEarly", rec.can_finish_early.into()),
            ("preserveUserHeight", rec.preserve_user_height.into()),
        ])
    });
    let processing = ab.processing.as_ref().map(|proc_state| {
        wire_object([
            ("step", json!(proc_state.step)),
            ("totalSteps", json!(proc_state.total_steps)),
            ("slideRmsMetres", json!(proc_state.slide_rms_m)),
        ])
    });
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
    "ICM55686",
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

fn tracker_network_addresses(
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
    }
}

fn tracker_metadata(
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
        "protocolVersion": hw.and_then(|h| h.protocol_version),
        "pairingId": hw.and_then(|h| h.pairing_id),
        "ipAddress": ip_address,
        "macAddress": mac_address,
    })
}

fn dongle_metadata(config: Option<&DongleConfig>, hw: Option<&DongleHardwareMeta>) -> JsonValue {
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

#[cfg_attr(
    not(target_os = "linux"),
    allow(dead_code, reason = "used on Linux and in unit tests")
)]
fn has_slimevr_udev_rules_in(dirs: &[&std::path::Path]) -> bool {
    for dir in dirs {
        let Ok(entries) = std::fs::read_dir(dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let name = entry.file_name();
            let lower = name.to_string_lossy().to_ascii_lowercase();
            if lower.contains("slimevr") && lower.ends_with(".rules") {
                return true;
            }
        }
    }
    false
}

/// Native session handle bridging TSX to the in-process `slimevr-host` runtime.
#[class]
pub struct SlimeEngineSession {
    startup_error: Option<StartupFailure>,
    overview: Rc<RefCell<OverviewListeners>>,
    ui: Rc<RefCell<UiState>>,
    config: ConfigStore,
    serial: SerialConsoleManager,
    discord: DiscordPresenceClient,
    gamepad: Mutex<GamepadPoller>,
    cleared_external_logs: RefCell<BTreeMap<PathBuf, u64>>,
    logs_clear_generation: Cell<u64>,
    preferences: Map<String, JsonValue>,
    vrm_library: Vec<VrmLibraryEntry>,
    ui_listeners: Rc<RefCell<BTreeMap<u64, Callback<JsonValue>>>>,
    next_listener: u64,
    bvh_revision: Option<Revision>,
    window_visible: bool,
    window_focused: bool,
    presenter: ViewportPresenter,
}

impl std::fmt::Debug for SlimeEngineSession {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SlimeEngineSession")
            .field("startup_error", &self.startup_error)
            .field("window_visible", &self.window_visible)
            .field("window_focused", &self.window_focused)
            .finish_non_exhaustive()
    }
}

#[class]
impl SlimeEngineSession {
    /// Starts the shared server if needed and attaches this session to it.
    pub fn new() -> Self {
        let (bridge, startup_error) = match shared_engine_handle() {
            Ok(engine) => (EngineBridge::new(engine), None),
            Err(error) => (EngineBridge::detached(), Some(error)),
        };
        let dir = config_dir();
        install_local_crash_hook(&dir);
        Self::with_bridge(bridge, startup_error, ConfigStore::new(dir))
    }

    /// Returns structured startup failure details if the in-process server failed to start.
    pub fn startup_error(&self) -> Option<JsonValue> {
        self.startup_error
            .as_ref()
            .and_then(|failure| serde_json::to_value(failure).ok())
    }

    /// Retries starting the in-process server after a startup failure.
    /// Returns `null` on success, or the updated structured failure on error.
    pub fn retry_startup(&mut self) -> Option<JsonValue> {
        match retry_shared_engine_handle() {
            Ok(engine) => {
                let mut bridge = EngineBridge::new(engine);
                bridge.set_rate(overview_rate(
                    self.ui.borrow().fast_mode,
                    self.window_visible,
                    self.window_focused,
                ));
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

    /// Returns build metadata (`name`, `version`, `gitSha`, `buildTime`) embedded at compile time.
    pub fn build_info() -> JsonValue {
        json!({
            "name": env!("SLIMEVR_APP_NAME"),
            "version": env!("SLIMEVR_APP_VERSION"),
            "gitSha": env!("SLIMEVR_BUILD_GIT_SHA"),
            "buildTime": env!("SLIMEVR_BUILD_TIME_UTC"),
        })
    }

    /// Drains and shuts down the process-wide SlimeVR server off the UI thread.
    pub async fn shutdown_server() -> Result<(), String> {
        blocking(shutdown_runtime)
            .await
            .map_err(|error| error.to_string())?
    }

    /// Posts a full baseline followed by low-rate tracker and engine changes.
    pub fn on_overview(
        &mut self,
        #[args(delta)] listener: Callback<JsonValue>,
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
        let should_spawn = {
            let mut overview = self.overview.borrow_mut();
            overview.subscribe(id, listener);
            if overview.poll_running {
                false
            } else {
                overview.poll_running = true;
                true
            }
        };
        let overview = Rc::downgrade(&self.overview);
        if should_spawn {
            let task_overview = overview.clone();
            cx.start(async move {
                loop {
                    let (interval, wake, seq) = {
                        let Some(overview) = task_overview.upgrade() else {
                            break;
                        };
                        let mut overview = overview.borrow_mut();
                        if overview.listeners.is_empty() {
                            overview.poll_running = false;
                            break;
                        }
                        overview.poll(false);
                        let wake = Rc::clone(&overview.poll_wake);
                        let seq = wake.borrow().seq;
                        (overview.interval(), wake, seq)
                    };
                    sleep_or_wake(interval, &wake, seq).await;
                }
            });
        }
        Stop::new(move || {
            if let Some(overview) = overview.upgrade() {
                overview.borrow_mut().listeners.remove(&id);
            }
        })
    }

    /// Posts the current UI state and subsequent replacements until stopped.
    pub fn on_ui_state(&mut self, #[args(state)] listener: Callback<JsonValue>) -> Stop {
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

    /// Submits an engine command and resolves with its application receipt.
    ///
    /// # Errors
    /// Rejects when the command is invalid, the engine is detached, or the host rejects it.
    pub async fn dispatch_command(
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

    /// Enables or disables the faster overview polling cadence.
    pub fn set_fast_mode(&mut self, enabled: bool) {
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

    /// Updates whether the host window is visible on screen so minimized or tray-hidden
    /// sessions throttle overview delivery and resume immediately on restore.
    pub fn set_window_visible(&mut self, visible: bool) {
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

    /// Updates whether the host window has foreground focus so visible-but-unfocused
    /// sessions keep updating tracker values while capping debug fast mode to 30 Hz.
    pub fn set_window_focused(&mut self, focused: bool) {
        if self.window_focused != focused {
            self.window_focused = focused;
            let fast_mode = self.ui.borrow().fast_mode;
            let rate = overview_rate(fast_mode, self.window_visible, focused);
            let mut overview = self.overview.borrow_mut();
            overview.bridge.set_rate(rate);
            overview.wake_poll();
        }
    }

    /// Selects the theme reported to the UI.
    pub fn set_theme_id(&mut self, theme_id: String) {
        let changed = {
            let mut ui = self.ui.borrow_mut();
            if ui.theme_id == theme_id {
                false
            } else {
                ui.theme_id = theme_id;
                true
            }
        };
        if changed {
            self.post_ui_state();
        }
    }

    /// Selects the locale reported to the UI.
    pub fn set_locale(&mut self, locale: String) {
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

    /// Returns the saved UI preferences with launch and display defaults applied.
    pub fn get_preferences(&self) -> JsonValue {
        JsonValue::Object(self.preferences.clone())
    }

    /// Saves a UI preference and returns the updated preferences.
    ///
    /// # Errors
    /// Throws if the preferences cannot be written to the configuration directory.
    pub fn set_preference(&mut self, key: String, value: JsonValue) -> Result<JsonValue, String> {
        let value = normalized_preference(&key, value);
        let previous = self.preferences.insert(key.clone(), value);
        let json = serde_json::to_vec_pretty(&self.preferences)
            .expect("UI preferences contain only JSON values");
        if let Err(error) = self.config.save_ui_preferences(&json) {
            if let Some(previous) = previous {
                self.preferences.insert(key, previous);
            } else {
                self.preferences.remove(&key);
            }
            return Err(error.to_string());
        }
        self.apply_preferences();
        self.post_ui_state();
        Ok(self.get_preferences())
    }

    /// Returns active engine settings, profiles, keybinds, routing matrix, VMC avatar, and checklist mutes.
    pub fn get_engine_settings(&self) -> JsonValue {
        let (mut settings, mut user) = if let Some(engine) = self.overview.borrow().bridge.engine()
        {
            let catalog = engine.profile_catalog();
            (catalog.settings, catalog.user)
        } else {
            (
                self.config.list_settings_profiles(),
                self.config.list_user_profiles(),
            )
        };
        let sentry_configured = configured_sentry_dsn().is_some();
        let snapshot = match self.config_snapshot() {
            Ok(snapshot) => snapshot,
            Err(error) => {
                return json!({
                    "values": {}, "profiles": { "settings": settings, "user": user },
                    "mutedChecklist": [], "shortcuts": [], "routing": null,
                    "driverBindings": "unavailable", "vmcAvatar": null, "vmcAvatars": [],
                    "vrcOscStatus": null, "vmcStatus": null,
                    "errorReportingConfigured": sentry_configured, "error": error,
                });
            }
        };
        include_active(&mut settings, &snapshot.global().selected_settings_profile);
        include_active(&mut user, &snapshot.global().selected_user_profile);
        let profile = snapshot.settings();
        let mut values = profile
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
        let muted = CHECKLIST_NAMES
            .iter()
            .enumerate()
            .filter_map(|(index, name)| profile.checklist_step_muted(name).then_some(index + 1))
            .collect::<Vec<_>>();
        let shortcuts: Vec<JsonValue> = profile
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
            .collect();
        let (tracked_bones, driver_connected) = self
            .overview
            .borrow()
            .bridge
            .engine()
            .map(|engine| {
                let cal = engine.calibration_status();
                (cal.tracked_physical_bones, cal.driver_connected)
            })
            .unwrap_or((0, false));
        let osc = snapshot.osc_bridges();
        let vrc_active = osc[0].is_some();
        let vmc_active = osc[1].is_some();
        let matrix = profile.routing_matrix(
            tracked_bones,
            driver_connected && profile.driver_enabled(),
            vrc_active,
            vmc_active,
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
        let driver_bindings = if !self.is_attached() {
            "unavailable"
        } else if !profile.driver_enabled() {
            "disabled"
        } else if driver_connected {
            "connected"
        } else {
            "waiting"
        };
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
        let vrm_entries = {
            let _guard = VRM_LIBRARY_LOCK.lock().unwrap_or_else(|e| e.into_inner());
            load_vrm_library(&self.config)
        };
        let vmc_avatar = profile
            .vmc_vrm_json()
            .map(|raw| vrm_display_name(raw, saved_vmc_name));
        let vmc_avatars: Vec<JsonValue> = vrm_entries
            .iter()
            .map(|entry| {
                json!({
                    "id": entry.id,
                    "name": entry.name,
                    "active": active_vmc_id == Some(entry.id.as_str()),
                })
            })
            .collect();
        let (vrc_osc_status, vmc_status) = self
            .overview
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
            .unwrap_or((JsonValue::Null, JsonValue::Null));
        wire_object([
            ("values", JsonValue::Object(values)),
            (
                "profiles",
                wire_object([("settings", settings.into()), ("user", user.into())]),
            ),
            ("mutedChecklist", muted.into()),
            ("shortcuts", JsonValue::Array(shortcuts)),
            ("routing", JsonValue::Object(routing)),
            ("driverBindings", driver_bindings.into()),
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

    /// Updates a persisted global keybind chord and trigger delay.
    pub fn set_keybind(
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
        Ok(self.get_engine_settings())
    }

    /// Updates manual bone routing for one output at the caller's captured profile epoch.
    pub fn set_bone_routing(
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
        Ok(self.get_engine_settings())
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

    fn log_vmc(&self, level: LogLevel, message: impl Into<Box<str>>) {
        if let Some(engine) = self.overview.borrow().bridge.engine() {
            engine.push_log(level, "vmc", message);
        }
    }

    /// Validates a `.vrm`/`.glb` (or JSON) avatar file, saves it to the model library,
    /// and selects it in the active settings profile.
    pub fn add_vmc_avatar_glb(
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

    fn add_vmc_avatar_glb_inner(
        &mut self,
        name: &str,
        bytes: &[u8],
        epoch: u64,
    ) -> Result<(JsonValue, String), String> {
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
        self.check_current_epoch(epoch)?;
        let display_name = vrm_display_name(json_str, (!name.trim().is_empty()).then_some(name));

        let (entry_id, created_new) = {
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
                (id, false)
            } else {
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
                    name: display_name.clone(),
                    added_unix_secs: now_secs,
                });
                if let Err(err) = save_vrm_library(&self.config, &library) {
                    let _ = fs::remove_file(&model_path);
                    return Err(err);
                }
                self.vrm_library = library;
                (id, true)
            }
        };

        let prev_vrm_json = self
            .config_snapshot()
            .ok()
            .and_then(|snap| snap.settings().vmc_vrm_json().map(str::to_owned));
        if let Err(err) = self.run_command_checked(Command::SetVmcVrmJson {
            vrm_json: Some(json_str.into()),
            epoch: ProfileEpoch(epoch),
        }) {
            if created_new {
                self.rollback_new_vrm_entry(&entry_id);
            }
            return Err(err);
        }

        if let Err(err) = self.set_active_vmc_avatar_prefs(Some((&entry_id, &display_name))) {
            let _ = self.run_command_checked(Command::SetVmcVrmJson {
                vrm_json: prev_vrm_json.map(Into::into),
                epoch: ProfileEpoch(epoch),
            });
            if created_new {
                self.rollback_new_vrm_entry(&entry_id);
            }
            return Err(err);
        }
        Ok((self.get_engine_settings(), display_name))
    }

    /// Selects a previously saved VRM model from the saved library for the active settings profile.
    pub fn select_vmc_avatar(&mut self, id: String, epoch: u64) -> Result<JsonValue, String> {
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
        Ok((self.get_engine_settings(), entry.name))
    }

    /// Removes a VRM model from the saved library. If active in the current profile, clears it there too.
    pub fn remove_vmc_avatar(&mut self, id: String, epoch: u64) -> Result<JsonValue, String> {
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
        Ok(self.get_engine_settings())
    }

    /// Clears the active settings profile's VMC avatar geometry.
    pub fn clear_vmc_avatar(&mut self, epoch: u64) -> Result<JsonValue, String> {
        let result = (|| -> Result<JsonValue, String> {
            self.run_command_checked(Command::SetVmcVrmJson {
                vrm_json: None,
                epoch: ProfileEpoch(epoch),
            })?;
            self.set_active_vmc_avatar_prefs(None)?;
            Ok(self.get_engine_settings())
        })();
        match &result {
            Ok(_) => self.log_vmc(LogLevel::Info, "Cleared active VRM avatar"),
            Err(err) => self.log_vmc(LogLevel::Warn, format!("Failed to clear VRM avatar: {err}")),
        }
        result
    }

    /// Validates and saves a custom audio file for a feedback sound slot.
    pub fn set_custom_sound(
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

        let mut sounds = self
            .preferences
            .get("customSounds")
            .and_then(JsonValue::as_object)
            .cloned()
            .unwrap_or_default();
        sounds.insert(
            slot.clone(),
            json!({
                "fileName": display,
                "storedFile": stored_file,
            }),
        );
        let result = self.set_preference("customSounds".into(), JsonValue::Object(sounds));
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
        result
    }

    /// Removes any custom audio override for a feedback sound slot.
    pub fn clear_custom_sound(&mut self, slot: String) -> Result<JsonValue, String> {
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
        let result = self.set_preference("customSounds".into(), JsonValue::Object(sounds));
        if result.is_ok()
            && let Some(stored_file) = prev_file
            && is_valid_slot_sound_filename(&slot, &stored_file)
        {
            let _ = fs::remove_file(custom_sounds_dir(&self.config).join(stored_file));
        }
        result
    }

    /// Reads the stored custom audio bytes for a feedback sound slot, or returns `null`.
    pub fn read_custom_sound(&self, slot: String) -> Result<Option<Vec<u8>>, String> {
        if !CUSTOM_SOUND_SLOTS.contains(&slot.as_str()) {
            return Err(format!("unknown sound slot: {slot}"));
        }
        let Some(stored_file) = self
            .preferences
            .get("customSounds")
            .and_then(JsonValue::as_object)
            .and_then(|map| map.get(&slot))
            .and_then(|entry| entry.get("storedFile"))
            .and_then(JsonValue::as_str)
        else {
            return Ok(None);
        };
        if !is_valid_slot_sound_filename(&slot, stored_file) {
            return Ok(None);
        }
        match fs::read(custom_sounds_dir(&self.config).join(stored_file)) {
            Ok(bytes) => Ok(Some(bytes)),
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(err) => Err(err.to_string()),
        }
    }

    /// Evaluates VRChat IK configuration warnings on supported desktop platforms, or returns null.
    pub fn get_vrc_warnings(&self) -> JsonValue {
        let overview = self.overview.borrow();
        let Some(engine) = overview.bridge.engine() else {
            return JsonValue::Null;
        };
        match engine.vrc_warnings() {
            Some(reports) => JsonValue::Array(reports.iter().map(vrc_warning_json).collect()),
            None => JsonValue::Null,
        }
    }

    /// Mutes or unmutes a VRChat configuration warning and returns the updated report.
    pub fn set_vrc_warning_muted(&mut self, id: String, muted: bool) -> Result<JsonValue, String> {
        self.run_command(Command::SetVrcWarningMuted {
            id: id.into_boxed_str(),
            muted,
        })?;
        Ok(self.get_vrc_warnings())
    }

    /// Returns the bounded in-memory server log history merged chronologically with recent external driver logs.
    pub fn get_logs(&self) -> JsonValue {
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

    /// Returns a lightweight metadata-only revision token for live server and external logs.
    pub fn get_logs_revision(&self) -> String {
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

    /// Clears the in-memory server log ring buffer and hides pre-existing external driver log lines.
    pub fn clear_logs(&self) {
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

    /// Returns per-tracker connection health metrics and the bounded session event log.
    pub fn get_connection_health(&self) -> JsonValue {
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

    /// Clears the recorded session connection event log while retaining active tracker drop counts.
    pub fn clear_connection_events(&self) -> Result<(), String> {
        self.run_command(Command::ClearConnectionEvents)
    }

    /// Lists exported server log files and external OpenVR driver / bindings-provider log files.
    pub fn list_log_files(&self) -> JsonValue {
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

    /// Reads structured entries from a listed log file (up to 4 MiB / 10,000 lines).
    pub fn read_log_file(&self, file_id: String) -> Result<JsonValue, String> {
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

    /// Opens `<config_dir>/logs` in the system file manager.
    pub fn open_logs_directory(&self) -> Result<(), String> {
        let logs_dir = self.config.directory().join("logs");
        open_directory_in_os(&logs_dir)
    }

    /// Returns rich tracking checklist evaluation details (enabled bits, public networks, SteamVR/Standable, affected trackers).
    pub fn get_checklist_details(&self) -> JsonValue {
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

    /// Unblocks and enables the SlimeVR OpenVR driver via SteamVR's local web helper.
    pub async fn enable_steamvr_driver(this: Instance<Self>) -> Result<(), String> {
        let _ = &this;
        blocking(slimevr_host::steamvr_status::enable_steamvr_driver)
            .await
            .map_err(|err| err.to_string())?
    }

    /// Returns a live maintenance snapshot for SteamVR drivers, bindings provider, and tools.
    pub async fn maintenance_status(this: Instance<Self>) -> Result<JsonValue, String> {
        use slimevr_host::BindingsProviderState;
        use slimevr_host::steamvr_driver::inspect_steamvr_driver_paths;
        use slimevr_host::steamvr_status::{
            BUNDLED_DRIVER_ID, UPSTREAM_DRIVER_ID, fetch_steamvr_drivers,
            is_steamvr_process_running,
        };

        let engine = this.with(|session| session.overview.borrow().bridge.engine().cloned());
        blocking(move || {
            let platform = if cfg!(target_os = "windows") {
                "windows"
            } else if cfg!(target_os = "macos") {
                "macos"
            } else {
                "linux"
            };

            let paths = inspect_steamvr_driver_paths();
            let steamvr_running = is_steamvr_process_running();
            let live_report = if steamvr_running {
                fetch_steamvr_drivers().ok()
            } else {
                None
            };
            let (bundled_disk_en, bundled_disk_blocked) = paths
                .steamvr_settings_file
                .as_deref()
                .map(|p| read_steamvr_settings_driver_state(p, BUNDLED_DRIVER_ID))
                .unwrap_or((None, false));
            let (official_disk_en, official_disk_blocked) = paths
                .steamvr_settings_file
                .as_deref()
                .map(|p| read_steamvr_settings_driver_state(p, UPSTREAM_DRIVER_ID))
                .unwrap_or((None, false));

            let bundled_registered = !paths.bundled_registered_paths.is_empty()
                || live_report.is_some_and(|r| r.bundled_installed);
            let official_detected = !paths.official_detected_paths.is_empty()
                || live_report.is_some_and(|r| r.upstream_installed);
            let bundled_enabled = live_report.map(|r| r.bundled_enabled).or(bundled_disk_en);
            let bundled_blocked =
                live_report.map_or(bundled_disk_blocked, |r| r.bundled_blocked_by_safe_mode);
            let official_enabled = live_report.map(|r| r.upstream_enabled).or(official_disk_en);
            let official_blocked =
                live_report.map_or(official_disk_blocked, |r| r.upstream_blocked_by_safe_mode);
            let conflict_both_enabled = live_report.map_or(
                bundled_registered
                    && official_detected
                    && bundled_enabled.unwrap_or(true)
                    && official_enabled.unwrap_or(true),
                |r| r.conflict_both_enabled,
            );

            let driver_connected = engine
                .as_ref()
                .is_some_and(|e| e.calibration_status().driver_connected);
            let bp_health = engine
                .as_ref()
                .map(|e| e.bindings_provider_health())
                .unwrap_or_default();
            let bp_auto_start = engine
                .as_ref()
                .is_none_or(|e| e.bindings_provider_auto_start());
            let (bp_state, bp_pid) = match &bp_health.state {
                BindingsProviderState::Disabled => ("disabled", None),
                BindingsProviderState::Stopped => ("stopped", None),
                BindingsProviderState::WaitingForSteamVr => ("waiting_for_steamvr", None),
                BindingsProviderState::BinaryMissing => ("binary_missing", None),
                BindingsProviderState::Running { pid } => ("running", Some(*pid)),
                BindingsProviderState::Failed { .. } => ("failed", None),
            };
            let bp_bin = slimevr_host::discover_bindings_provider_binary();
            let app_dir = discover_app_directory();
            let tools_launcher = discover_maintenance_tools_launcher();

            json!({
                "platform": platform,
                "steamvr": {
                    "running": steamvr_running,
                    "openvrFound": paths.openvr_paths_file.is_some(),
                    "bundledDirFound": paths.bundled_dir.is_some(),
                    "bundledRegistered": bundled_registered,
                    "bundledPaths": paths.bundled_registered_paths.iter().map(|p| p.display().to_string()).collect::<Vec<_>>(),
                    "bundledEnabled": bundled_enabled,
                    "bundledBlocked": bundled_blocked,
                    "officialDetected": official_detected,
                    "officialPaths": paths.official_detected_paths.iter().map(|p| p.display().to_string()).collect::<Vec<_>>(),
                    "officialEnabled": official_enabled,
                    "officialBlocked": official_blocked,
                    "driverConnected": driver_connected,
                    "conflictBothEnabled": conflict_both_enabled,
                },
                "bindingsProvider": {
                    "state": bp_state,
                    "pid": bp_pid,
                    "launchCount": bp_health.launch_count,
                    "lastError": bp_health.last_error,
                    "autoStart": bp_auto_start,
                    "binaryFound": bp_bin.is_some(),
                    "binaryPath": bp_bin.map(|p| p.display().to_string()),
                },
                "tools": {
                    "appDir": app_dir.map(|p| p.display().to_string()),
                    "toolsLauncherFound": tools_launcher.is_some(),
                    "toolsLauncherPath": tools_launcher.map(|p| p.display().to_string()),
                },
            })
        })
        .await
        .map_err(|err| err.to_string())
    }

    /// Executes a SteamVR OpenVR driver maintenance action (`register`, `unregister`,
    /// `switch_rust`, `switch_official`) natively in Rust without spawning PowerShell.
    pub async fn steamvr_driver_action(
        this: Instance<Self>,
        action: String,
    ) -> Result<String, String> {
        let _ = &this;
        blocking(move || run_steamvr_driver_action(&action))
            .await
            .map_err(|err| err.to_string())?
    }

    /// Sets whether the bindings provider automatically starts alongside SteamVR.
    pub fn set_bindings_provider_auto_start(&self, enabled: bool) -> Result<(), String> {
        let overview = self.overview.borrow();
        let engine = overview
            .bridge
            .engine()
            .ok_or_else(|| "engine not attached".to_owned())?;
        engine.set_bindings_provider_auto_start(enabled);
        Ok(())
    }

    /// Returns whether SteamVR startup/exit lifecycle integration is supported on this host OS.
    pub fn steamvr_lifecycle_supported(&self) -> bool {
        crate::steamvr_autolaunch::is_supported()
    }

    /// Reads whether `SlimeVR-Rust` is currently enabled to launch with SteamVR and refreshes its manifest path.
    pub async fn read_start_with_steamvr(this: Instance<Self>) -> Result<Option<bool>, String> {
        let dir = this.with(|session| session.config.directory().to_path_buf());
        blocking(move || {
            let exe = std::env::current_exe()
                .map_err(|err| format!("could not resolve current executable path: {err}"))?;
            crate::steamvr_autolaunch::read_and_refresh_autolaunch(&dir, &exe)
        })
        .await
        .map_err(|err| err.to_string())?
    }

    /// Registers or unregisters `SlimeVR-Rust` as a SteamVR startup overlay application.
    pub async fn sync_start_with_steamvr(
        this: Instance<Self>,
        enabled: bool,
    ) -> Result<(), String> {
        let dir = this.with(|session| session.config.directory().to_path_buf());
        blocking(move || {
            let exe = std::env::current_exe()
                .map_err(|err| format!("could not resolve current executable path: {err}"))?;
            crate::steamvr_autolaunch::sync_autolaunch(&dir, &exe, enabled)
        })
        .await
        .map_err(|err| err.to_string())?
    }

    /// Sends a manual lifecycle command (`start`, `stop`, `restart`, `disable`) to the bindings provider.
    pub async fn bindings_provider_action(
        this: Instance<Self>,
        action: String,
    ) -> Result<(), String> {
        use slimevr_host::BindingsProviderCommand;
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
            let _ =
                engine.control_bindings_provider_and_wait(cmd, std::time::Duration::from_secs(2));
        })
        .await
        .map_err(|err| err.to_string())
    }

    /// Opens the application installation/portable directory in the OS file manager.
    pub fn open_app_directory(&self) -> Result<(), String> {
        let dir = discover_app_directory()
            .ok_or_else(|| "could not determine application directory".to_owned())?;
        open_directory_in_os(&dir)
    }

    /// Opens the bundled interactive maintenance tools script visibly via the OS shell.
    pub fn open_maintenance_tools(&self) -> Result<(), String> {
        let launcher = discover_maintenance_tools_launcher()
            .ok_or_else(|| "maintenance tools script not found alongside application".to_owned())?;
        open_file_in_os(&launcher)
    }

    /// Updates or disconnects the local Discord Rich Presence IPC activity.
    pub fn sync_discord_presence(&self, enabled: bool, activity: Option<String>) {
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
                env!("SLIMEVR_APP_NAME"),
                env!("SLIMEVR_APP_VERSION")
            ),
        }));
    }

    /// Exports retained server logs meeting `min_level` into `<config_dir>/logs/` and returns the file path.
    pub fn export_logs(&self, min_level: Option<String>) -> Result<String, String> {
        let overview = self.overview.borrow();
        let engine = overview.bridge.engine().ok_or("engine not attached")?;
        let parsed = match min_level
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            Some(level) => {
                Some(LogLevel::parse(level).ok_or_else(|| format!("unknown log level: {level}"))?)
            }
            None => None,
        };
        let path = engine.export_logs(parsed).map_err(|err| err.to_string())?;
        Ok(path.display().to_string())
    }

    /// Exports either a specific viewed log file or selected log sources (including historical and
    /// external driver/provider logs) into `<config_dir>/logs/` and returns the resulting path.
    pub fn export_logs_filtered(
        &self,
        min_level: Option<String>,
        source_filter: Option<String>,
        file_id: Option<String>,
    ) -> Result<String, String> {
        let overview = self.overview.borrow();
        let engine = overview.bridge.engine().ok_or("engine not attached")?;
        let parsed = match min_level
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            Some(level) => {
                Some(LogLevel::parse(level).ok_or_else(|| format!("unknown log level: {level}"))?)
            }
            None => None,
        };
        let path = engine
            .export_logs_filtered(parsed, source_filter.as_deref(), file_id.as_deref())
            .map_err(|err| err.to_string())?;
        Ok(path.display().to_string())
    }

    /// Returns Stay Aligned enabled state, recorded poses, and active recording status.
    pub fn get_stay_aligned_state(&self) -> JsonValue {
        let Ok(snapshot) = self.config_snapshot() else {
            return JsonValue::Null;
        };
        let enabled = snapshot.settings().stay_aligned_enabled();
        let pause_centering_when_not_upright = snapshot
            .settings()
            .stay_aligned_pause_centering_when_not_upright();
        let user_poses = &snapshot.user().stay_aligned_poses;
        let mut poses = Map::new();
        for preset in [
            StayAlignedPreset::Standing,
            StayAlignedPreset::SittingChair,
            StayAlignedPreset::FlatGround,
        ] {
            let saved = user_poses.get(preset.config_key());
            let entry = match saved {
                Some(cfg) if cfg.recorded => json!({
                    "source": "recorded",
                    "enabled": cfg.enabled,
                    "angles": {
                        "upperLeg": cfg.upper_leg_angle_in_deg,
                        "lowerLeg": cfg.lower_leg_angle_in_deg,
                        "foot": cfg.foot_angle_in_deg,
                    }
                }),
                Some(cfg) => json!({
                    "source": "unrecorded",
                    "enabled": cfg.enabled,
                }),
                None => json!({
                    "source": "unrecorded",
                    "enabled": false,
                }),
            };
            poses.insert(stay_aligned_preset_wire(preset).to_owned(), entry);
        }
        let cal = self
            .overview
            .borrow()
            .bridge
            .engine()
            .map(|engine| engine.calibration_status());
        let recording = cal
            .as_ref()
            .and_then(|status| status.stay_aligned_recording.as_ref())
            .map(|rec| {
                let (phase, message) = match &rec.phase {
                    StayAlignedRecordingPhase::Running => ("running", None),
                    StayAlignedRecordingPhase::Completed => ("completed", None),
                    StayAlignedRecordingPhase::Cancelled => ("cancelled", None),
                    StayAlignedRecordingPhase::Failed(msg) => ("failed", msg.as_deref()),
                };
                let mut obj = Map::new();
                obj.insert("id".into(), rec.id.into());
                obj.insert("pose".into(), stay_aligned_preset_wire(rec.pose).into());
                obj.insert("phase".into(), phase.into());
                if let Some(msg) = message {
                    obj.insert("message".into(), msg.into());
                }
                if let Some(reason) = rec.failure {
                    obj.insert("reason".into(), reason.wire_code().into());
                }
                JsonValue::Object(obj)
            });
        let detected_pose = cal
            .as_ref()
            .and_then(|status| status.stay_aligned_detected_pose)
            .map(stay_aligned_preset_wire);
        let missing_mask = cal
            .as_ref()
            .map_or(0, |status| status.stay_aligned_missing_parts);
        let mut missing_parts = Vec::new();
        for (bit, name) in [
            (0_u8, "UPPER_BODY"),
            (1, "LEFT_UPPER_LEG"),
            (2, "RIGHT_UPPER_LEG"),
            (3, "LEFT_LOWER_LEG"),
            (4, "RIGHT_LOWER_LEG"),
        ] {
            if (missing_mask & (1 << bit)) != 0 {
                missing_parts.push(JsonValue::String(name.to_owned()));
            }
        }
        wire_object([
            ("enabled", enabled.into()),
            (
                "pauseCenteringWhenNotUpright",
                pause_centering_when_not_upright.into(),
            ),
            ("poses", JsonValue::Object(poses)),
            ("recording", recording.into()),
            ("detectedPose", detected_pose.into()),
            ("missingParts", JsonValue::Array(missing_parts)),
        ])
    }

    /// Enables or disables tap/button setup mode for Assign Trackers.
    pub fn set_tap_setup_mode(&mut self, enabled: bool) -> Result<(), String> {
        self.run_command(Command::SetTapSetupMode(enabled))
    }

    /// Returns the latest tap/button setup-mode trigger `{ seq, key }` or `null`.
    pub fn poll_tap_setup(&self) -> JsonValue {
        let Some((seq, key)) = self
            .overview
            .borrow()
            .bridge
            .engine()
            .and_then(|engine| engine.calibration_status().last_tap_setup)
        else {
            return JsonValue::Null;
        };
        json!({
            "seq": seq,
            "key": { "slot": key.slot, "generation": key.generation.get() }
        })
    }

    /// Toggles Stay Aligned globally and returns the updated Stay Aligned state.
    pub fn set_stay_aligned_enabled(&mut self, enabled: bool) -> Result<JsonValue, String> {
        self.run_command(Command::SetEngineSetting {
            key: "stayAlignedEnabled".into(),
            json: enabled.to_string().into_boxed_str(),
        })?;
        Ok(self.get_stay_aligned_state())
    }

    /// Toggles whether Stay Aligned pauses moving yaw centering outside Standing/Sitting poses.
    pub fn set_stay_aligned_pause_not_upright(
        &mut self,
        enabled: bool,
    ) -> Result<JsonValue, String> {
        self.run_command(Command::SetEngineSetting {
            key: "stayAlignedPauseNotUpright".into(),
            json: enabled.to_string().into_boxed_str(),
        })?;
        Ok(self.get_stay_aligned_state())
    }

    /// Toggles a recorded Stay Aligned pose and returns the updated Stay Aligned state.
    pub fn set_stay_aligned_pose_enabled(
        &mut self,
        pose: String,
        enabled: bool,
    ) -> Result<JsonValue, String> {
        self.run_command(Command::SetStayAlignedPoseEnabled {
            pose: parse_stay_aligned_preset(&pose)?,
            enabled,
        })?;
        Ok(self.get_stay_aligned_state())
    }

    /// Clears a recorded Stay Aligned pose and returns the updated Stay Aligned state.
    pub fn reset_stay_aligned_pose(&mut self, pose: String) -> Result<JsonValue, String> {
        self.run_command(Command::ResetStayAlignedPose {
            pose: parse_stay_aligned_preset(&pose)?,
        })?;
        Ok(self.get_stay_aligned_state())
    }

    /// Cancels an active Stay Aligned pose recording.
    pub fn cancel_stay_aligned_pose_recording(&mut self) -> Result<JsonValue, String> {
        self.run_command(Command::CancelStayAlignedPoseRecording)?;
        Ok(self.get_stay_aligned_state())
    }

    /// Returns user eye/standing height, bone proportion measurements, and calibration job status.
    pub fn get_user_proportions(&self) -> JsonValue {
        let Ok(snapshot) = self.config_snapshot() else {
            return JsonValue::Null;
        };
        let user = snapshot.user();
        let eye_height = f64::from(user.user_height);
        let standing_height = eye_height / EYE_HEIGHT_RATIO;
        let resolved = user.skeleton_proportions();
        let defaults = SkeletonProportions::for_eye_height(Metres(user.user_height));
        let custom_proportions = proportion_entries(&resolved)
            .iter()
            .zip(proportion_entries(&defaults).iter())
            .any(|((_, actual, _, _), (_, expected, _, _))| (actual - expected).abs() > 1e-4);
        let measurements: Vec<JsonValue> = proportion_entries(&resolved)
            .into_iter()
            .map(|(bone, metres, min, max)| {
                wire_object([
                    ("bone", bone.into()),
                    ("metres", json!(metres)),
                    ("minMetres", json!(min)),
                    ("maxMetres", json!(max)),
                ])
            })
            .collect();
        let cal = self
            .overview
            .borrow()
            .bridge
            .engine()
            .map(|engine| engine.calibration_status());
        let height_cal = cal.as_ref().map(|c| {
            wire_object([
                ("status", height_status_str(c.height_status).into()),
                (
                    "eyeHeightMetres",
                    c.height_result_metres.map(|v| json!(v)).into(),
                ),
            ])
        });
        let step_mounting = cal.as_ref().map(|c| {
            wire_object([(
                "status",
                step_mounting_status_str(c.step_mounting_lifecycle, c.step_mounting_status).into(),
            )])
        });
        let autobone = cal.as_ref().map(|c| autobone_status_json(&c.autobone));
        wire_object([
            ("eyeHeightMetres", json!(eye_height)),
            ("standingHeightMetres", json!(standing_height)),
            ("customProportions", custom_proportions.into()),
            ("measurements", JsonValue::Array(measurements)),
            ("heightCalibration", height_cal.into()),
            ("stepMounting", step_mounting.into()),
            ("autobone", autobone.into()),
            (
                "mountingAvailable",
                cal.is_some_and(|c| c.mounting_available).into(),
            ),
        ])
    }

    /// Applies standing height in metres (scaled by 0.936 eye-height ratio) to the active user profile.
    pub fn set_user_height(
        &mut self,
        standing_height_metres: f64,
        epoch: u64,
    ) -> Result<JsonValue, String> {
        if !standing_height_metres.is_finite() || standing_height_metres <= 0.0 {
            return Err("invalid standing height".into());
        }
        let eye_height_metres = (standing_height_metres * EYE_HEIGHT_RATIO) as f32;
        self.run_command(Command::SetUserEyeHeight {
            eye_height_metres,
            epoch: ProfileEpoch(epoch),
        })?;
        Ok(self.get_user_proportions())
    }

    /// Applies one or more proportion edits (or resets defaults) atomically at the active profile epoch.
    pub fn set_bone_proportions(
        &mut self,
        updates: JsonValue,
        reset_to_defaults: bool,
        epoch: u64,
    ) -> Result<JsonValue, String> {
        let mut parsed = Vec::new();
        if let JsonValue::Object(map) = updates {
            for (bone, val) in map {
                let metres = val
                    .as_f64()
                    .ok_or_else(|| format!("invalid measurement for {bone}"))?
                    as f32;
                parsed.push((bone.into_boxed_str(), metres));
            }
        }
        self.run_command(Command::SetBoneProportions {
            updates: parsed.into_boxed_slice(),
            reset_to_defaults,
            epoch: ProfileEpoch(epoch),
        })?;
        Ok(self.get_user_proportions())
    }

    /// Cancels an active VR height calibration session.
    pub fn cancel_height_calibration(&mut self) -> Result<JsonValue, String> {
        self.run_command(Command::CancelHeightCalibration)?;
        Ok(self.get_user_proportions())
    }

    /// Cancels an active Step Mounting calibration session.
    pub fn cancel_step_mounting(&mut self) -> Result<JsonValue, String> {
        self.run_command(Command::CancelStepMounting)?;
        Ok(self.get_user_proportions())
    }

    /// Starts an AutoBone recording session at the active profile epoch.
    pub fn start_autobone_recording(
        &mut self,
        preserve_user_height: bool,
        epoch: u64,
    ) -> Result<JsonValue, String> {
        self.run_command(Command::AutoBone(AutoBoneCommand::StartRecording {
            preserve_user_height,
            epoch: ProfileEpoch(epoch),
        }))?;
        Ok(self.get_user_proportions())
    }

    /// Finishes movement capture early and begins AutoBone optimization after a neutral hold.
    pub fn finish_autobone_recording(&mut self, job_id: u64) -> Result<JsonValue, String> {
        let job = NonZeroU64::new(job_id)
            .map(JobId)
            .ok_or_else(|| "invalid autobone job id".to_owned())?;
        self.run_command(Command::AutoBone(AutoBoneCommand::FinishRecording { job }))?;
        Ok(self.get_user_proportions())
    }

    /// Cancels or dismisses an AutoBone recording, worker job, result, or error state.
    pub fn cancel_autobone(&mut self, job_id: u64) -> Result<JsonValue, String> {
        let job = NonZeroU64::new(job_id)
            .map(JobId)
            .ok_or_else(|| "invalid autobone job id".to_owned())?;
        self.run_command(Command::AutoBone(AutoBoneCommand::Cancel { job }))?;
        Ok(self.get_user_proportions())
    }

    /// Atomically applies ready AutoBone proportion estimates at the active profile epoch.
    pub fn apply_autobone(&mut self, job_id: u64, epoch: u64) -> Result<JsonValue, String> {
        let job = NonZeroU64::new(job_id)
            .map(JobId)
            .ok_or_else(|| "invalid autobone job id".to_owned())?;
        self.run_command(Command::AutoBone(AutoBoneCommand::Apply {
            job,
            epoch: ProfileEpoch(epoch),
        }))?;
        Ok(self.get_user_proportions())
    }

    /// Saves exported body proportions JSON into `<config_dir>/body-proportions.json`.
    pub fn export_proportions(&self, json_body: String) -> Result<String, String> {
        let dir = self.config.directory();
        fs::create_dir_all(dir)
            .map_err(|error| format!("could not create {}: {error}", dir.display()))?;
        let path = dir.join("body-proportions.json");
        fs::write(&path, json_body.as_bytes())
            .map_err(|error| format!("could not write {}: {error}", path.display()))?;
        if let Some(engine) = self.overview.borrow().bridge.engine() {
            engine.push_log(
                LogLevel::Info,
                "proportions",
                format!("Exported body proportions to {}", path.display()),
            );
        }
        Ok(path.display().to_string())
    }

    /// Returns discovered unapproved Wi-Fi trackers waiting for an explicit decision.
    pub fn get_pending_wifi_devices(&self) -> JsonValue {
        let overview = self.overview.borrow();
        let Some(engine) = overview.bridge.engine() else {
            return JsonValue::Array(Vec::new());
        };
        JsonValue::Array(
            engine
                .pending_wifi_devices()
                .into_iter()
                .map(|device| {
                    wire_object([
                        ("id", device.id.as_ref().into()),
                        ("name", device.id.as_ref().into()),
                        ("address", device.remote.ip().to_string().into()),
                    ])
                })
                .collect(),
        )
    }

    /// Accepts (`"accept"`) or dismisses (`"ignore"`) a pending Wi-Fi tracker.
    pub fn decide_wifi_device(
        &mut self,
        id: String,
        decision: String,
    ) -> Result<JsonValue, String> {
        match decision.as_str() {
            "accept" => {
                self.run_command(Command::AllowWifiDevice {
                    mac_or_host: id.into_boxed_str(),
                })?;
            }
            "ignore" => {
                if let Some(engine) = self.overview.borrow().bridge.engine() {
                    engine.dismiss_wifi_device(&id);
                }
            }
            _ => return Err(format!("unknown Wi-Fi decision: {decision}")),
        }
        Ok(self.get_pending_wifi_devices())
    }

    /// Discovers OTA-eligible Wi-Fi trackers and USB ESP serial targets.
    pub fn firmware_targets(&self) -> JsonValue {
        let overview = self.overview.borrow();
        let Some(engine) = overview.bridge.engine() else {
            return JsonValue::Array(Vec::new());
        };
        JsonValue::Array(
            engine
                .firmware_targets()
                .into_iter()
                .map(firmware_target_json)
                .collect(),
        )
    }

    /// Returns all active, completed, and failed firmware OTA jobs.
    pub fn firmware_jobs(&self) -> JsonValue {
        let overview = self.overview.borrow();
        let Some(engine) = overview.bridge.engine() else {
            return JsonValue::Array(Vec::new());
        };
        JsonValue::Array(
            engine
                .firmware()
                .jobs()
                .into_iter()
                .map(firmware_job_json)
                .collect(),
        )
    }

    /// Stages a local `.bin` firmware image in memory for ESP OTA uploads.
    pub fn firmware_stage_local_image(
        &self,
        name: String,
        bytes: Vec<u8>,
    ) -> Result<JsonValue, String> {
        let overview = self.overview.borrow();
        let engine = overview.bridge.engine().ok_or("engine not attached")?;
        let staged = engine.firmware().stage_local_image(name, bytes)?;
        Ok(wire_object([
            ("artifactId", staged.artifact_id.as_ref().into()),
            ("label", staged.label.as_ref().into()),
        ]))
    }

    /// Enqueues ArduinoOTA uploads for one or more targets using a staged artifact ID.
    pub fn firmware_enqueue_ota(
        &self,
        targets: JsonValue,
        artifact_id: String,
        version: String,
    ) -> Result<JsonValue, String> {
        let overview = self.overview.borrow();
        let engine = overview.bridge.engine().ok_or("engine not attached")?;
        let items = targets.as_array().ok_or("targets must be an array")?;
        let mut parsed = Vec::with_capacity(items.len());
        for item in items {
            let id = item
                .get("id")
                .and_then(JsonValue::as_str)
                .ok_or("missing target id")?;
            let label = item.get("label").and_then(JsonValue::as_str).unwrap_or(id);
            let host = item
                .get("host")
                .and_then(JsonValue::as_str)
                .ok_or("missing target host")?;
            let port = item
                .get("port")
                .and_then(JsonValue::as_u64)
                .and_then(|p| u16::try_from(p).ok())
                .unwrap_or(slimevr_host::esp_ota::OTA_PORT);
            let board_id = item
                .get("boardId")
                .and_then(JsonValue::as_str)
                .map(Box::from);
            parsed.push(FirmwareOtaTarget {
                id: id.into(),
                label: label.into(),
                host: host.into(),
                port,
                board_id,
            });
        }
        let jobs = engine.enqueue_firmware_ota(parsed, &artifact_id, version)?;
        Ok(JsonValue::Array(
            jobs.into_iter().map(firmware_job_json).collect(),
        ))
    }

    /// Retries a failed OTA upload job.
    pub fn firmware_retry(&self, job_id: String) -> Result<JsonValue, String> {
        let overview = self.overview.borrow();
        let engine = overview.bridge.engine().ok_or("engine not attached")?;
        let jobs = engine.retry_firmware_job(&job_id)?;
        Ok(JsonValue::Array(
            jobs.into_iter().map(firmware_job_json).collect(),
        ))
    }

    /// Selects an OSCQuery-discovered VRChat OSC target and returns refreshed engine settings.
    pub fn select_vrc_osc_target(&self, target_id: String) -> Result<JsonValue, String> {
        {
            let overview = self.overview.borrow();
            let engine = overview.bridge.engine().ok_or("engine not attached")?;
            engine.select_vrchat_osc_target(&target_id)?;
        }
        Ok(self.get_engine_settings())
    }

    /// Opens a native folder picker dialog and returns the selected directory path, or `null` when cancelled.
    pub async fn pick_directory(
        this: Instance<Self>,
        title: String,
    ) -> Result<Option<String>, String> {
        let _ = &this;
        blocking(move || pick_directory_in_os(&title))
            .await
            .map_err(|err| err.to_string())?
    }

    /// Opens a native save-file dialog and returns the chosen path, or `null` when cancelled.
    pub async fn pick_save_file(
        this: Instance<Self>,
        title: String,
        default_name: String,
        extension: String,
    ) -> Result<Option<String>, String> {
        let _ = &this;
        blocking(move || pick_save_file_in_os(&title, &default_name, &extension))
            .await
            .map_err(|err| err.to_string())?
    }

    /// Applies a setting to the active engine profile (or global consent) and schedules persistence.
    pub fn set_engine_setting(
        &mut self,
        key: String,
        value: JsonValue,
    ) -> Result<JsonValue, String> {
        if key == "errorReportingConsent" {
            let allowed = value
                .as_bool()
                .ok_or_else(|| "errorReportingConsent must be a boolean".to_owned())?;
            self.run_command(Command::SetErrorReportingConsent { allowed })?;
            return Ok(self.get_engine_settings());
        }
        self.run_command(Command::SetEngineSetting {
            key: key.into_boxed_str(),
            json: value.to_string().into_boxed_str(),
        })?;
        Ok(self.get_engine_settings())
    }

    /// Adds a default settings or user profile without activating it.
    pub fn create_profile(&mut self, kind: String, name: String) -> Result<JsonValue, String> {
        self.run_command(Command::CreateProfile {
            user: profile_is_user(&kind)?,
            name: name.into_boxed_str(),
        })?;
        Ok(self.get_engine_settings())
    }

    /// Duplicates an existing settings or user profile without activating it.
    pub fn duplicate_profile(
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
        Ok(self.get_engine_settings())
    }

    /// Renames a settings or user profile in place without changing active selection.
    pub fn rename_profile(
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
        Ok(self.get_engine_settings())
    }

    /// Removes an inactive profile and its backup.
    pub fn delete_profile(&mut self, kind: String, name: String) -> Result<JsonValue, String> {
        let user = profile_is_user(&kind)?;
        self.run_command(Command::DeleteProfile {
            user,
            name: name.clone().into_boxed_str(),
        })?;
        if !user {
            let _ = self.remove_vmc_avatar_prefs_for(&name);
        }
        Ok(self.get_engine_settings())
    }

    /// Changes the selected settings profile's persistent mute for a SolarXR checklist step.
    pub fn set_checklist_muted(&mut self, step: u32, muted: bool) -> Result<JsonValue, String> {
        let name = step
            .checked_sub(1)
            .and_then(|i| CHECKLIST_NAMES.get(i as usize))
            .ok_or_else(|| format!("unknown checklist step: {step}"))?;
        self.run_command(Command::SetChecklistMuted {
            step: (*name).into(),
            muted,
        })?;
        Ok(self.get_engine_settings())
    }

    /// Resets GUI preferences, engine tracking settings, or both to defaults.
    ///
    /// # Errors
    /// Throws if `scope` is unrecognized, saving fails, or the engine command fails.
    pub fn reset_settings(&mut self, scope: String) -> Result<JsonValue, String> {
        if !matches!(scope.as_str(), "gui" | "server" | "all") {
            return Err(format!("unsupported reset scope: {scope}"));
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
            self.config
                .save_ui_preferences(&json)
                .map_err(|err| err.to_string())?;
            self.preferences = next;
            self.apply_preferences();
            self.post_ui_state();
        }
        Ok(json!({
            "preferences": JsonValue::Object(self.preferences.clone()),
            "engine": self.get_engine_settings(),
        }))
    }

    /// Opens a serial console. Null selects the first recognized USB device.
    pub fn serial_start(
        &mut self,
        selection: Option<String>,
        baud: u32,
    ) -> Result<JsonValue, String> {
        self.serial
            .start(selection.as_deref(), baud)
            .map(serial_json)
    }

    /// Returns current port availability and the active console's bounded line history.
    pub fn serial_poll(&mut self) -> JsonValue {
        serial_json(self.serial.poll())
    }

    /// Sends a supported console command to the named open port.
    pub fn serial_send_command(&mut self, port: String, command: String) -> Result<(), String> {
        self.serial.send_command(&port, &command)
    }

    /// Sends a raw custom command line to the named open port.
    pub fn serial_send_raw_command(&mut self, port: String, command: String) -> Result<(), String> {
        self.serial.send_raw_command(&port, &command)
    }

    /// Disconnects the currently open serial port while preserving retained log lines.
    pub fn serial_disconnect(&mut self) -> JsonValue {
        serial_json(self.serial.disconnect())
    }

    /// Exports plain-text serial console output to `<config_dir>/logs/serial-logs-<secs>.txt`.
    pub fn serial_export_logs(&self, content: String) -> Result<String, String> {
        let dir = self.config.directory().join("logs");
        std::fs::create_dir_all(&dir).map_err(|err| format!("create logs dir: {err}"))?;
        let secs = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_secs());
        let path = dir.join(format!("serial-logs-{secs}.txt"));
        std::fs::write(&path, content.as_bytes())
            .map_err(|err| format!("write {}: {err}", path.display()))?;
        Ok(path.display().to_string())
    }

    /// Provisions Wi-Fi credentials on the selected ESP bridge.
    pub fn serial_set_wifi(
        &mut self,
        port: String,
        ssid: String,
        password: String,
    ) -> Result<(), String> {
        self.serial.set_wifi(&port, &ssid, &password)
    }

    /// Clears retained serial console output without closing the active USB port.
    pub fn serial_clear(&self) {
        self.serial.clear();
    }

    /// Closes the serial port and stops its reader.
    pub fn serial_stop(&mut self) {
        self.serial.stop();
    }

    /// Scans standard OS locations for SlimeVR (`vrconfig.yml` and `v22` JSON) installations.
    pub async fn discover_official_configs(this: Instance<Self>) -> Result<JsonValue, String> {
        let own_dir = this.with(|session| session.config.directory().to_path_buf());
        let found = blocking(move || discover_official_configs(Some(&own_dir)))
            .await
            .map_err(|err| err.to_string())?;
        Ok(JsonValue::Array(
            found.into_iter().map(discovered_official_json).collect(),
        ))
    }

    /// Imports a SlimeVR file or `v22` directory into this session's store and live engine.
    pub async fn import_official_config_path(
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

    /// Imports raw SlimeVR configuration text (`vrconfig.yml` or `.json`) into this session.
    pub async fn import_official_config_content(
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

    /// Static helper scanning standard OS locations for SlimeVR configurations.
    pub async fn discover_official_configs_auto() -> Result<JsonValue, String> {
        let own_dir = config_dir();
        let found = blocking(move || discover_official_configs(Some(&own_dir)))
            .await
            .map_err(|err| err.to_string())?;
        Ok(JsonValue::Array(
            found.into_iter().map(discovered_official_json).collect(),
        ))
    }

    /// Static helper importing a SlimeVR path into the shared runtime and config directory.
    pub async fn import_official_config_from_path_auto(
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

    /// Static helper importing raw SlimeVR config text into the shared runtime and config directory.
    pub async fn import_official_config_from_content_auto(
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
            let store = ConfigStore::new(dir);
            import_official_config_from_str(&file_name, &raw, &store, engine.as_ref(), mode)
        })
        .await
        .map_err(|err| err.to_string())??;
        notify_active_overview();
        Ok(official_import_result_json(result))
    }

    /// Temporarily admits a Wi-Fi tracker, or any new tracker when no MAC is given.
    pub fn allow_wifi_discovery(
        &self,
        mac_or_any: Option<String>,
        duration_secs: u32,
    ) -> Result<(), String> {
        let overview = self.overview.borrow();
        let engine = overview.bridge.engine().ok_or("engine not attached")?;
        engine
            .allow_wifi_device(
                mac_or_any.as_deref(),
                Duration::from_secs(u64::from(duration_secs)),
            )
            .map_err(|err| err.to_string())
    }

    /// Sets the durable receiver label. Null or an empty name restores its hardware name.
    pub fn rename_dongle(&mut self, dongle_id: String, name: Option<String>) -> Result<(), String> {
        if dongle_id.trim().is_empty() {
            return Err("missing dongle id".into());
        }
        let name = name
            .as_deref()
            .map(str::trim)
            .filter(|name| !name.is_empty())
            .map(Box::from);
        self.run_command(Command::RenameDongle {
            id: dongle_id.into_boxed_str(),
            name,
        })
    }

    /// Sets the durable tracker label. Null or a blank name restores its hardware name.
    pub fn rename_tracker(
        &mut self,
        persistent_id: String,
        name: Option<String>,
    ) -> Result<(), String> {
        let name = name
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(Box::from);
        self.run_command(Command::RenameTracker {
            id: persistent_id.into_boxed_str(),
            name,
        })
    }

    /// Returns the host's primary non-loopback LAN IPv4 address when discoverable without sending traffic.
    pub fn get_local_ip(&self) -> Option<String> {
        self.overview
            .borrow()
            .bridge
            .engine()
            .and_then(|engine| engine.local_ip())
            .map(|ip| ip.to_string())
    }

    /// Reads decimated, source-timestamped IMU diagnostic samples for one tracker since `cursor`.
    pub fn read_tracker_imu(
        &self,
        slot: u32,
        generation: u64,
        cursor: f64,
        min_interval_ms: f64,
    ) -> JsonValue {
        let Some(generation) = NonZeroU64::new(generation) else {
            return json!({
                "cursor": cursor.max(0.0),
                "nowMs": 0.0,
                "dropped": 0,
                "samples": [],
            });
        };
        let overview = self.overview.borrow();
        let Some(engine) = overview.bridge.engine() else {
            return json!({
                "cursor": cursor.max(0.0),
                "nowMs": 0.0,
                "dropped": 0,
                "samples": [],
            });
        };
        let key = TrackerKey { slot, generation };
        let mut next_cursor = if cursor.is_finite() && cursor >= 0.0 {
            cursor as u64
        } else {
            0
        };
        let mut raw_batch = Vec::new();
        let dropped = engine.read_telemetry_ring(
            &TelemetryTopic::TrackerImu(key),
            &mut next_cursor,
            &mut raw_batch,
        );
        let samples = decimate_imu_samples(&raw_batch, min_interval_ms);
        json!({
            "cursor": next_cursor,
            "nowMs": engine.now_ms(),
            "dropped": dropped,
            "samples": samples,
        })
    }

    /// Returns persistent preferences and the latest hardware reports, including unsaved devices.
    pub fn get_device_metadata(&self) -> JsonValue {
        let snapshot = match self.config_snapshot() {
            Ok(snapshot) => snapshot,
            Err(error) => return json!({ "dongles": {}, "trackers": {}, "error": error }),
        };
        let devices = snapshot.devices();
        let mut dongles = Map::new();
        let mut trackers = Map::new();
        if let Some(engine) = self.overview.borrow().bridge.engine() {
            let overview = engine.overview_snapshot();
            let udp_peers = engine.udp_peer_addrs();
            for row in &overview.dongles {
                let id = row.id.0.as_ref();
                dongles.insert(
                    id.to_owned(),
                    dongle_metadata(devices.dongles.get(id), Some(&row.hardware)),
                );
            }
            for row in &overview.trackers {
                if let TrackerIdentity::Persistent(hardware_id) = &row.identity {
                    let id = hardware_id.to_string();
                    let (ip, mac) = tracker_network_addresses(Some(hardware_id), &udp_peers);
                    let metadata = tracker_metadata(
                        devices.trackers.get(&id),
                        row.hardware.as_deref(),
                        ip.as_deref(),
                        mac.as_deref(),
                    );
                    trackers.insert(id, metadata);
                }
            }
        }
        for (id, config) in &devices.dongles {
            if !dongles.contains_key(id) {
                dongles.insert(id.clone(), dongle_metadata(Some(config), None));
            }
        }
        for (id, config) in &devices.trackers {
            if !trackers.contains_key(id) {
                trackers.insert(id.clone(), tracker_metadata(Some(config), None, None, None));
            }
        }
        wire_object([
            ("dongles", JsonValue::Object(dongles)),
            ("trackers", JsonValue::Object(trackers)),
        ])
    }

    /// Sets a persistent tracker-specific magnetometer preference.
    pub fn set_tracker_magnetometer(
        &mut self,
        persistent_id: String,
        enabled: bool,
    ) -> Result<(), String> {
        if persistent_id.trim().is_empty() {
            return Err("missing tracker id".into());
        }
        self.run_command(Command::SetTrackerMagnetometer {
            id: persistent_id.into_boxed_str(),
            enabled,
        })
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
        let generation = NonZeroU64::new(u64::from(generation)).ok_or("invalid tracker key")?;
        let parsed_bone = serde_json::from_value::<WireBone>(JsonValue::String(bone))
            .map_err(|err| format!("invalid bone: {err}"))?
            .0;
        self.run_command(Command::SetTrackerBoneOffset {
            tracker: TrackerKey { slot, generation },
            epoch: ProfileEpoch(u64::from(epoch)),
            bone: parsed_bone,
            offset: [x as f32, y as f32, z as f32],
        })
    }

    /// Forgets a Wi-Fi tracker device, including all of its sensors and saved approval.
    pub fn forget_wifi_device(&mut self, mac_or_host: String) -> Result<(), String> {
        if mac_or_host.trim().is_empty() {
            return Err("missing Wi-Fi device id".into());
        }
        self.run_command(Command::ForgetWifiDevice {
            mac_or_host: mac_or_host.into_boxed_str(),
        })
    }

    /// Opens the configuration directory in the system file manager.
    ///
    /// # Errors
    /// Throws if the directory cannot be created or the file manager cannot be launched.
    pub fn open_config_directory(&self) -> Result<(), String> {
        open_directory_in_os(self.config.directory())
    }

    /// Reads the global, active profile, device, and UI configuration as text.
    ///
    /// # Errors
    /// Throws if a saved configuration document cannot be read.
    pub fn read_raw_config(&self) -> Result<String, String> {
        self.config.raw_config().map_err(|error| error.to_string())
    }

    /// Polls connected gamepads and returns discrete UI focus navigation actions.
    pub fn poll_gamepad_actions(&self) -> Vec<String> {
        let Ok(mut poller) = self.gamepad.lock() else {
            return Vec::new();
        };
        poller
            .poll()
            .into_iter()
            .map(|action| action.as_str().to_owned())
            .collect()
    }

    /// Returns `true` on non-Linux platforms, or on Linux when a SlimeVR udev rules file is installed.
    pub fn check_linux_udev_rules(&self) -> bool {
        #[cfg(target_os = "linux")]
        {
            has_slimevr_udev_rules_in(&[
                std::path::Path::new("/etc/udev/rules.d"),
                std::path::Path::new("/usr/lib/udev/rules.d"),
            ])
        }
        #[cfg(not(target_os = "linux"))]
        {
            true
        }
    }

    /// Whether the viewport presenter owns an active surface.
    #[getter]
    pub fn has_viewport_surface(&self) -> bool {
        self.presenter.is_attached()
    }

    /// Whether startup succeeded and this session can submit commands.
    #[getter]
    pub fn is_attached(&self) -> bool {
        self.startup_error.is_none()
    }
}

impl Default for SlimeEngineSession {
    fn default() -> Self {
        Self::new()
    }
}

impl SlimeEngineSession {
    fn with_bridge(
        mut bridge: EngineBridge,
        startup_error: Option<StartupFailure>,
        config: ConfigStore,
    ) -> Self {
        let preferences = load_preferences(&config);
        let vrm_library = load_vrm_library(&config);
        let ui = Rc::new(RefCell::new(UiState::from_preferences(&preferences)));
        let ui_listeners = Rc::default();
        bridge.set_rate(overview_rate(ui.borrow().fast_mode, true, true));
        let discord = DiscordPresenceClient::default();
        discord.set_log_buffer(bridge.engine().map(|e| e.log_buffer()));
        let overview = Rc::new(RefCell::new(OverviewListeners::new(
            bridge,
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
            serial: SerialConsoleManager::default(),
            discord,
            gamepad: Mutex::new(GamepadPoller::new()),
            cleared_external_logs: RefCell::default(),
            logs_clear_generation: Cell::new(0),
            preferences,
            vrm_library,
            ui_listeners,
            next_listener: 0,
            bvh_revision: None,
            window_visible: true,
            window_focused: true,
            presenter: ViewportPresenter::default(),
        }
    }

    fn config_snapshot(&self) -> Result<PersistentSnapshot, String> {
        if let Some(engine) = self.overview.borrow().bridge.engine() {
            Ok(engine.persistent_snapshot())
        } else {
            self.config.load().map_err(|err| err.to_string())
        }
    }

    fn run_command(&self, command: Command) -> Result<(), String> {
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

    fn run_command_checked(&self, command: Command) -> Result<CommandReceipt, String> {
        let ticket = self
            .overview
            .borrow()
            .bridge
            .dispatch_command(command)
            .map_err(|err| err.to_string())?;
        ticket.wait_blocking().map_err(|err| err.to_string())
    }

    fn check_current_epoch(&self, epoch: u64) -> Result<(), String> {
        if let Some(engine) = self.overview.borrow().bridge.engine()
            && engine.overview_snapshot().profile_epoch.0 != epoch
        {
            return Err("stale profile epoch".into());
        }
        Ok(())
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
        let prev_names = self
            .preferences
            .insert("vmcAvatarNames".into(), JsonValue::Object(names));
        let prev_ids = self
            .preferences
            .insert("vmcAvatarIds".into(), JsonValue::Object(ids));
        let json = serde_json::to_vec_pretty(&self.preferences)
            .expect("UI preferences contain only JSON values");
        if let Err(error) = self.config.save_ui_preferences(&json) {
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

    fn apply_preferences(&mut self) {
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

    fn listener_id(&mut self) -> u64 {
        let id = self.next_listener;
        self.next_listener += 1;
        id
    }

    fn post_ui_state(&self) {
        let ui = self.ui.borrow();
        broadcast_ui_state(&ui, &self.ui_listeners);
    }

    fn apply_ui_command(&mut self, update: UiCommand, revision: Revision) {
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
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine_bridge::OverviewRevisions;
    use slimevr_domain::{DongleId, JobId};

    #[test]
    fn device_metadata_distinguishes_unknown_codes_from_unreported_fields() {
        let hardware = TrackerHardwareMeta {
            board_type: 80,
            imu_type: 81,
            ..Default::default()
        };
        let metadata = tracker_metadata(None, Some(&hardware), None, None);
        assert_eq!(metadata["board"], "Board #80");
        assert_eq!(metadata["imu"], "IMU #81");
        assert_eq!(metadata["hasMag"], false);
        for missing in [
            "mcu",
            "firmwareVersion",
            "protocolVersion",
            "pairingId",
            "customName",
            "allowMag",
            "manufacturer",
            "model",
            "ipAddress",
            "macAddress",
        ] {
            assert!(metadata[missing].is_null(), "expected {missing} to be null");
        }
        assert!(
            tracker_metadata(None, Some(&TrackerHardwareMeta::default()), None, None)["board"]
                .is_null()
        );
    }

    #[test]
    fn overview_json_round_trip() {
        let row = TrackerSummary {
            key: TrackerKey {
                slot: 3,
                generation: NonZeroU64::MIN,
            },
            row_revision: Revision(6),
            identity: TrackerIdentity::Persistent(HardwareTrackerId::HidRadioV3 {
                hardware_id: [0, 1, 2, 3, 4, 5, 6, 255],
            }),
            dongle_id: Some(DongleId("rx-1".into())),
            hardware: None,
            assigned_bone: Some(Bone::LeftUpperLeg),
            status: TrackerStatus::Active(ActiveStatus::TimedOut),
            tps: 61,
            battery_pct: Some(0.75),
            battery_volts: Some(3.75),
            battery_runtime_us: Some(91_560_000_000),
            temp_c: None,
            rssi_dbm: Some(-44),
            ping_ms: Some(8),
            rotation_deg: Some([1.0, -2.5, 3.25]),
            raw_rotation_deg: Some([1.5, -2.0, 3.0]),
            rotation_xyzw: Some([0.0, 0.0, 0.0, 1.0]),
            accel_mps2: Some([0.25, 1.0, -4.0]),
            position_m: Some([0.5, 1.25, -0.75]),
            mag_ut: Some([12.0, -4.5, 30.0]),
            packet_loss_pct: Some(0.125),
            packets_received: Some(60),
            packets_lost: Some(1),
            total_packets_received: Some(600),
            total_packets_lost: Some(4),
            stay_aligned_yaw_deg: Some(6.25),
            stay_aligned_locked: true,
            warmup_state: slimevr_state::TrackerWarmupState::Unknown,
            drift_rate_deg_per_min: Some(-1.25),
            drift_stability_deg_per_min: Some(0.25),
            fallback_active: true,
        };
        let dongles = [DongleSummary {
            id: DongleId("rx-1".into()),
            hardware: Default::default(),
            connected: true,
            paired_count: 4,
        }];
        let delta = OverviewDelta {
            initial: false,
            revisions: Some(OverviewRevisions {
                accepted: Revision(6),
                applied: Revision(5),
                durable: Revision(4),
            }),
            profile_epoch: Some(ProfileEpoch(2)),
            active_settings_profile: Some("tracking"),
            active_user_profile: Some("sam"),
            tracking_paused: Some(true),
            updated_trackers: vec![&row],
            removed_trackers: vec![TrackerKey {
                slot: 8,
                generation: NonZeroU64::new(2).unwrap(),
            }],
            dongles: Some(&dongles),
            checklist_bits: Some(32),
            last_reset: Some(ResetFeedbackEvent {
                seq: 4,
                kind: ResetFeedbackKind::Yaw,
            }),
        };
        let json = overview_json(&delta);
        let round_trip: JsonValue = serde_json::from_str(&json.to_string()).unwrap();
        assert_eq!(
            round_trip,
            json!({
                "initial": false,
                "revisions": { "accepted": 6, "applied": 5, "durable": 4 },
                "profileEpoch": 2,
                "activeSettingsProfile": "tracking",
                "activeUserProfile": "sam",
                "trackingPaused": true,
                "updatedTrackers": [{
                    "key": { "slot": 3, "generation": 1 },
                    "rowRevision": 6,
                    "identity": { "kind": "Persistent", "hardwareId": {
                        "kind": "HidRadioV3", "hardwareId": [0, 1, 2, 3, 4, 5, 6, 255],
                    } },
                    "dongleId": "rx-1",
                    "assignedBone": "LeftUpperLeg",
                    "status": { "kind": "Active", "status": "TimedOut" },
                    "tps": 61, "batteryPct": 0.75, "batteryVolts": 3.75, "batteryRuntimeUs": 91_560_000_000_i64, "tempC": null,
                    "rssiDbm": -44, "pingMs": 8, "stayAlignedYawDeg": 6.25,
                    "rotationDeg": [1.0, -2.5, 3.25], "rawRotationDeg": [1.5, -2.0, 3.0],
                    "rotationXyzw": [0.0, 0.0, 0.0, 1.0],
                    "accelMps2": [0.25, 1.0, -4.0], "positionM": [0.5, 1.25, -0.75],
                    "magUt": [12.0, -4.5, 30.0],
                    "packetLossPct": 0.125, "packetsReceived": 60, "packetsLost": 1,
                    "totalPacketsReceived": 600, "totalPacketsLost": 4,
                    "stayAlignedLocked": true,
                    "warmupState": { "kind": "Unknown" },
                    "driftRateDegPerMin": -1.25,
                    "driftStabilityDegPerMin": 0.25,
                    "fallbackActive": true,
                }],
                "removedTrackers": [{ "slot": 8, "generation": 2 }],
                "dongles": [{ "id": "rx-1", "connected": true, "pairedCount": 4 }],
                "checklistBits": 32,
                "lastReset": { "seq": 4, "kind": "yaw" },
            })
        );
    }

    #[test]
    fn tracker_identity_json_round_trip() {
        for (id, expected) in [
            (
                HardwareTrackerId::Udp {
                    device_mac_or_host: "room.local".into(),
                    sensor_index: 9,
                },
                json!({ "kind": "Udp", "deviceMacOrHost": "room.local", "sensorIndex": 9 }),
            ),
            (
                HardwareTrackerId::HidRadio {
                    wireless_addr: [1, 2, 3, 4, 5, 6],
                },
                json!({ "kind": "HidRadio", "wirelessAddr": [1, 2, 3, 4, 5, 6] }),
            ),
            (
                HardwareTrackerId::HidRadioV3 {
                    hardware_id: [1, 2, 3, 4, 5, 6, 7, 8],
                },
                json!({ "kind": "HidRadioV3", "hardwareId": [1, 2, 3, 4, 5, 6, 7, 8] }),
            ),
            (
                HardwareTrackerId::Driver {
                    hardware_id: "driver/name".into(),
                },
                json!({ "kind": "Driver", "hardwareId": "driver/name" }),
            ),
        ] {
            let identity = TrackerIdentity::Persistent(id);
            let encoded = serde_json::to_string(&WireIdentity::from(&identity)).unwrap();
            assert_eq!(
                serde_json::from_str::<JsonValue>(&encoded).unwrap(),
                json!({ "kind": "Persistent", "hardwareId": expected }),
            );
        }
        for (origin, expected) in [
            (EphemeralOrigin::VrChatOsc, "VrChatOsc"),
            (EphemeralOrigin::Vmc, "Vmc"),
            (EphemeralOrigin::SessionOnlyHardware, "SessionOnlyHardware"),
        ] {
            let identity = TrackerIdentity::Ephemeral {
                origin,
                name: "head".into(),
            };
            let encoded = serde_json::to_string(&WireIdentity::from(&identity)).unwrap();
            assert_eq!(
                serde_json::from_str::<JsonValue>(&encoded).unwrap(),
                json!({ "kind": "Ephemeral", "origin": expected, "name": "head" }),
            );
        }
    }

    #[test]
    fn parses_all_engine_commands() {
        let parse = |command| parse_command(command).unwrap();
        for (wire, expected) in [
            (json!({ "kind": "Full" }), ResetKind::Full),
            (json!({ "kind": "Yaw" }), ResetKind::Yaw),
            (json!({ "kind": "MountingStep" }), ResetKind::MountingStep),
            (json!({ "kind": "ClearMounting" }), ResetKind::ClearMounting),
            (
                json!({ "kind": "MountingPose" }),
                ResetKind::MountingPose { parts: None },
            ),
            (
                json!({ "kind": "MountingPose", "parts": null }),
                ResetKind::MountingPose { parts: None },
            ),
            (
                json!({ "kind": "MountingPose", "parts": ["LeftFoot", "RightThumbDistal"] }),
                ResetKind::MountingPose {
                    parts: Some(Box::new([Bone::LeftFoot, Bone::RightThumbDistal])),
                },
            ),
        ] {
            assert!(
                matches!(parse(json!({ "kind": "Reset", "reset": wire })), Command::Reset(reset) if reset == expected)
            );
        }
        for (wire, expected) in [
            (json!("LeftHand"), Some(Bone::LeftHand)),
            (JsonValue::Null, None),
        ] {
            let assign = parse(json!({
                "kind": "AssignTracker", "tracker": { "slot": 3, "generation": 8 }, "epoch": 10, "bone": wire,
            }));
            assert!(
                matches!(assign, Command::AssignTracker { tracker, epoch: ProfileEpoch(10), bone }
                if tracker.slot == 3 && tracker.generation.get() == 8 && bone == expected)
            );
        }
        let mounting = parse(json!({
            "kind":"SetManualMounting", "tracker":{"slot":4,"generation":2},
            "epoch":9, "rotationXyzw":[0.0,1.0,0.0,0.0],
        }));
        assert!(
            matches!(mounting, Command::ManualMountingAtEpoch { tracker, epoch: ProfileEpoch(9), mounting }
            if tracker.slot == 4 && tracker.generation.get() == 2 && mounting.xyzw() == [0.0, 1.0, 0.0, 0.0])
        );
        assert!(matches!(
            parse(json!({ "kind": "SetPauseTracking", "paused": true })),
            Command::SetPauseTracking(true)
        ));
        assert!(
            matches!(parse(json!({ "kind": "SwitchSettingsProfile", "profile": "tracking" })), Command::SwitchSettingsProfile(profile) if &*profile == "tracking")
        );
        assert!(
            matches!(parse(json!({ "kind": "SwitchUserProfile", "profile": "sam" })), Command::SwitchUserProfile(profile) if &*profile == "sam")
        );
        assert!(
            matches!(parse(json!({ "kind": "StartBvhRecording", "path": "capture.bvh" })), Command::StartBvhRecording { path } if path == std::path::Path::new("capture.bvh"))
        );
        assert!(matches!(
            parse(json!({ "kind": "StopBvhRecording" })),
            Command::StopBvhRecording
        ));
        assert!(matches!(
            parse(json!({ "kind": "StartHeightCalibration" })),
            Command::StartHeightCalibration
        ));
        assert!(matches!(
            parse(json!({ "kind": "RecenterMocap" })),
            Command::RecenterMocap
        ));
        for (wire, expected) in [
            ("Standing", StayAlignedPreset::Standing),
            ("SittingChair", StayAlignedPreset::SittingChair),
            ("FlatGround", StayAlignedPreset::FlatGround),
        ] {
            assert!(
                matches!(parse(json!({ "kind": "StayAlignedRecordPose", "pose": wire })), Command::StayAlignedRecordPose { pose } if pose == expected)
            );
        }
    }

    #[test]
    fn serializes_tracker_statuses_and_initial_ui_state() {
        for (status, expected) in [
            (
                TrackerStatus::Active(ActiveStatus::Ok),
                json!({ "kind": "Active", "status": "Ok" }),
            ),
            (
                TrackerStatus::Active(ActiveStatus::Sleeping),
                json!({ "kind": "Active", "status": "Sleeping" }),
            ),
            (
                TrackerStatus::Active(ActiveStatus::TimedOut),
                json!({ "kind": "Active", "status": "TimedOut" }),
            ),
            (TrackerStatus::Occluded, json!({ "kind": "Occluded" })),
            (
                TrackerStatus::Disconnected,
                json!({ "kind": "Disconnected" }),
            ),
            (TrackerStatus::Busy, json!({ "kind": "Busy" })),
            (TrackerStatus::Error, json!({ "kind": "Error" })),
        ] {
            assert_eq!(
                serde_json::to_value(WireStatus::from(status)).unwrap(),
                expected
            );
        }
        let state = UiState::from_preferences(&load_preferences(&ConfigStore::new(
            TestConfigDir::new().0.as_path(),
        )));
        assert!(I18N_STORE.0.contains(&state.locale));
        assert_eq!(
            state.json(),
            json!({
                "bvhRecording": false,
                "steamvrRunning": false,
                "steamvrExitSeq": 0,
                "themeId": "slime",
                "locale": state.locale,
                "fastMode": false,
            })
        );
    }

    struct TestConfigDir(PathBuf);

    impl TestConfigDir {
        fn new() -> Self {
            use std::sync::atomic::{AtomicU64, Ordering};
            static NEXT: AtomicU64 = AtomicU64::new(0);
            let unique = NEXT.fetch_add(1, Ordering::Relaxed);
            let path = std::env::temp_dir()
                .join(format!("slimevr-native-{}-{unique}", std::process::id()));
            fs::create_dir(&path).unwrap();
            Self(path)
        }

        fn session(&self) -> SlimeEngineSession {
            SlimeEngineSession::with_bridge(
                EngineBridge::detached(),
                Some(StartupFailure {
                    stage: "test".to_owned(),
                    endpoint: String::new(),
                    addr_in_use: false,
                    message: "no host".to_owned(),
                }),
                ConfigStore::new(self.0.as_path()),
            )
        }
    }

    impl Drop for TestConfigDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn active_engine_settings_profiles_and_devices_round_trip() {
        use slimevr_host::{HostOptions, RunningServer};
        let directory = TestConfigDir::new();
        let server = RunningServer::start(HostOptions {
            config_dir: directory.0.clone(),
            udp_tracker_port: 0,
            solarxr_ws_port: None,
            enable_desktop_ipc: false,
            enable_hid: false,
            auto_allow_unknown_udp: false,
            enable_oscquery: false,
            bindings_provider_auto_start: true,
            bind_loopback_only: true,
        })
        .unwrap();
        let ingress = server.mint_ingress(slimevr_domain::TransportOrigin::HidV3);
        let session_id = ingress.open_session().unwrap();
        ingress
            .push_lifecycle(slimevr_domain::IngressEvent::DongleAttached {
                session: session_id,
                dongle: slimevr_domain::DongleId("rx1".into()),
                meta: DongleHardwareMeta {
                    firmware: "1.0.0".into(),
                    firmware_date_unix: Some(951_782_400),
                    protocol_version: Some(3),
                    board_type: Some(24),
                    hardware_revision: Some("rev-b".into()),
                    model: Some("Fox".into()),
                    manufacturer: Some("SlimeVR".into()),
                },
            })
            .unwrap();
        ingress
            .push_lifecycle(slimevr_domain::IngressEvent::TrackerRegistered {
                channel: slimevr_domain::LiveChannel {
                    session: session_id,
                    channel: slimevr_domain::ChannelIndex(0),
                },
                identity: slimevr_domain::TrackerIdentity::Persistent(
                    slimevr_domain::HardwareTrackerId::HidRadioV3 {
                        hardware_id: [0, 1, 2, 3, 4, 5, 6, 7],
                    },
                ),
                meta: slimevr_domain::TrackerHardwareMeta {
                    imu_type: 16,
                    board_type: 24,
                    mcu_type: 9,
                    firmware: "1.0.0".into(),
                    firmware_date: Some("2026-11-27".into()),
                    protocol_version: Some(3),
                    pairing_id: Some(0),
                    custom_board: None,
                    manufacturer: Some("SlimeNRF".into()),
                    model: Some("SlimeNRF Tracker".into()),
                    intended_role: None,
                    intended_bone_offset: None,
                    reliable_reference: false,
                    has_mag: true,
                    mag_enabled: false,
                },
            })
            .unwrap();
        let mut session = SlimeEngineSession::with_bridge(
            EngineBridge::new(server.handle()),
            None,
            ConfigStore::new(&directory.0),
        );
        let deadline = Instant::now() + Duration::from_secs(1);
        loop {
            let metadata = session.get_device_metadata();
            if metadata["trackers"]["hid:0001020304050607"]["imu"] == "ICM45686" {
                assert_eq!(
                    metadata["trackers"]["hid:0001020304050607"]["pairingId"],
                    json!(0)
                );
                assert_eq!(metadata["dongles"]["rx1"]["firmwareVersion"], "1.0.0");
                break;
            }
            assert!(
                Instant::now() < deadline,
                "unsaved hardware not published: {metadata}"
            );
            std::thread::sleep(Duration::from_millis(2));
        }
        assert_eq!(
            session.get_engine_settings()["profiles"],
            json!({ "user":["default"], "settings":["default"] })
        );
        let update = session
            .set_engine_setting("smoothingStrength".into(), json!(0.75))
            .unwrap();
        assert_eq!(update["values"]["smoothingStrength"], json!(0.75));
        assert!(
            session
                .set_engine_setting("floorClip".into(), json!("yes"))
                .is_err()
        );
        for kind in ["settings", "user"] {
            let created = session
                .create_profile(kind.into(), "studio".into())
                .unwrap();
            assert_eq!(created["profiles"][kind], json!(["default", "studio"]));
            assert!(
                session
                    .create_profile(kind.into(), "studio".into())
                    .is_err()
            );
            assert!(
                session
                    .delete_profile(kind.into(), "default".into())
                    .is_err()
            );
            let deleted = session
                .delete_profile(kind.into(), "studio".into())
                .unwrap();
            assert_eq!(deleted["profiles"][kind], json!(["default"]));
        }
        assert_eq!(
            session.set_checklist_muted(7, true).unwrap()["mutedChecklist"],
            json!([7])
        );
        assert_eq!(
            session.set_checklist_muted(7, false).unwrap()["mutedChecklist"],
            json!([])
        );
        session.set_checklist_muted(15, true).unwrap();
        assert!(session.set_checklist_muted(0, true).is_err());
        session.allow_wifi_discovery(None, 5).unwrap();
        assert!(
            session
                .rename_tracker("missing".into(), Some("Bad".into()))
                .is_err()
        );
        session
            .rename_tracker("hid:0001020304050607".into(), Some("Foot".into()))
            .unwrap();
        session
            .rename_tracker("hid:0001020304050607".into(), None)
            .unwrap();
        assert_eq!(
            session.get_device_metadata()["trackers"]["hid:0001020304050607"]["customName"],
            JsonValue::Null
        );
        session
            .rename_tracker("hid:0001020304050607".into(), Some(" Foot ".into()))
            .unwrap();
        session
            .rename_dongle("rx1".into(), Some("Desk".into()))
            .unwrap();
        session
            .set_tracker_magnetometer("hid:0001020304050607".into(), false)
            .unwrap();

        let drv_ingress = server.mint_ingress(slimevr_domain::TransportOrigin::Driver);
        let drv_session = drv_ingress.open_session().unwrap();
        drv_ingress
            .push_lifecycle(slimevr_domain::IngressEvent::TrackerRegistered {
                channel: slimevr_domain::LiveChannel {
                    session: drv_session,
                    channel: slimevr_domain::ChannelIndex(0),
                },
                identity: slimevr_domain::TrackerIdentity::Persistent(
                    slimevr_domain::HardwareTrackerId::Driver {
                        hardware_id: "hmd-1".into(),
                    },
                ),
                meta: slimevr_domain::TrackerHardwareMeta {
                    intended_role: Some(slimevr_domain::Bone::Head),
                    intended_bone_offset: Some([0.0, 0.0, 0.1]),
                    reliable_reference: true,
                    ..Default::default()
                },
            })
            .unwrap();
        let hmd_row = loop {
            if let Some(row) = server
                .handle()
                .overview_snapshot()
                .trackers
                .iter()
                .find(|r| r.assigned_bone == Some(slimevr_domain::Bone::Head))
                .cloned()
            {
                break row;
            }
            std::thread::sleep(Duration::from_millis(5));
        };
        let epoch = server.handle().overview_snapshot().profile_epoch.0 as u32;
        assert_eq!(
            session.get_device_metadata()["trackers"]["driver:hmd-1"]["boneOffsets"]["Head"],
            json!({ "x": 0.0_f32, "y": 0.0_f32, "z": 0.1_f32 })
        );
        session
            .set_tracker_bone_offset(
                hmd_row.key.slot,
                hmd_row.key.generation.get() as u32,
                epoch,
                "Head".into(),
                0.01,
                -0.02,
                0.12,
            )
            .unwrap();

        let metadata = session.get_device_metadata();
        assert_eq!(metadata["dongles"]["rx1"]["customName"], "Desk");
        assert_eq!(metadata["dongles"]["rx1"]["firmwareVersion"], "1.0.0");
        assert_eq!(metadata["dongles"]["rx1"]["firmwareDate"], "2000-02-29");
        assert_eq!(metadata["dongles"]["rx1"]["model"], "Fox");
        assert_eq!(metadata["dongles"]["rx1"]["manufacturer"], "SlimeVR");
        let tracker = &metadata["trackers"]["hid:0001020304050607"];
        assert_eq!(tracker["customName"], "Foot");
        assert_eq!(tracker["board"], "GENERIC_NRF");
        assert_eq!(tracker["imu"], "ICM45686");
        assert_eq!(tracker["mcu"], "NRF52");
        assert!(tracker["ipAddress"].is_null());
        assert!(tracker["macAddress"].is_null());
        assert_eq!(tracker["firmwareVersion"], "1.0.0");
        assert_eq!(tracker["firmwareDate"], "2026-11-27");
        assert_eq!(tracker["protocolVersion"], 3);
        assert_eq!(
            metadata["trackers"]["hid:0001020304050607"]["allowMag"],
            false
        );
        assert!(
            (metadata["trackers"]["driver:hmd-1"]["boneOffsets"]["Head"]["z"]
                .as_f64()
                .unwrap()
                - 0.12)
                .abs()
                < 1e-6
        );
        server.shutdown().unwrap();
        let restored = directory.session();
        let saved = restored.get_device_metadata();
        assert_eq!(saved["dongles"]["rx1"]["customName"], "Desk");
        assert_eq!(
            saved["trackers"]["hid:0001020304050607"]["customName"],
            "Foot"
        );
        assert_eq!(saved["trackers"]["hid:0001020304050607"]["allowMag"], false);
        assert!(
            (saved["trackers"]["driver:hmd-1"]["boneOffsets"]["Head"]["z"]
                .as_f64()
                .unwrap()
                - 0.12)
                .abs()
                < 1e-6
        );
        assert!(saved["trackers"]["hid:0001020304050607"]["board"].is_null());
        assert!(restored.allow_wifi_discovery(None, 5).is_err());
        assert_eq!(
            restored.get_engine_settings()["mutedChecklist"],
            json!([15])
        );
        assert_eq!(
            restored.get_engine_settings()["values"]["smoothingStrength"],
            json!(0.75)
        );
    }

    #[test]
    fn wave8_exports_round_trip_routing_keybinds_vrm_proportions_logs_and_ota() {
        use slimevr_host::{HostOptions, RunningServer};
        let directory = TestConfigDir::new();
        let server = RunningServer::start(HostOptions {
            config_dir: directory.0.clone(),
            udp_tracker_port: 0,
            solarxr_ws_port: None,
            enable_desktop_ipc: false,
            enable_hid: false,
            auto_allow_unknown_udp: false,
            enable_oscquery: false,
            bindings_provider_auto_start: true,
            bind_loopback_only: true,
        })
        .unwrap();
        let mut session = SlimeEngineSession::with_bridge(
            EngineBridge::new(server.handle()),
            None,
            ConfigStore::new(&directory.0),
        );

        let initial = session.get_engine_settings();
        assert!(initial["shortcuts"].is_array());
        assert!(initial["routing"]["Hip"]["vmc"] == "required");
        assert_eq!(initial["vmcAvatar"], JsonValue::Null);

        // Keybind update
        let updated = session
            .set_keybind(
                "YAW_RESET".into(),
                vec!["CTRL".into(), "SHIFT".into(), "Y".into()],
                250,
            )
            .unwrap();
        let yaw = updated["shortcuts"]
            .as_array()
            .unwrap()
            .iter()
            .find(|kb| kb["id"] == "YAW_RESET")
            .unwrap();
        assert_eq!(yaw["keys"], json!(["CTRL", "SHIFT", "Y"]));
        assert_eq!(yaw["delayMs"], json!(250));

        // Manual routing update
        session
            .set_engine_setting("automaticRouting".into(), json!(false))
            .unwrap();
        let routed = session
            .set_bone_routing(vec!["Hip".into()], "vrchat".into(), true, 0)
            .unwrap();
        assert_eq!(routed["routing"]["Hip"]["vrchat"], json!("on"));

        // Invalid non-VRM GLB must fail and append a warning entry under the `vmc` log source.
        assert!(
            session
                .add_vmc_avatar_glb("not_vrm.glb".into(), br#"{"nodes":[]}"#.to_vec(), 0)
                .is_err()
        );
        // VMC VRM multi-model library: add, select, stale-epoch rejection, remove
        let vrm1 = br#"{"nodes":[{"translation":[0,0.9,0]}],"extensions":{"VRM":{"meta":{"title":"TestAvatar"},"humanoid":{"humanBones":[{"bone":"hips","node":0}]}}}}"#;
        let vrm2 = br#"{"nodes":[{"translation":[0,1.0,0]}],"extensions":{"VRM":{"meta":{"title":"SecondAvatar"},"humanoid":{"humanBones":[{"bone":"hips","node":0}]}}}}"#;
        let with_vrm = session
            .set_vmc_avatar_glb("test.vrm".into(), vrm1.to_vec(), 0)
            .unwrap();
        let logs = server.handle().log_buffer().snapshot();
        assert!(logs.iter().any(|entry| {
            entry.source.as_ref() == "vmc"
                && entry.level == LogLevel::Warn
                && entry.message.contains("not_vrm.glb")
        }));
        assert!(logs.iter().any(|entry| {
            entry.source.as_ref() == "vmc"
                && entry.level == LogLevel::Info
                && entry.message.contains("test.vrm")
        }));
        assert_eq!(with_vrm["vmcAvatar"], json!("test.vrm"));
        assert_eq!(with_vrm["vmcAvatars"].as_array().unwrap().len(), 1);
        assert_eq!(with_vrm["vmcAvatars"][0]["active"], json!(true));
        let first_id = with_vrm["vmcAvatars"][0]["id"].as_str().unwrap().to_owned();

        let with_two = session
            .add_vmc_avatar_glb("second.vrm".into(), vrm2.to_vec(), 0)
            .unwrap();
        assert_eq!(with_two["vmcAvatar"], json!("second.vrm"));
        assert_eq!(with_two["vmcAvatars"].as_array().unwrap().len(), 2);
        let second_id = with_two["vmcAvatars"][1]["id"].as_str().unwrap().to_owned();

        let switched = session.select_vmc_avatar(first_id.clone(), 0).unwrap();
        assert_eq!(switched["vmcAvatar"], json!("test.vrm"));
        assert_eq!(switched["vmcAvatars"][0]["active"], json!(true));
        assert_eq!(switched["vmcAvatars"][1]["active"], json!(false));

        assert!(session.remove_vmc_avatar(second_id.clone(), 999).is_err());
        let after_rm_inactive = session.remove_vmc_avatar(second_id, 0).unwrap();
        assert_eq!(after_rm_inactive["vmcAvatars"].as_array().unwrap().len(), 1);
        assert_eq!(after_rm_inactive["vmcAvatar"], json!("test.vrm"));

        // Duplicating/renaming a settings profile carries the active library ID along with vrmJson.
        let duped = session
            .duplicate_profile("settings".into(), "default".into(), "copy".into())
            .unwrap();
        assert_eq!(duped["vmcAvatars"][0]["id"], json!(first_id));
        let renamed = session
            .rename_profile("settings".into(), "copy".into(), "renamed".into())
            .unwrap();
        assert_eq!(renamed["vmcAvatars"][0]["id"], json!(first_id));
        session
            .run_command(Command::SwitchSettingsProfile("renamed".into()))
            .unwrap();
        let switched_prof = session.get_engine_settings();
        assert_eq!(switched_prof["vmcAvatars"][0]["active"], json!(true));
        session
            .run_command(Command::SwitchSettingsProfile("default".into()))
            .unwrap();
        let cur_epoch = server.handle().overview_snapshot().profile_epoch.0;
        let _ = session
            .delete_profile("settings".into(), "renamed".into())
            .unwrap();

        // Rejecting an over-capacity VRM add must leave active vmcAvatar & library untouched.
        for idx in 2..=MAX_VRM_LIBRARY_ENTRIES {
            let vrm_n = format!(
                r#"{{"nodes":[{{"translation":[0,{:.2},0]}}],"extensions":{{"VRM":{{"meta":{{"title":"Av{idx}"}},"humanoid":{{"humanBones":[{{"bone":"hips","node":0}}]}}}}}}}}"#,
                1.0 + idx as f32 * 0.01
            );
            session
                .add_vmc_avatar_glb(format!("av{idx}.vrm"), vrm_n.into_bytes(), cur_epoch)
                .unwrap();
        }
        session
            .select_vmc_avatar(first_id.clone(), cur_epoch)
            .unwrap();
        let vrm_overflow = br#"{"nodes":[{"translation":[0,2.5,0]}],"extensions":{"VRM":{"meta":{"title":"Overflow"},"humanoid":{"humanBones":[{"bone":"hips","node":0}]}}}}"#;
        assert!(
            session
                .add_vmc_avatar_glb("overflow.vrm".into(), vrm_overflow.to_vec(), cur_epoch)
                .is_err()
        );
        let after_overflow = session.get_engine_settings();
        assert_eq!(after_overflow["vmcAvatar"], json!("test.vrm"));
        assert_eq!(
            after_overflow["vmcAvatars"].as_array().unwrap().len(),
            MAX_VRM_LIBRARY_ENTRIES
        );
        assert!(
            after_overflow["vmcAvatars"]
                .as_array()
                .unwrap()
                .iter()
                .any(|e| e["id"] == json!(first_id) && e["active"] == json!(true))
        );
        for extra in after_overflow["vmcAvatars"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|e| e["id"].as_str().map(str::to_owned))
            .filter(|id| id != &first_id)
            .collect::<Vec<_>>()
        {
            session.remove_vmc_avatar(extra, cur_epoch).unwrap();
        }

        let after_rm_active = session.remove_vmc_avatar(first_id, cur_epoch).unwrap();
        assert_eq!(after_rm_active["vmcAvatars"].as_array().unwrap().len(), 0);
        assert_eq!(after_rm_active["vmcAvatar"], JsonValue::Null);

        // Custom feedback sound save / read / clear + ADTS AAC & cross-slot filename guard
        let fake_wav = b"RIFF\x24\x00\x00\x00WAVEfmt \x10\x00\x00\x00\x01\x00\x01\x00\x44\xAC\x00\x00\x88\x58\x01\x00\x02\x00\x10\x00data\x00\x00\x00\x00";
        let prefs_with_sound = session
            .set_custom_sound("full-reset".into(), "chime.wav".into(), fake_wav.to_vec())
            .unwrap();
        assert_eq!(
            prefs_with_sound["customSounds"]["full-reset"]["fileName"],
            json!("chime.wav")
        );
        assert_eq!(
            session.read_custom_sound("full-reset".into()).unwrap(),
            Some(fake_wav.to_vec())
        );
        let prefs_cleared = session.clear_custom_sound("full-reset".into()).unwrap();
        assert!(prefs_cleared["customSounds"].get("full-reset").is_none());
        assert_eq!(
            session.read_custom_sound("full-reset".into()).unwrap(),
            None
        );
        assert!(
            session
                .set_custom_sound("../evil".into(), "x.wav".into(), fake_wav.to_vec())
                .is_err()
        );
        assert!(
            session
                .set_custom_sound("full-reset".into(), "bad.txt".into(), b"not-audio".to_vec())
                .is_err()
        );
        // ADTS AAC sync header has layer=0b00 and must be rejected as non-MP3.
        assert!(
            session
                .set_custom_sound(
                    "full-reset".into(),
                    "fake.mp3".into(),
                    vec![0xFF, 0xF1, 0x50, 0x80]
                )
                .is_err()
        );
        // Strict slot filename helper rejects Windows drive-relative / cross-slot paths.
        assert!(!is_valid_slot_sound_filename(
            "full-reset",
            "C:full-reset.wav"
        ));
        assert!(!is_valid_slot_sound_filename("full-reset", "yaw-reset.wav"));
        assert!(is_valid_slot_sound_filename(
            "full-reset",
            "full-reset-12345.wav"
        ));

        // User height & bone proportions
        let props = session.set_user_height(1.80, cur_epoch).unwrap();
        assert!((props["standingHeightMetres"].as_f64().unwrap() - 1.80).abs() < 1e-3);
        let edited = session
            .set_bone_proportions(json!({ "NECK": 0.12 }), false, cur_epoch)
            .unwrap();
        assert_eq!(edited["customProportions"], json!(true));
        let export_path = session
            .export_proportions(r#"{"version":1}"#.into())
            .unwrap();
        assert!(std::path::Path::new(&export_path).is_file());

        // Stay Aligned toggle + pause-not-upright + connection health smoke check
        let sa = session.set_stay_aligned_enabled(true).unwrap();
        assert_eq!(sa["enabled"], json!(true));
        assert_eq!(sa["pauseCenteringWhenNotUpright"], json!(false));
        let sa_paused = session.set_stay_aligned_pause_not_upright(true).unwrap();
        assert_eq!(sa_paused["pauseCenteringWhenNotUpright"], json!(true));
        let health = session.get_connection_health();
        assert!(health["trackerHealth"].is_array());
        assert!(health["events"].is_array());
        session.clear_connection_events().unwrap();

        // Server + external OpenVR driver logs & clear_logs() watermark
        let ext_logs_dir = directory.0.join("logs");
        fs::create_dir_all(&ext_logs_dir).unwrap();
        let ext_rust_driver = ext_logs_dir.join("slimevr-rust-openvr-driver.log");
        fs::write(
            &ext_rust_driver,
            b"[2026-11-28 11:59:59.000Z] [INFO] rust driver early\n\
              [2099-01-01 00:00:01.000Z] [INFO] rust driver future\n",
        )
        .unwrap();
        let ext_driver = ext_logs_dir.join("slimevr-openvr-driver.log");
        fs::write(
            &ext_driver,
            b"[2026-11-28 12:00:00.123456+0000] [WARN] driver initial line\n",
        )
        .unwrap();
        let rev_before = session.get_logs_revision();
        assert_eq!(rev_before, session.get_logs_revision());
        let logs = session.get_logs();
        let arr = logs.as_array().unwrap();
        let ext_entry = arr
            .iter()
            .find(|e| e["message"] == "driver initial line")
            .expect("external OpenVR driver log line included");
        assert_eq!(ext_entry["origin"], "openvr_driver");
        assert_eq!(ext_entry["timestamp"], "2026-11-28 12:00:00.123456+0000");
        assert_eq!(ext_entry["level"], "warn");
        let early_idx = arr
            .iter()
            .position(|e| e["message"] == "rust driver early")
            .unwrap();
        let initial_idx = arr
            .iter()
            .position(|e| e["message"] == "driver initial line")
            .unwrap();
        let future_idx = arr
            .iter()
            .position(|e| e["message"] == "rust driver future")
            .unwrap();
        assert!(early_idx < initial_idx && initial_idx < future_idx);
        let mut seen_ids = std::collections::HashSet::new();
        for item in arr {
            assert!(seen_ids.insert(item["id"].as_str().unwrap().to_owned()));
        }

        session.clear_logs();
        let rev_after_clear = session.get_logs_revision();
        assert_ne!(rev_before, rev_after_clear);
        assert!(session.get_logs().as_array().unwrap().is_empty());

        // Appending a new line after clear_logs() surfaces only the newly appended line.
        {
            use std::io::Write;
            let mut f = fs::OpenOptions::new()
                .append(true)
                .open(&ext_driver)
                .unwrap();
            f.write_all(b"[2026-11-28 12:00:05] [INFO] driver post-clear line\n")
                .unwrap();
        }
        let rev_after_append = session.get_logs_revision();
        assert_ne!(rev_after_clear, rev_after_append);
        let after_append = session.get_logs();
        let after_arr = after_append.as_array().unwrap();
        assert_eq!(after_arr.len(), 1);
        assert_eq!(after_arr[0]["message"], "driver post-clear line");

        let log_file = session.export_logs(Some("info".into())).unwrap();
        assert!(std::path::Path::new(&log_file).is_file());

        // Error reporting consent + VMC / OSCQuery status exposure
        let initial_settings = session.get_engine_settings();
        assert_eq!(initial_settings["errorReportingConfigured"], json!(false));
        assert_eq!(
            initial_settings["values"]["errorReportingConsent"],
            json!(false)
        );
        assert!(initial_settings["vmcStatus"].is_object());
        assert!(initial_settings["vrcOscStatus"]["discoveredTargets"].is_array());
        let consented = session
            .set_engine_setting("errorReportingConsent".into(), json!(true))
            .unwrap();
        assert_eq!(consented["values"]["errorReportingConsent"], json!(true));
        let denied = session
            .set_engine_setting("errorReportingConsent".into(), json!(false))
            .unwrap();
        assert_eq!(denied["values"]["errorReportingConsent"], json!(false));

        // Firmware local image staging
        let staged = session
            .firmware_stage_local_image("tracker.bin".into(), vec![0xE9, 1, 2, 3])
            .unwrap();
        assert_eq!(staged["label"], json!("tracker.bin"));

        server.shutdown().unwrap();
    }

    #[test]
    fn preferences_round_trip_and_restore_ui_and_rate() {
        let directory = TestConfigDir::new();
        let mut session = directory.session();
        session.config.load().unwrap();
        assert!(session.config.load_ui_preferences().unwrap().is_none());
        assert_eq!(
            session.get_preferences()["setupWizardHandled"],
            json!(false)
        );
        session.set_theme_id("fox".into());
        session
            .set_preference("themeId".into(), json!("fox"))
            .unwrap();
        session.set_locale("zh-Hans".into());
        session
            .set_preference("locale".into(), json!("zh_CN.UTF-8"))
            .unwrap();
        session.set_fast_mode(true);
        session
            .set_preference("fastMode".into(), json!(true))
            .unwrap();
        for (key, value) in [
            ("font", json!("system")),
            ("uiScalePercent", json!(115)),
            ("setupWizardHandled", json!(true)),
        ] {
            session.set_preference(key.to_owned(), value).unwrap();
        }
        let expected = json!({
            "themeId": "fox", "locale": "zh-Hans", "fastMode": true,
            "font": "system", "uiScalePercent": 115, "setupWizardHandled": true,
        });
        assert_eq!(session.get_preferences(), expected);
        let saved: JsonValue = serde_json::from_str(
            &fs::read_to_string(directory.0.join("ui_preferences.json")).unwrap(),
        )
        .unwrap();
        assert_eq!(saved, expected);

        let restored = directory.session();
        assert_eq!(restored.get_preferences(), expected);
        assert_eq!(restored.ui.borrow().locale, "zh-Hans");
        assert_eq!(restored.ui.borrow().theme_id, "fox");
        assert!(restored.ui.borrow().fast_mode);
        assert_eq!(restored.overview.borrow().bridge.rate(), OverviewRate::Fast);
        let raw = restored.read_raw_config().unwrap();
        for file in [
            PathBuf::from("global.json"),
            PathBuf::from("settings").join("default.json"),
            PathBuf::from("user").join("default.json"),
            PathBuf::from("devices.json"),
            PathBuf::from("ui_preferences.json"),
        ] {
            assert!(raw.contains(&format!("[{}]", file.display())));
        }
        assert!(raw.contains("\"uiScalePercent\": 115"));
    }

    #[test]
    fn preferences_normalize_invalid_values_and_leave_ui_unchanged_on_write_failure() {
        let directory = TestConfigDir::new();
        fs::write(
            directory.0.join("ui_preferences.json"),
            r#"{"themeId":null,"locale":"unknown","fastMode":1,"setupWizardHandled":"true","homeLayout":"table"}"#,
        )
        .unwrap();
        let mut session = directory.session();
        let previous = session.get_preferences();
        assert_eq!(
            previous,
            json!({
                "themeId": "slime", "locale": default_locale(), "fastMode": false,
                "homeLayout": "table", "setupWizardHandled": false,
            })
        );

        session.config = ConfigStore::new(directory.0.join("ui_preferences.json"));
        assert!(
            session
                .set_preference("fastMode".into(), json!(true))
                .is_err()
        );
        assert_eq!(session.get_preferences(), previous);
        assert!(!session.ui.borrow().fast_mode);
        assert_eq!(
            session.overview.borrow().bridge.rate(),
            OverviewRate::Normal
        );

        // Failed GUI reset must not clear in-memory preferences before disk write succeeds,
        // so a subsequent unrelated preference save preserves other keys.
        session
            .set_preference("themeId".into(), json!("fox"))
            .unwrap_err();
        session.config = ConfigStore::new(&directory.0);
        session
            .set_preference("themeId".into(), json!("fox"))
            .unwrap();
        assert!(session.get_preferences()["homeLayout"] == json!("table"));

        session.config = ConfigStore::new(directory.0.join("ui_preferences.json"));
        assert!(session.reset_settings("gui".into()).is_err());
        assert_eq!(session.get_preferences()["themeId"], json!("fox"));
        assert_eq!(session.get_preferences()["homeLayout"], json!("table"));

        session.config = ConfigStore::new(&directory.0);
        session
            .set_preference("fastMode".into(), json!(true))
            .unwrap();
        let persisted: JsonValue = serde_json::from_str(
            &fs::read_to_string(directory.0.join("ui_preferences.json")).unwrap(),
        )
        .unwrap();
        assert_eq!(persisted["themeId"], json!("fox"));
        assert_eq!(persisted["homeLayout"], json!("table"));
        assert_eq!(persisted["fastMode"], json!(true));
    }

    #[test]
    fn maps_platform_locale_names_to_bundled_catalogues() {
        let available = &I18N_STORE.0;
        for (requested, expected) in [
            ("zh-CN", Some("zh-Hans")),
            ("zh_CN.UTF-8", Some("zh-Hans")),
            ("zh-SG", Some("zh-Hans")),
            ("zh-TW", Some("zh-Hant")),
            ("zh_HK", Some("zh-Hant")),
            ("zh-Hant-CN", Some("zh-Hant")),
            ("ja-JP", Some("ja")),
            ("ko_KR.UTF-8", Some("ko")),
            ("nb_NO", Some("nb-NO")),
            ("en-x-owo", Some("en-x-owo")),
            ("C.UTF-8", None),
            ("unknown", None),
        ] {
            assert_eq!(
                supported_locale(requested, available),
                expected,
                "{requested}"
            );
        }
    }

    #[test]
    fn serializes_all_command_receipts() {
        assert_eq!(
            receipt_json(CommandReceipt::Applied {
                accepted_rev: Revision(8)
            }),
            json!({ "kind": "Applied", "acceptedRev": 8 }),
        );
        assert_eq!(
            receipt_json(CommandReceipt::Unchanged {
                current_rev: Revision(9)
            }),
            json!({ "kind": "Unchanged", "currentRev": 9 }),
        );
        assert_eq!(
            receipt_json(CommandReceipt::JobStarted {
                job: JobId(NonZeroU64::new(3).unwrap()),
                accepted_rev: Revision(10),
            }),
            json!({ "kind": "JobStarted", "job": 3, "acceptedRev": 10 }),
        );
    }

    #[test]
    fn window_visibility_throttles_overview_and_restores_configured_rate() {
        let directory = TestConfigDir::new();
        let mut session = directory.session();
        session.set_fast_mode(true);
        assert_eq!(session.overview.borrow().bridge.rate(), OverviewRate::Fast);

        session.set_window_focused(false);
        assert_eq!(
            session.overview.borrow().bridge.rate(),
            OverviewRate::UnfocusedFast
        );

        session.set_window_visible(false);
        assert_eq!(
            session.overview.borrow().bridge.rate(),
            OverviewRate::Background
        );

        session.set_fast_mode(false);
        assert_eq!(
            session.overview.borrow().bridge.rate(),
            OverviewRate::Background
        );

        session.set_window_visible(true);
        assert_eq!(
            session.overview.borrow().bridge.rate(),
            OverviewRate::Normal
        );

        session.set_fast_mode(true);
        assert_eq!(
            session.overview.borrow().bridge.rate(),
            OverviewRate::UnfocusedFast
        );

        session.set_window_focused(true);
        assert_eq!(session.overview.borrow().bridge.rate(), OverviewRate::Fast);
    }

    #[test]
    fn reset_settings_all_does_not_clear_gui_preferences_when_server_reset_fails() {
        let directory = TestConfigDir::new();
        let mut session = directory.session();
        session
            .set_preference("themeId".into(), json!("fox"))
            .unwrap();
        session
            .set_preference("fastMode".into(), json!(true))
            .unwrap();

        assert!(session.reset_settings("all".into()).is_err());
        assert_eq!(session.get_preferences()["themeId"], json!("fox"));
        assert_eq!(session.get_preferences()["fastMode"], json!(true));
    }

    #[test]
    fn external_pause_and_resume_commands_publish_tracking_paused_in_overview_json() {
        use slimevr_host::{HostOptions, RunningServer};
        let directory = TestConfigDir::new();
        let server = RunningServer::start(HostOptions {
            config_dir: directory.0.clone(),
            udp_tracker_port: 0,
            solarxr_ws_port: None,
            enable_desktop_ipc: false,
            enable_hid: false,
            auto_allow_unknown_udp: false,
            enable_oscquery: false,
            bindings_provider_auto_start: true,
            bind_loopback_only: true,
        })
        .unwrap();
        let engine = server.handle();
        let mut bridge = EngineBridge::new(engine.clone());

        let delivered = Arc::new(Mutex::new(Vec::<JsonValue>::new()));
        let capture = Arc::clone(&delivered);
        let _token = bridge.subscribe(move |delta| {
            capture.lock().unwrap().push(overview_json(delta));
        });

        let start = Instant::now();
        assert_eq!(bridge.poll_now(start), 1);

        engine
            .submit(Command::SetPauseTracking(true))
            .unwrap()
            .wait_blocking()
            .unwrap();
        assert_eq!(bridge.poll_now(start + Duration::from_millis(200)), 1);

        engine
            .submit(Command::SetPauseTracking(false))
            .unwrap()
            .wait_blocking()
            .unwrap();
        assert_eq!(bridge.poll_now(start + Duration::from_millis(400)), 1);

        let events = delivered.lock().unwrap();
        assert_eq!(events[0]["trackingPaused"], json!(false));
        assert_eq!(events[1]["trackingPaused"], json!(true));
        assert_eq!(events[2]["trackingPaused"], json!(false));
        drop(events);

        server.shutdown().unwrap();
    }

    #[test]
    fn decimate_imu_samples_caps_rate_and_preserves_distinct_fields_and_timestamps() {
        let mut raw = Vec::new();
        for i in 0..25 {
            let t_ms = 1000.0 + (i as f64) * 4.0;
            raw.push(TelemetrySample::Imu {
                t_ms,
                accel: [1.0, 0.0, 0.0],
                euler_deg: [0.0, 15.0, 0.0],
                raw_accel: Some([1.0, 0.0, 0.0]),
                linear_accel: Some([0.0, 1.0, 0.0]),
                raw_rotation_deg: Some([10.0, 45.0, -5.0]),
                adjusted_rotation_deg: Some([10.0, 15.0, -5.0]),
            });
        }
        let decimated = decimate_imu_samples(&raw, 33.0);
        assert!(
            decimated.len() <= 4,
            "expected <= 4 decimated samples, got {}",
            decimated.len()
        );
        assert!(decimated.len() >= 2);
        assert_eq!(decimated.last().unwrap().t_ms, 1096.0);
        for sample in &decimated {
            assert_ne!(sample.raw_rotation_deg, sample.adjusted_rotation_deg);
            assert_ne!(sample.raw_accel_mps2, sample.linear_accel_mps2);
        }
    }

    #[test]
    fn build_info_exposes_non_empty_metadata() {
        let info = SlimeEngineSession::build_info();
        assert_eq!(info["name"], env!("SLIMEVR_APP_NAME"));
        assert!(!info["version"].as_str().unwrap_or_default().is_empty());
        assert!(!info["gitSha"].as_str().unwrap_or_default().is_empty());
        assert!(!info["buildTime"].as_str().unwrap_or_default().is_empty());
    }

    #[test]
    fn autobone_status_json_serializes_ready_recording_and_failure_states() {
        use slimevr_host::AutoBoneRecordingProgressSnapshot;
        use slimevr_solver::{
            AutoBoneAppliedValues, AutoBoneBoneEstimate, AutoBoneProgress, AutoBoneReadiness,
        };

        let readiness = AutoBoneReadiness {
            worker_available: true,
            has_head_position: true,
            has_head_rotation: true,
            has_torso: true,
            has_legs: true,
            busy_other_calibration: false,
            paused: false,
        };
        let rec_snap = AutoBoneStatusSnapshot {
            availability: AutoBoneAvailability::Available,
            phase: AutoBonePhase::Recording,
            readiness,
            job_id: Some(JobId(NonZeroU64::new(7).unwrap())),
            epoch: Some(ProfileEpoch(3)),
            recording: Some(AutoBoneRecordingProgressSnapshot {
                sub_phase: AutoBoneRecordingSubPhase::Moving,
                elapsed_secs: 8.5,
                total_secs: 20.0,
                progress_ratio: 0.425,
                usable_frames: 400,
                hmd_excursion_m: 0.24,
                knee_excursion_deg: 36.0,
                can_finish_early: true,
                preserve_user_height: true,
            }),
            processing: Some(AutoBoneProgress {
                step: 10,
                total_steps: 25,
                slide_rms_m: 0.015,
            }),
            result: None,
            failure: None,
        };
        let rec_json = autobone_status_json(&rec_snap);
        assert_eq!(rec_json["availability"], "available");
        assert_eq!(rec_json["phase"], "recording");
        assert_eq!(rec_json["jobId"], json!(7));
        assert_eq!(rec_json["epoch"], json!(3));
        assert_eq!(rec_json["readiness"]["isReady"], json!(true));
        assert_eq!(rec_json["recording"]["subPhase"], "moving");
        assert_eq!(rec_json["recording"]["canFinishEarly"], json!(true));

        let base = SkeletonProportions::DEFAULT;
        let applied = AutoBoneAppliedValues {
            neck: 0.11,
            upper_chest: 0.16,
            lower_chest: 0.14,
            upper_waist: 0.13,
            lower_waist: 0.12,
            hip: 0.15,
            hips_width: 0.27,
            upper_leg: 0.42,
            lower_leg: 0.41,
        };
        let mk = |bone_key, previous_metres, estimated_metres, support| AutoBoneBoneEstimate {
            bone_key,
            previous_metres,
            estimated_metres,
            support,
        };
        let ready_snap = AutoBoneStatusSnapshot {
            availability: AutoBoneAvailability::Available,
            phase: AutoBonePhase::Ready,
            readiness,
            job_id: Some(JobId(NonZeroU64::new(8).unwrap())),
            epoch: Some(ProfileEpoch(3)),
            recording: None,
            processing: None,
            result: Some(AutoBoneResult {
                initial_proportions: base,
                proposed_proportions: applied.apply_to(base),
                applied_values: applied,
                updated_eye_height: Some(1.6848),
                height_estimation_fallback: false,
                estimates: [
                    mk("NECK", base.neck, applied.neck, BoneSupport::BandCoupled),
                    mk(
                        "UPPER_CHEST",
                        base.upper_chest,
                        applied.upper_chest,
                        BoneSupport::BandCoupled,
                    ),
                    mk(
                        "LOWER_CHEST",
                        base.lower_chest,
                        applied.lower_chest,
                        BoneSupport::BandCoupled,
                    ),
                    mk(
                        "UPPER_WAIST",
                        base.upper_waist,
                        applied.upper_waist,
                        BoneSupport::BandCoupled,
                    ),
                    mk(
                        "LOWER_WAIST",
                        base.lower_waist,
                        applied.lower_waist,
                        BoneSupport::BandCoupled,
                    ),
                    mk("HIP", base.hip, applied.hip, BoneSupport::BandCoupled),
                    mk(
                        "HIPS_WIDTH",
                        base.hips_width,
                        applied.hips_width,
                        BoneSupport::DataDriven,
                    ),
                    mk(
                        "UPPER_LEG",
                        base.upper_leg,
                        applied.upper_leg,
                        BoneSupport::DataDriven,
                    ),
                    mk(
                        "LOWER_LEG",
                        base.lower_leg,
                        applied.lower_leg,
                        BoneSupport::Clamped,
                    ),
                ],
                ankle_slide_rms_before_m: 0.045,
                ankle_slide_rms_after_m: 0.011,
                ankle_slide_p90_after_m: 0.016,
                fk_slide_rms_before_m: 0.047,
                fk_slide_rms_after_m: 0.013,
                inlier_ratio_left: 0.96,
                inlier_ratio_right: 0.94,
                usable_frames: 680,
                total_frames: 710,
                spine_band_count: 3,
            }),
            failure: Some(AutoBoneFailure::InterruptedByReset),
        };
        let ready_json = autobone_status_json(&ready_snap);
        assert_eq!(ready_json["phase"], "ready");
        assert_eq!(ready_json["failure"], "InterruptedByReset");
        assert_eq!(
            ready_json["result"]["estimates"][6]["support"],
            "dataDriven"
        );
        assert_eq!(ready_json["result"]["estimates"][8]["support"], "clamped");
        let standing = ready_json["result"]["updatedStandingHeightMetres"]
            .as_f64()
            .unwrap();
        assert!((standing - 1.8).abs() < 1e-4);
    }
}
