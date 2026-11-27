//! NSH `#[module]` and `#[class]` exports bridging `ext/slimevr-native` into TSX (`slimevr-native`).

use std::cell::RefCell;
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
    ActiveStatus, Bone, Command, CommandReceipt, DongleHardwareMeta, EphemeralOrigin, HardwareTrackerId,
    ProfileEpoch, ResetKind, Revision, StayAlignedPreset, TrackerHardwareMeta, TrackerIdentity,
    TrackerKey, TrackerStatus,
};
use slimevr_host::serial_console::{SerialConsoleManager, SerialConsoleSnapshot, SerialPortInfo};
use slimevr_state::{
    ChecklistStep, ConfigStore, DongleConfig, DongleSummary, PersistentSnapshot, TrackerConfig,
    TrackerSummary, UiSettingValue,
};

use crate::engine_bridge::{EngineBridge, OverviewDelta, OverviewRate, SubscriptionToken};
use crate::i18n::{FluentI18n, FluentValue, UiLocaleSpan, available_locales};
use crate::runtime_singleton::{config_dir, shared_engine_handle};
use crate::viewport_presenter::ViewportPresenter;

static I18N_DIR: LazyLock<PathBuf> =
    LazyLock::new(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets/i18n"));
static LOCALES: LazyLock<Vec<String>> = LazyLock::new(|| available_locales(&I18N_DIR));

static I18N: LazyLock<FluentI18n> =
    LazyLock::new(|| FluentI18n::load(&I18N_DIR).unwrap_or_default());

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

/// Fluent `.ftl` localization catalog evaluated in Rust over `assets/i18n/`.
#[module]
pub struct NativeI18n;

#[module]
impl NativeI18n {
    /// Lists all discovered locale codes in `assets/i18n/`.
    pub fn locales() -> Vec<String> {
        LOCALES.clone()
    }

    /// Formats a Fluent message or `.attribute` with locale fallback.
    pub fn format(locale: String, key: String, args: Option<JsonValue>) -> String {
        let owned = parse_fluent_args(args);
        let borrowed = borrow_args(&owned);
        I18N.format(&locale, &key, &borrowed)
    }

    /// Formats a Fluent message into structured rich-text spans (`Text`, `Bold`, `DocsLink`, `DiscordLink`, `ExternalLink`).
    pub fn format_rich(locale: String, key: String, args: Option<JsonValue>) -> JsonValue {
        let owned = parse_fluent_args(args);
        let borrowed = borrow_args(&owned);
        let spans = I18N.format_rich(&locale, &key, &borrowed);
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
    StayAlignedRecordPose {
        #[serde(with = "StayAlignedPresetDef")]
        pose: StayAlignedPreset,
    },
}

fn parse_command(value: JsonValue) -> Result<Command, String> {
    let command: WireCommand =
        serde_json::from_value(value).map_err(|error| format!("invalid engine command: {error}"))?;
    Ok(match command {
        WireCommand::Reset { reset } => Command::Reset(reset.into()),
        WireCommand::AssignTracker { tracker, epoch, bone } => Command::AssignTracker {
            tracker: tracker.0,
            epoch: ProfileEpoch(epoch),
            bone: bone.map(|bone| bone.0),
        },
        WireCommand::SetManualMounting { tracker, epoch, rotation_xyzw } => {
            Command::ManualMountingAtEpoch {
                tracker: tracker.0,
                epoch: ProfileEpoch(epoch),
                mounting: slimevr_domain::Rotation::try_from_xyzw(rotation_xyzw)
                    .map_err(|err| err.to_string())?,
            }
        }
        WireCommand::SetPauseTracking { paused } => Command::SetPauseTracking(paused),
        WireCommand::SwitchSettingsProfile { profile } => Command::SwitchSettingsProfile(profile),
        WireCommand::SwitchUserProfile { profile } => Command::SwitchUserProfile(profile),
        WireCommand::StartBvhRecording { path } => Command::StartBvhRecording { path },
        WireCommand::StopBvhRecording => Command::StopBvhRecording,
        WireCommand::StartHeightCalibration => Command::StartHeightCalibration,
        WireCommand::StayAlignedRecordPose { pose } => Command::StayAlignedRecordPose { pose },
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
    Udp { device_mac_or_host: &'a str, sensor_index: u8 },
    HidRadio { wireless_addr: &'a [u8; 6] },
    HidRadioV3 { hardware_id: &'a [u8; 8] },
    Driver { hardware_id: &'a str },
}

impl<'a> From<&'a HardwareTrackerId> for WireHardwareId<'a> {
    fn from(id: &'a HardwareTrackerId) -> Self {
        match id {
            HardwareTrackerId::Udp { device_mac_or_host, sensor_index } => {
                Self::Udp { device_mac_or_host, sensor_index: *sensor_index }
            }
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
            TrackerIdentity::Persistent(id) => Self::Persistent { hardware_id: id.into() },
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
    temp_c: Option<f32>,
    rssi_dbm: Option<i8>,
    ping_ms: Option<u16>,
    rotation_deg: Option<[f32; 3]>,
    accel_mps2: Option<[f32; 3]>,
    packet_loss_pct: Option<f32>,
    stay_aligned_yaw_deg: Option<f32>,
    stay_aligned_locked: bool,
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
            temp_c: row.temp_c,
            rssi_dbm: row.rssi_dbm,
            ping_ms: row.ping_ms,
            rotation_deg: row.rotation_deg,
            accel_mps2: row.accel_mps2,
            packet_loss_pct: row.packet_loss_pct,
            stay_aligned_yaw_deg: row.stay_aligned_yaw_deg,
            stay_aligned_locked: row.stay_aligned_locked,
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
#[serde(rename_all = "camelCase")]
struct WireOverview<'delta, 'snapshot> {
    initial: bool,
    revisions: Option<WireRevisions>,
    profile_epoch: Option<u64>,
    active_settings_profile: Option<&'snapshot str>,
    active_user_profile: Option<&'snapshot str>,
    #[serde(serialize_with = "serialize_tracker_rows")]
    updated_trackers: &'delta [&'snapshot TrackerSummary],
    #[serde(serialize_with = "serialize_tracker_keys")]
    removed_trackers: &'delta [TrackerKey],
    dongles: Option<WireDongles<'snapshot>>,
    checklist_bits: Option<u32>,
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
        updated_trackers: &delta.updated_trackers,
        removed_trackers: &delta.removed_trackers,
        dongles: delta.dongles.map(WireDongles),
        checklist_bits: delta.checklist_bits,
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
    if let Some(locale) = std::iter::successors(Some(tag), |tag| {
        tag.rsplit_once('-').map(|(base, _)| base)
    })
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
    let read_env = |name| std::env::var(name).ok().filter(|value| !value.trim().is_empty());
    let requested = read_env("SLIMEVR_LOCALE").or_else(|| {
        #[cfg(windows)]
        {
            windows_locale().or_else(|| read_env("LANG"))
        }
        #[cfg(not(windows))]
        {
            ["LC_ALL", "LC_MESSAGES", "LANG"].into_iter().find_map(read_env)
        }
    });
    requested
        .as_deref()
        .and_then(|locale| supported_locale(locale, &LOCALES))
        .map(str::to_owned)
        .unwrap_or_else(|| "en".into())
}

fn normalized_preference(key: &str, value: JsonValue) -> JsonValue {
    match key {
        "themeId" if !value.as_str().is_some_and(|theme| !theme.trim().is_empty()) => json!("slime"),
        "locale" => {
            let requested = value.as_str();
            match requested.and_then(|locale| supported_locale(locale, &LOCALES)) {
                Some(locale) if Some(locale) == requested => value,
                Some(locale) => JsonValue::String(locale.to_owned()),
                None => JsonValue::String(default_locale()),
            }
        }
        "fastMode" if !value.is_boolean() => JsonValue::Bool(false),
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
    for key in ["themeId", "locale", "fastMode"] {
        let value = preferences.remove(key).unwrap_or_default();
        preferences.insert(key.to_owned(), normalized_preference(key, value));
    }
    preferences
}

fn overview_rate(fast_mode: bool) -> OverviewRate {
    if fast_mode {
        OverviewRate::Fast
    } else {
        OverviewRate::Normal
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct UiState {
    tracking_paused: bool,
    bvh_recording: bool,
    theme_id: String,
    locale: String,
    fast_mode: bool,
}

impl UiState {
    fn from_preferences(preferences: &Map<String, JsonValue>) -> Self {
        Self {
            tracking_paused: false,
            bvh_recording: false,
            theme_id: preferences["themeId"]
                .as_str()
                .expect("normalized theme")
                .to_owned(),
            locale: preferences["locale"]
                .as_str()
                .expect("normalized locale")
                .to_owned(),
            fast_mode: preferences["fastMode"].as_bool().expect("normalized fast mode"),
        }
    }

    fn json(&self) -> JsonValue {
        serde_json::to_value(self).expect("the UI wire format contains only JSON values")
    }
}

// NSH callbacks are !Send. The bridge's listener writes snapshots to this outbox;
// the NSH timer task drains it and posts callbacks on the engine thread.
struct OverviewListeners {
    bridge: EngineBridge,
    listeners: BTreeMap<u64, (Callback<JsonValue>, SubscriptionToken)>,
    outbox: Arc<Mutex<Vec<(u64, JsonValue)>>>,
}

impl OverviewListeners {
    fn new(bridge: EngineBridge) -> Self {
        Self {
            bridge,
            listeners: BTreeMap::new(),
            outbox: Arc::default(),
        }
    }

    fn subscribe(&mut self, id: u64, listener: Callback<JsonValue>) {
        let outbox = Arc::clone(&self.outbox);
        let token = self.bridge.subscribe(move |delta| {
            outbox.lock().expect("overview outbox poisoned").push((id, overview_json(delta)));
        });
        self.listeners.insert(id, (listener, token));
        self.poll(true);
    }

    fn poll(&mut self, immediate: bool) {
        let now = Instant::now();
        let delivered = if immediate { self.bridge.poll_now(now) } else { self.bridge.poll(now) };
        if delivered == 0 {
            return;
        }
        for (id, delta) in self.outbox.lock().expect("overview outbox poisoned").drain(..) {
            if let Some((listener, _)) = self.listeners.get(&id) {
                listener.post(delta);
            }
        }
    }

    fn interval(&self) -> Duration {
        match self.bridge.rate() {
            OverviewRate::Normal => OverviewRate::Normal.interval(),
            OverviewRate::Fast => Duration::from_millis(16),
        }
    }
}

#[derive(Clone, Copy)]
enum UiCommand {
    TrackingPaused(bool),
    BvhRecording(bool),
}

impl UiCommand {
    fn from_command(command: &Command) -> Option<Self> {
        match command {
            Command::SetPauseTracking(paused) => Some(Self::TrackingPaused(*paused)),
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

fn wire_object<const N: usize>(fields: [(&str, JsonValue); N]) -> JsonValue {
    JsonValue::Object(fields.into_iter().map(|(key, value)| (key.to_owned(), value)).collect())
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
        ("ports", JsonValue::Array(snapshot.ports.into_iter().map(port_json).collect())),
        ("selection", snapshot.selection.into()),
        ("openedPort", snapshot.opened_port.map(port_json).into()),
        ("lines", JsonValue::Array(snapshot.lines.into_iter().map(|(id, text)| {
            wire_object([("id", id.to_string().into()), ("text", text.into())])
        }).collect())),
    ])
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

// SolarXR schema/datatypes/hardware_info.fbs. Code zero is UNKNOWN in all three enums.
const BOARDS: &[&str] = &[
    "SLIMEVR_LEGACY", "SLIMEVR_DEV", "NODEMCU", "CUSTOM", "WROOM32", "WEMOSD1MINI",
    "TTGO_TBASE", "ESP01", "SLIMEVR", "LOLIN_C3_MINI", "BEETLE32C3", "ESP32C3DEVKITM1",
    "OWOTRACK", "WRANGLER", "MOCOPI", "WEMOSWROOM02", "XIAO_ESP32C3", "HARITORA",
    "ESP32C6DEVKITC1", "GLOVE_IMU_SLIMEVR_DEV", "GESTURES", "SLIMEVR_V1_2",
    "ESP32S3_SUPERMINI", "GENERIC_NRF", "SLIMEVR_BUTTERFLY_DEV", "SLIMEVR_BUTTERFLY",
];
const IMUS: &[&str] = &[
    "MPU9250", "MPU6500", "BNO080", "BNO085", "BNO055", "MPU6050", "BNO086", "BMI160",
    "ICM20948", "ICM42688", "BMI270", "LSM6DS3TRC", "LSM6DSV", "LSM6DSO", "LSM6DSR",
    "ICM45686", "ICM45605", "ADC_RESISTANCE", "ICM55686",
];
const MCUS: &[&str] = &[
    "ESP8266", "ESP32", "OWOTRACK_ANDROID", "WRANGLER", "OWOTRACK_IOS", "ESP32_C3",
    "MOCOPI", "HARITORA", "NRF52", "NRF54L",
];

fn hardware_label(code: u16, names: &[&str], prefix: &str, fallback: &str) -> Option<String> {
    let index = usize::from(code.checked_sub(1)?);
    Some(if code == 250 {
        format!("{prefix}_DEV_RESERVED")
    } else if let Some(name) = names.get(index) {
        format!("{prefix}_{name}")
    } else {
        format!("{fallback} #{code}")
    })
}

// Gregorian civil date from days since 1970-01-01 (Howard Hinnant's civil_from_days).
fn utc_date(seconds: i64) -> Option<String> {
    let days = seconds.div_euclid(86_400) + 719_468;
    let era = days.div_euclid(146_097);
    let day_of_era = days.rem_euclid(146_097);
    let year_of_era = (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month + 2) / 5 + 1;
    let year = era * 400 + year_of_era + i64::from(month >= 10);
    let month = month + if month < 10 { 3 } else { -9 };
    (1..=9999).contains(&year).then(|| format!("{year:04}-{month:02}-{day:02}"))
}

fn tracker_metadata(config: Option<&TrackerConfig>, hw: Option<&TrackerHardwareMeta>) -> JsonValue {
    json!({
        "customName": config.and_then(|c| c.custom_name.as_deref()),
        "allowMag": config.and_then(|c| c.mag_enabled),
        "mountingOrientation": config.map(|c| c.mounting_orientation),
        "board": hw.and_then(|h| hardware_label(h.board_type, BOARDS, "BOARD", "Board")),
        "customBoard": hw.and_then(|h| h.custom_board.as_deref()),
        "imu": hw.and_then(|h| hardware_label(h.imu_type, IMUS, "IMU", "IMU")),
        "mcu": hw.and_then(|h| hardware_label(h.mcu_type, MCUS, "MCU", "MCU")),
        "firmwareVersion": hw.map(|h| h.firmware.as_ref()).filter(|s| !s.is_empty()),
        "firmwareDate": hw.and_then(|h| h.firmware_date.as_deref()),
        "protocolVersion": hw.and_then(|h| h.protocol_version),
    })
}

fn dongle_metadata(config: Option<&DongleConfig>, hw: Option<&DongleHardwareMeta>) -> JsonValue {
    json!({
        "customName": config.and_then(|c| c.custom_name.as_deref()),
        "firmwareVersion": hw.map(|h| h.firmware.as_ref()).filter(|s| !s.is_empty()),
        "firmwareDate": hw.and_then(|h| h.firmware_date_unix).and_then(utc_date),
        "protocolVersion": hw.and_then(|h| h.protocol_version),
        "model": hw.and_then(|h| h.model.as_deref()).filter(|s| !s.is_empty()),
        "manufacturer": hw.and_then(|h| h.manufacturer.as_deref()).filter(|s| !s.is_empty()),
    })
}

/// Native session handle bridging TSX to the in-process `slimevr-host` runtime.
#[class]
pub struct SlimeEngineSession {
    startup_error: Option<String>,
    overview: Rc<RefCell<OverviewListeners>>,
    ui: UiState,
    config: ConfigStore,
    serial: SerialConsoleManager,
    preferences: Map<String, JsonValue>,
    ui_listeners: Rc<RefCell<BTreeMap<u64, Callback<JsonValue>>>>,
    next_listener: u64,
    pause_revision: Option<Revision>,
    bvh_revision: Option<Revision>,
    presenter: ViewportPresenter,
}

#[class]
impl SlimeEngineSession {
    /// Starts the shared server if needed and attaches this session to it.
    pub fn new() -> Self {
        let (bridge, startup_error) = match shared_engine_handle() {
            Ok(engine) => (EngineBridge::new(engine), None),
            Err(error) => (EngineBridge::detached(), Some(error)),
        };
        Self::with_bridge(bridge, startup_error, ConfigStore::new(config_dir()))
    }

    /// Posts a full baseline followed by low-rate tracker and engine changes.
    pub fn on_overview(
        &mut self,
        #[args(delta)] listener: Callback<JsonValue>,
        cx: CallCx<'_>,
    ) -> Stop {
        if !self.is_attached() {
            let mut baseline = OverviewDelta::default();
            baseline.initial = true;
            listener.post(overview_json(&baseline));
            return Stop::default();
        }

        let id = self.listener_id();
        self.overview.borrow_mut().subscribe(id, listener);
        let overview = Rc::downgrade(&self.overview);
        let task_overview = overview.clone();
        cx.start(async move {
            loop {
                let interval = {
                    let Some(overview) = task_overview.upgrade() else {
                        break;
                    };
                    let mut overview = overview.borrow_mut();
                    if !overview.listeners.contains_key(&id) {
                        break;
                    }
                    overview.poll(false);
                    overview.interval()
                };
                timer(interval).await;
            }
        });
        Stop::new(move || {
            if let Some(overview) = overview.upgrade() {
                overview.borrow_mut().listeners.remove(&id);
            }
        })
    }

    /// Posts the current UI state and subsequent replacements until stopped.
    pub fn on_ui_state(&mut self, #[args(state)] listener: Callback<JsonValue>) -> Stop {
        let id = self.listener_id();
        listener.post(self.ui.json());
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
                return Err(error.clone());
            }
            session.overview.borrow().bridge.dispatch_command(command).map_err(|error| error.to_string())
        })?;
        let receipt = blocking(move || ticket.wait_blocking())
            .await
            .map_err(|error| error.to_string())?
            .map_err(|error| error.to_string())?;
        if !this.is_disposed() {
            this.with_mut(|session| {
                if let (Some(update), CommandReceipt::Applied { accepted_rev }) = (ui_command, receipt) {
                    session.apply_ui_command(update, accepted_rev);
                }
                session.overview.borrow_mut().poll(true);
            });
        }
        Ok(receipt_json(receipt))
    }

    /// Enables or disables the faster overview polling cadence.
    pub fn set_fast_mode(&mut self, enabled: bool) {
        if self.ui.fast_mode != enabled {
            self.ui.fast_mode = enabled;
            self.overview.borrow_mut().bridge.set_rate(overview_rate(enabled));
            self.post_ui_state();
        }
    }

    /// Selects the theme reported to the UI.
    pub fn set_theme_id(&mut self, theme_id: String) {
        if self.ui.theme_id != theme_id {
            self.ui.theme_id = theme_id;
            self.post_ui_state();
        }
    }

    /// Selects the locale reported to the UI.
    pub fn set_locale(&mut self, locale: String) {
        if self.ui.locale != locale {
            self.ui.locale = locale;
            self.post_ui_state();
        }
    }

    /// Returns the saved UI preferences, with defaults for appearance and update rate.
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

    /// Returns active engine settings, available profiles and persistent checklist mutes.
    pub fn get_engine_settings(&self) -> JsonValue {
        let mut settings = self.config.list_settings_profiles();
        let mut user = self.config.list_user_profiles();
        let snapshot = match self.config_snapshot() {
            Ok(snapshot) => snapshot,
            Err(error) => return json!({
                "values": {}, "profiles": { "settings": settings, "user": user },
                "mutedChecklist": [], "error": error,
            }),
        };
        include_active(&mut settings, &snapshot.global().selected_settings_profile);
        include_active(&mut user, &snapshot.global().selected_user_profile);
        let profile = snapshot.settings();
        let values = profile.ui_values().map(|(key, value)| {
            let json = match value {
                UiSettingValue::Bool(b) => JsonValue::Bool(b),
                UiSettingValue::Integer(n) => n.into(),
                UiSettingValue::Decimal(n) => n.into(),
                UiSettingValue::Text(s) => s.into(),
            };
            (key.to_owned(), json)
        }).collect::<Map<_, _>>();
        let muted = CHECKLIST_NAMES.iter().enumerate()
            .filter_map(|(index, name)| profile.checklist_step_muted(name).then_some(index + 1))
            .collect::<Vec<_>>();
        wire_object([
            ("values", JsonValue::Object(values)),
            ("profiles", wire_object([("settings", settings.into()), ("user", user.into())])),
            ("mutedChecklist", muted.into()),
        ])
    }

    /// Applies a setting to the active engine profile and schedules its persistence.
    pub fn set_engine_setting(&mut self, key: String, value: JsonValue) -> Result<JsonValue, String> {
        self.run_command(Command::SetEngineSetting {
            key: key.into_boxed_str(),
            json: value.to_string().into_boxed_str(),
        })?;
        Ok(self.get_engine_settings())
    }

    /// Adds a default settings or user profile without activating it.
    pub fn create_profile(&mut self, kind: String, name: String) -> Result<JsonValue, String> {
        self.run_command(Command::CreateProfile { user: profile_is_user(&kind)?, name: name.into_boxed_str() })?;
        Ok(self.get_engine_settings())
    }

    /// Removes an inactive profile and its backup.
    pub fn delete_profile(&mut self, kind: String, name: String) -> Result<JsonValue, String> {
        self.run_command(Command::DeleteProfile { user: profile_is_user(&kind)?, name: name.into_boxed_str() })?;
        Ok(self.get_engine_settings())
    }

    /// Changes the selected settings profile's persistent mute for a SolarXR checklist step.
    pub fn set_checklist_muted(&mut self, step: u32, muted: bool) -> Result<JsonValue, String> {
        let name = step.checked_sub(1).and_then(|i| CHECKLIST_NAMES.get(i as usize))
            .ok_or_else(|| format!("unknown checklist step: {step}"))?;
        self.run_command(Command::SetChecklistMuted { step: (*name).into(), muted })?;
        Ok(self.get_engine_settings())
    }

    /// Opens a serial console. Null selects the first recognized USB device.
    pub fn serial_start(&mut self, selection: Option<String>, baud: u32) -> Result<JsonValue, String> {
        self.serial.start(selection.as_deref(), baud).map(serial_json)
    }

    /// Returns current port availability and the active console's bounded line history.
    pub fn serial_poll(&mut self) -> JsonValue {
        serial_json(self.serial.poll())
    }

    /// Sends a supported console command to the named open port.
    pub fn serial_send_command(&mut self, port: String, command: String) -> Result<(), String> {
        self.serial.send_command(&port, &command)
    }

    /// Provisions Wi-Fi credentials on the selected ESP bridge.
    pub fn serial_set_wifi(&mut self, port: String, ssid: String, password: String) -> Result<(), String> {
        self.serial.set_wifi(&port, &ssid, &password)
    }

    /// Closes the serial port and stops its reader.
    pub fn serial_stop(&mut self) {
        self.serial.stop();
    }

    /// Temporarily admits a Wi-Fi tracker, or any new tracker when no MAC is given.
    pub fn allow_wifi_discovery(&self, mac_or_any: Option<String>, duration_secs: u32) -> Result<(), String> {
        let overview = self.overview.borrow();
        let engine = overview.bridge.engine().ok_or("engine not attached")?;
        engine.allow_wifi_device(mac_or_any.as_deref(), Duration::from_secs(u64::from(duration_secs)))
            .map_err(|err| err.to_string())
    }

    /// Sets the durable receiver label. Null or an empty name restores its hardware name.
    pub fn rename_dongle(&mut self, dongle_id: String, name: Option<String>) -> Result<(), String> {
        if dongle_id.trim().is_empty() {
            return Err("missing dongle id".into());
        }
        let name = name.as_deref().map(str::trim).filter(|name| !name.is_empty()).map(Box::from);
        self.run_command(Command::RenameDongle { id: dongle_id.into_boxed_str(), name })
    }

    /// Sets the durable tracker label. Null or a blank name restores its hardware name.
    pub fn rename_tracker(&mut self, persistent_id: String, name: Option<String>) -> Result<(), String> {
        let name = name.as_deref().map(str::trim).filter(|s| !s.is_empty()).map(Box::from);
        self.run_command(Command::RenameTracker { id: persistent_id.into_boxed_str(), name })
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
            for row in &overview.dongles {
                let id = row.id.0.as_ref();
                dongles.insert(id.to_owned(), dongle_metadata(devices.dongles.get(id), Some(&row.hardware)));
            }
            for row in &overview.trackers {
                if let TrackerIdentity::Persistent(hardware_id) = &row.identity {
                    let id = hardware_id.to_string();
                    let metadata = tracker_metadata(devices.trackers.get(&id), row.hardware.as_deref());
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
                trackers.insert(id.clone(), tracker_metadata(Some(config), None));
            }
        }
        wire_object([("dongles", JsonValue::Object(dongles)), ("trackers", JsonValue::Object(trackers))])
    }

    /// Sets a persistent tracker-specific magnetometer preference.
    pub fn set_tracker_magnetometer(&mut self, persistent_id: String, enabled: bool) -> Result<(), String> {
        if persistent_id.trim().is_empty() {
            return Err("missing tracker id".into());
        }
        self.run_command(Command::SetTrackerMagnetometer { id: persistent_id.into_boxed_str(), enabled })
    }

    /// Forgets a Wi-Fi tracker device, including all of its sensors and saved approval.
    pub fn forget_wifi_device(&mut self, mac_or_host: String) -> Result<(), String> {
        if mac_or_host.trim().is_empty() {
            return Err("missing Wi-Fi device id".into());
        }
        self.run_command(Command::ForgetWifiDevice { mac_or_host: mac_or_host.into_boxed_str() })
    }

    /// Opens the configuration directory in the system file manager.
    ///
    /// # Errors
    /// Throws if the directory cannot be created or the file manager cannot be launched.
    pub fn open_config_directory(&self) -> Result<(), String> {
        let launcher = if cfg!(target_os = "windows") {
            "explorer.exe"
        } else if cfg!(target_os = "macos") {
            "open"
        } else if cfg!(target_os = "linux") {
            "xdg-open"
        } else {
            return Err("opening the configuration directory is not supported on this platform".into());
        };
        let directory = self.config.directory();
        fs::create_dir_all(directory)
            .map_err(|error| format!("could not create {}: {error}", directory.display()))?;
        let directory = std::path::absolute(directory)
            .map_err(|error| format!("could not resolve {}: {error}", directory.display()))?;
        let mut child = ProcessCommand::new(launcher)
            .arg(directory)
            .spawn()
            .map_err(|error| format!("could not launch {launcher}: {error}"))?;
        std::thread::spawn(move || {
            let _ = child.wait();
        });
        Ok(())
    }

    /// Reads the global, active profile, device, and UI configuration as text.
    ///
    /// # Errors
    /// Throws if a saved configuration document cannot be read.
    pub fn read_raw_config(&self) -> Result<String, String> {
        self.config.raw_config().map_err(|error| error.to_string())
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

impl SlimeEngineSession {
    fn with_bridge(
        mut bridge: EngineBridge,
        startup_error: Option<String>,
        config: ConfigStore,
    ) -> Self {
        let preferences = load_preferences(&config);
        let ui = UiState::from_preferences(&preferences);
        bridge.set_rate(overview_rate(ui.fast_mode));
        Self {
            startup_error,
            overview: Rc::new(RefCell::new(OverviewListeners::new(bridge))),
            ui,
            config,
            serial: SerialConsoleManager::default(),
            preferences,
            ui_listeners: Rc::default(),
            next_listener: 0,
            pause_revision: None,
            bvh_revision: None,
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
        let ticket = self.overview.borrow().bridge.dispatch_command(command).map_err(|err| err.to_string())?;
        ticket.wait_blocking().map(|_| ()).map_err(|err| err.to_string())
    }

    fn apply_preferences(&mut self) {
        let theme = self.preferences["themeId"].as_str().expect("normalized theme");
        if self.ui.theme_id != theme {
            self.ui.theme_id = theme.to_owned();
        }
        let locale = self.preferences["locale"].as_str().expect("normalized locale");
        if self.ui.locale != locale {
            self.ui.locale = locale.to_owned();
        }
        let fast_mode = self.preferences["fastMode"].as_bool().expect("normalized fast mode");
        if self.ui.fast_mode != fast_mode {
            self.ui.fast_mode = fast_mode;
            self.overview.borrow_mut().bridge.set_rate(overview_rate(fast_mode));
        }
    }

    fn listener_id(&mut self) -> u64 {
        let id = self.next_listener;
        self.next_listener += 1;
        id
    }

    fn post_ui_state(&self) {
        let listeners = self.ui_listeners.borrow();
        let mut listeners = listeners.values();
        if let Some(last) = listeners.next_back() {
            let state = self.ui.json();
            for listener in listeners {
                listener.post(state.clone());
            }
            last.post(state);
        }
    }

    fn apply_ui_command(&mut self, update: UiCommand, revision: Revision) {
        let (value, current, last_revision) = match update {
            UiCommand::TrackingPaused(paused) => (paused, &mut self.ui.tracking_paused, &mut self.pause_revision),
            UiCommand::BvhRecording(recording) => (recording, &mut self.ui.bvh_recording, &mut self.bvh_revision),
        };
        // Blocking ticket waits may complete on the UI thread in a different order.
        if last_revision.is_none_or(|last| revision > last) {
            *last_revision = Some(revision);
            if *current != value {
                *current = value;
                self.post_ui_state();
            }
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
        let hardware = TrackerHardwareMeta { board_type: 80, imu_type: 81, ..Default::default() };
        let metadata = tracker_metadata(None, Some(&hardware));
        assert_eq!(metadata["board"], "Board #80");
        assert_eq!(metadata["imu"], "IMU #81");
        for missing in ["mcu", "firmwareVersion", "protocolVersion", "customName", "allowMag"] {
            assert!(metadata[missing].is_null());
        }
        assert!(tracker_metadata(None, Some(&TrackerHardwareMeta::default()))["board"].is_null());
    }

    #[test]
    fn overview_json_round_trip() {
        let row = TrackerSummary {
            key: TrackerKey { slot: 3, generation: NonZeroU64::MIN },
            row_revision: Revision(6),
            identity: TrackerIdentity::Persistent(HardwareTrackerId::HidRadioV3 {
                hardware_id: [0, 1, 2, 3, 4, 5, 6, 255],
            }),
            dongle_id: Some(DongleId("rx-1".into())),
            hardware: None,
            assigned_bone: Some(Bone::LeftUpperLeg),
            status: TrackerStatus::Active(ActiveStatus::TimedOut),
            tps: 61,
            battery_pct: Some(74.5),
            battery_volts: Some(3.75),
            temp_c: None,
            rssi_dbm: Some(-44),
            ping_ms: Some(8),
            rotation_deg: Some([1.0, -2.5, 3.25]),
            accel_mps2: Some([0.25, 1.0, -4.0]),
            packet_loss_pct: Some(0.125),
            stay_aligned_yaw_deg: Some(6.25),
            stay_aligned_locked: true,
        };
        let dongles = [DongleSummary { id: DongleId("rx-1".into()), hardware: Default::default(), connected: true, paired_count: 4 }];
        let delta = OverviewDelta {
            initial: false,
            revisions: Some(OverviewRevisions { accepted: Revision(6), applied: Revision(5), durable: Revision(4) }),
            profile_epoch: Some(ProfileEpoch(2)),
            active_settings_profile: Some("tracking"),
            active_user_profile: Some("sam"),
            updated_trackers: vec![&row],
            removed_trackers: vec![TrackerKey { slot: 8, generation: NonZeroU64::new(2).unwrap() }],
            dongles: Some(&dongles),
            checklist_bits: Some(32),
        };
        let json = overview_json(&delta);
        let round_trip: JsonValue = serde_json::from_str(&json.to_string()).unwrap();
        assert_eq!(round_trip, json!({
            "initial": false,
            "revisions": { "accepted": 6, "applied": 5, "durable": 4 },
            "profileEpoch": 2,
            "activeSettingsProfile": "tracking",
            "activeUserProfile": "sam",
            "updatedTrackers": [{
                "key": { "slot": 3, "generation": 1 },
                "rowRevision": 6,
                "identity": { "kind": "Persistent", "hardwareId": {
                    "kind": "HidRadioV3", "hardwareId": [0, 1, 2, 3, 4, 5, 6, 255],
                } },
                "dongleId": "rx-1",
                "assignedBone": "LeftUpperLeg",
                "status": { "kind": "Active", "status": "TimedOut" },
                "tps": 61, "batteryPct": 74.5, "batteryVolts": 3.75, "tempC": null,
                "rssiDbm": -44, "pingMs": 8, "stayAlignedYawDeg": 6.25,
                "rotationDeg": [1.0, -2.5, 3.25], "accelMps2": [0.25, 1.0, -4.0],
                "packetLossPct": 0.125, "stayAlignedLocked": true,
            }],
            "removedTrackers": [{ "slot": 8, "generation": 2 }],
            "dongles": [{ "id": "rx-1", "connected": true, "pairedCount": 4 }],
            "checklistBits": 32,
        }));
    }

    #[test]
    fn tracker_identity_json_round_trip() {
        for (id, expected) in [
            (
                HardwareTrackerId::Udp { device_mac_or_host: "room.local".into(), sensor_index: 9 },
                json!({ "kind": "Udp", "deviceMacOrHost": "room.local", "sensorIndex": 9 }),
            ),
            (
                HardwareTrackerId::HidRadio { wireless_addr: [1, 2, 3, 4, 5, 6] },
                json!({ "kind": "HidRadio", "wirelessAddr": [1, 2, 3, 4, 5, 6] }),
            ),
            (
                HardwareTrackerId::HidRadioV3 { hardware_id: [1, 2, 3, 4, 5, 6, 7, 8] },
                json!({ "kind": "HidRadioV3", "hardwareId": [1, 2, 3, 4, 5, 6, 7, 8] }),
            ),
            (
                HardwareTrackerId::Driver { hardware_id: "driver/name".into() },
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
            let identity = TrackerIdentity::Ephemeral { origin, name: "head".into() };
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
            (json!({ "kind": "MountingPose" }), ResetKind::MountingPose { parts: None }),
            (json!({ "kind": "MountingPose", "parts": null }), ResetKind::MountingPose { parts: None }),
            (
                json!({ "kind": "MountingPose", "parts": ["LeftFoot", "RightThumbDistal"] }),
                ResetKind::MountingPose { parts: Some(Box::new([Bone::LeftFoot, Bone::RightThumbDistal])) },
            ),
        ] {
            assert!(matches!(parse(json!({ "kind": "Reset", "reset": wire })), Command::Reset(reset) if reset == expected));
        }
        for (wire, expected) in [(json!("LeftHand"), Some(Bone::LeftHand)), (JsonValue::Null, None)] {
            let assign = parse(json!({
                "kind": "AssignTracker", "tracker": { "slot": 3, "generation": 8 }, "epoch": 10, "bone": wire,
            }));
            assert!(matches!(assign, Command::AssignTracker { tracker, epoch: ProfileEpoch(10), bone }
                if tracker.slot == 3 && tracker.generation.get() == 8 && bone == expected));
        }
        let mounting = parse(json!({
            "kind":"SetManualMounting", "tracker":{"slot":4,"generation":2},
            "epoch":9, "rotationXyzw":[0.0,1.0,0.0,0.0],
        }));
        assert!(matches!(mounting, Command::ManualMountingAtEpoch { tracker, epoch: ProfileEpoch(9), mounting }
            if tracker.slot == 4 && tracker.generation.get() == 2 && mounting.xyzw() == [0.0, 1.0, 0.0, 0.0]));
        assert!(matches!(parse(json!({ "kind": "SetPauseTracking", "paused": true })), Command::SetPauseTracking(true)));
        assert!(matches!(parse(json!({ "kind": "SwitchSettingsProfile", "profile": "tracking" })), Command::SwitchSettingsProfile(profile) if &*profile == "tracking"));
        assert!(matches!(parse(json!({ "kind": "SwitchUserProfile", "profile": "sam" })), Command::SwitchUserProfile(profile) if &*profile == "sam"));
        assert!(matches!(parse(json!({ "kind": "StartBvhRecording", "path": "capture.bvh" })), Command::StartBvhRecording { path } if path == std::path::Path::new("capture.bvh")));
        assert!(matches!(parse(json!({ "kind": "StopBvhRecording" })), Command::StopBvhRecording));
        assert!(matches!(parse(json!({ "kind": "StartHeightCalibration" })), Command::StartHeightCalibration));
        for (wire, expected) in [
            ("Standing", StayAlignedPreset::Standing),
            ("SittingChair", StayAlignedPreset::SittingChair),
            ("FlatGround", StayAlignedPreset::FlatGround),
        ] {
            assert!(matches!(parse(json!({ "kind": "StayAlignedRecordPose", "pose": wire })), Command::StayAlignedRecordPose { pose } if pose == expected));
        }
    }

    #[test]
    fn serializes_tracker_statuses_and_initial_ui_state() {
        for (status, expected) in [
            (TrackerStatus::Active(ActiveStatus::Ok), json!({ "kind": "Active", "status": "Ok" })),
            (TrackerStatus::Active(ActiveStatus::Sleeping), json!({ "kind": "Active", "status": "Sleeping" })),
            (TrackerStatus::Active(ActiveStatus::TimedOut), json!({ "kind": "Active", "status": "TimedOut" })),
            (TrackerStatus::Occluded, json!({ "kind": "Occluded" })),
            (TrackerStatus::Disconnected, json!({ "kind": "Disconnected" })),
            (TrackerStatus::Busy, json!({ "kind": "Busy" })),
            (TrackerStatus::Error, json!({ "kind": "Error" })),
        ] {
            assert_eq!(serde_json::to_value(WireStatus::from(status)).unwrap(), expected);
        }
        let state = UiState::from_preferences(&load_preferences(&ConfigStore::new(
            TestConfigDir::new().0.as_path(),
        )));
        assert!(available_locales(&I18N_DIR).contains(&state.locale));
        assert_eq!(state.json(), json!({
            "trackingPaused": false,
            "bvhRecording": false,
            "themeId": "slime",
            "locale": state.locale,
            "fastMode": false,
        }));
    }

    struct TestConfigDir(PathBuf);

    impl TestConfigDir {
        fn new() -> Self {
            use std::sync::atomic::{AtomicU64, Ordering};
            static NEXT: AtomicU64 = AtomicU64::new(0);
            let unique = NEXT.fetch_add(1, Ordering::Relaxed);
            let path = std::env::temp_dir().join(format!("slimevr-native-{}-{unique}", std::process::id()));
            fs::create_dir(&path).unwrap();
            Self(path)
        }

        fn session(&self) -> SlimeEngineSession {
            SlimeEngineSession::with_bridge(
                EngineBridge::detached(),
                Some("no host".into()),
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
            config_dir: directory.0.clone(), udp_tracker_port: 0, solarxr_ws_port: None,
            enable_desktop_ipc: false, enable_hid: false, auto_allow_unknown_udp: false,
            enable_oscquery: false,
        }).unwrap();
        let ingress = server.mint_ingress(slimevr_domain::TransportOrigin::HidV3);
        let session_id = ingress.open_session().unwrap();
        ingress.push_lifecycle(slimevr_domain::IngressEvent::DongleAttached {
            session: session_id,
            dongle: slimevr_domain::DongleId("rx1".into()),
            meta: DongleHardwareMeta {
                firmware: "1.0.0".into(), firmware_date_unix: Some(951_782_400),
                protocol_version: Some(3),
                model: Some("Fox".into()), manufacturer: Some("SlimeVR".into()),
            },
        }).unwrap();
        ingress.push_lifecycle(slimevr_domain::IngressEvent::TrackerRegistered {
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
                custom_board: None,
                intended_role: None,
                reliable_reference: false,
                has_mag: true,
            },
        }).unwrap();
        let mut session = SlimeEngineSession::with_bridge(
            EngineBridge::new(server.handle()), None, ConfigStore::new(&directory.0),
        );
        let deadline = Instant::now() + Duration::from_secs(1);
        loop {
            let metadata = session.get_device_metadata();
            if metadata["trackers"]["hid:0001020304050607"]["imu"] == "IMU_ICM45686" {
                assert_eq!(metadata["dongles"]["rx1"]["firmwareVersion"], "1.0.0");
                break;
            }
            assert!(Instant::now() < deadline, "unsaved hardware not published: {metadata}");
            std::thread::sleep(Duration::from_millis(2));
        }
        assert_eq!(session.get_engine_settings()["profiles"], json!({ "user":["default"], "settings":["default"] }));
        let update = session.set_engine_setting("smoothingStrength".into(), json!(0.75)).unwrap();
        assert_eq!(update["values"]["smoothingStrength"], json!(0.75));
        assert!(session.set_engine_setting("floorClip".into(), json!("yes")).is_err());
        for kind in ["settings", "user"] {
            let created = session.create_profile(kind.into(), "studio".into()).unwrap();
            assert_eq!(created["profiles"][kind], json!(["default", "studio"]));
            assert!(session.create_profile(kind.into(), "studio".into()).is_err());
            assert!(session.delete_profile(kind.into(), "default".into()).is_err());
            let deleted = session.delete_profile(kind.into(), "studio".into()).unwrap();
            assert_eq!(deleted["profiles"][kind], json!(["default"]));
        }
        assert_eq!(session.set_checklist_muted(7, true).unwrap()["mutedChecklist"], json!([7]));
        assert_eq!(session.set_checklist_muted(7, false).unwrap()["mutedChecklist"], json!([]));
        session.set_checklist_muted(15, true).unwrap();
        assert!(session.set_checklist_muted(0, true).is_err());
        session.allow_wifi_discovery(None, 5).unwrap();
        assert!(session.rename_tracker("missing".into(), Some("Bad".into())).is_err());
        session.rename_tracker("hid:0001020304050607".into(), Some("Foot".into())).unwrap();
        session.rename_tracker("hid:0001020304050607".into(), None).unwrap();
        assert_eq!(session.get_device_metadata()["trackers"]["hid:0001020304050607"]["customName"], JsonValue::Null);
        session.rename_tracker("hid:0001020304050607".into(), Some(" Foot ".into())).unwrap();
        session.rename_dongle("rx1".into(), Some("Desk".into())).unwrap();
        session.set_tracker_magnetometer("hid:0001020304050607".into(), false).unwrap();
        let metadata = session.get_device_metadata();
        assert_eq!(metadata["dongles"]["rx1"]["customName"], "Desk");
        assert_eq!(metadata["dongles"]["rx1"]["firmwareVersion"], "1.0.0");
        assert_eq!(metadata["dongles"]["rx1"]["firmwareDate"], "2000-02-29");
        assert_eq!(metadata["dongles"]["rx1"]["model"], "Fox");
        assert_eq!(metadata["dongles"]["rx1"]["manufacturer"], "SlimeVR");
        let tracker = &metadata["trackers"]["hid:0001020304050607"];
        assert_eq!(tracker["customName"], "Foot");
        assert_eq!(tracker["board"], "BOARD_GENERIC_NRF");
        assert_eq!(tracker["imu"], "IMU_ICM45686");
        assert_eq!(tracker["mcu"], "MCU_NRF52");
        assert_eq!(tracker["firmwareVersion"], "1.0.0");
        assert_eq!(tracker["firmwareDate"], "2026-11-27");
        assert_eq!(tracker["protocolVersion"], 3);
        assert_eq!(metadata["trackers"]["hid:0001020304050607"]["allowMag"], false);
        server.shutdown().unwrap();
        let restored = directory.session();
        let saved = restored.get_device_metadata();
        assert_eq!(saved["dongles"]["rx1"]["customName"], "Desk");
        assert_eq!(saved["trackers"]["hid:0001020304050607"]["customName"], "Foot");
        assert_eq!(saved["trackers"]["hid:0001020304050607"]["allowMag"], false);
        assert!(saved["trackers"]["hid:0001020304050607"]["board"].is_null());
        assert!(restored.allow_wifi_discovery(None, 5).is_err());
        assert_eq!(restored.get_engine_settings()["mutedChecklist"], json!([15]));
        assert_eq!(restored.get_engine_settings()["values"]["smoothingStrength"], json!(0.75));
    }

    #[test]
    fn preferences_round_trip_and_restore_ui_and_rate() {
        let directory = TestConfigDir::new();
        let mut session = directory.session();
        session.config.load().unwrap();
        assert!(session.config.load_ui_preferences().unwrap().is_none());
        session.set_theme_id("fox".into());
        session.set_preference("themeId".into(), json!("fox")).unwrap();
        session.set_locale("zh-Hans".into());
        session.set_preference("locale".into(), json!("zh_CN.UTF-8")).unwrap();
        session.set_fast_mode(true);
        session.set_preference("fastMode".into(), json!(true)).unwrap();
        for (key, value) in [
            ("font", json!("system")),
            ("uiScalePercent", json!(115)),
        ] {
            session.set_preference(key.to_owned(), value).unwrap();
        }
        let expected = json!({
            "themeId": "fox", "locale": "zh-Hans", "fastMode": true,
            "font": "system", "uiScalePercent": 115,
        });
        assert_eq!(session.get_preferences(), expected);
        let saved: JsonValue = serde_json::from_str(&fs::read_to_string(
            directory.0.join("ui_preferences.json"),
        ).unwrap()).unwrap();
        assert_eq!(saved, expected);

        let restored = directory.session();
        assert_eq!(restored.get_preferences(), expected);
        assert_eq!(restored.ui.locale, "zh-Hans");
        assert_eq!(restored.ui.theme_id, "fox");
        assert!(restored.ui.fast_mode);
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
            r#"{"themeId":null,"locale":"unknown","fastMode":1,"homeLayout":"table"}"#,
        )
        .unwrap();
        let mut session = directory.session();
        let previous = session.get_preferences();
        assert_eq!(previous, json!({
            "themeId": "slime", "locale": default_locale(), "fastMode": false,
            "homeLayout": "table",
        }));

        session.config = ConfigStore::new(directory.0.join("ui_preferences.json"));
        assert!(session.set_preference("fastMode".into(), json!(true)).is_err());
        assert_eq!(session.get_preferences(), previous);
        assert!(!session.ui.fast_mode);
        assert_eq!(session.overview.borrow().bridge.rate(), OverviewRate::Normal);
    }

    #[test]
    fn maps_platform_locale_names_to_bundled_catalogues() {
        let available = available_locales(&I18N_DIR);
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
            assert_eq!(supported_locale(requested, &available), expected, "{requested}");
        }
    }

    #[test]
    fn serializes_all_command_receipts() {
        assert_eq!(
            receipt_json(CommandReceipt::Applied { accepted_rev: Revision(8) }),
            json!({ "kind": "Applied", "acceptedRev": 8 }),
        );
        assert_eq!(
            receipt_json(CommandReceipt::Unchanged { current_rev: Revision(9) }),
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
}
