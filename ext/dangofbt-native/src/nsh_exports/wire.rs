use std::num::NonZeroU64;
use std::path::PathBuf;

use dangofbt_domain::{
    ActiveStatus, BindingOffset, Bone, Command, CommandReceipt, EphemeralOrigin, GAME_OFFSET_BONES,
    GameOffsets, GlovePhase, HardwareTrackerId, Metres, ProfileEpoch, ResetKind, TrackerIdentity,
    TrackerKey, TrackerStatus,
};
use dangofbt_state::{
    DongleSummary, ResetFeedbackEvent, ResetFeedbackKind, TrackerSummary, TrackerWarmupState,
};
use nsh_core::JsonValue;
use serde::{Deserialize, Serialize, Serializer};
use serde_json::json;

use crate::engine_bridge::OverviewDelta;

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
pub(crate) struct WireBone(#[serde(with = "BoneDef")] pub(crate) Bone);

pub(crate) fn game_points_cm<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<[BindingOffset; GAME_OFFSET_BONES.len()], D::Error> {
    #[derive(Deserialize)]
    struct OffsetCm {
        up: f32,
        forward: f32,
    }
    let points = <[OffsetCm; GAME_OFFSET_BONES.len()]>::deserialize(deserializer)?;
    let limit = GameOffsets::LIMIT_CM;
    if points
        .iter()
        .any(|p| p.up.abs() > limit || p.forward.abs() > limit)
    {
        return Err(serde::de::Error::custom("invalid game point offset"));
    }
    Ok(points.map(|point| BindingOffset {
        up: Metres(point.up / 100.0),
        forward: Metres(point.forward / 100.0),
    }))
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "TrackerKey")]
struct TrackerKeyDef {
    slot: u32,
    generation: NonZeroU64,
}

#[derive(Serialize, Deserialize)]
#[serde(transparent)]
pub(super) struct WireTrackerKey(#[serde(with = "TrackerKeyDef")] pub(super) TrackerKey);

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
#[serde(remote = "GlovePhase", rename_all = "lowercase")]
enum GlovePhaseDef {
    Open,
    Fist,
    Clear,
}

#[derive(Deserialize)]
#[serde(tag = "kind")]
enum WireCommand {
    CalibrateGlove {
        #[serde(with = "GlovePhaseDef")]
        phase: GlovePhase,
        epoch: u64,
    },
    Reset {
        reset: WireReset,
    },
    AssignTracker {
        tracker: WireTrackerKey,
        epoch: u64,
        #[serde(deserialize_with = "Deserialize::deserialize")]
        bone: Option<WireBone>,
    },
    SwapTrackerAssignments {
        tracker: WireTrackerKey,
        bone: WireBone,
        other: WireTrackerKey,
        #[serde(rename = "otherBone")]
        other_bone: WireBone,
        epoch: u64,
    },
    SetStepSwap {
        #[serde(rename = "attemptId")]
        attempt_id: u64,
        enabled: bool,
    },
    UndoStepSwap {
        #[serde(rename = "attemptId")]
        attempt_id: u64,
    },
    SetManualMounting {
        tracker: WireTrackerKey,
        epoch: u64,
        fixed: bool,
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
    ResetTrackerAssignments {
        epoch: u64,
    },
}

pub(super) fn parse_command(value: JsonValue) -> Result<Command, String> {
    let command: WireCommand = serde_json::from_value(value)
        .map_err(|error| format!("invalid engine command: {error}"))?;
    Ok(match command {
        WireCommand::Reset { reset } => Command::Reset(reset.into()),
        WireCommand::CalibrateGlove { phase, epoch } => Command::CalibrateGlove {
            phase,
            epoch: ProfileEpoch(epoch),
        },
        WireCommand::AssignTracker {
            tracker,
            epoch,
            bone,
        } => Command::AssignTracker {
            tracker: tracker.0,
            epoch: ProfileEpoch(epoch),
            bone: bone.map(|bone| bone.0),
        },
        WireCommand::SwapTrackerAssignments {
            tracker,
            bone,
            other,
            other_bone,
            epoch,
        } => Command::SwapTrackerAssignments {
            tracker: tracker.0,
            bone: bone.0,
            other: other.0,
            other_bone: other_bone.0,
            epoch: ProfileEpoch(epoch),
        },
        WireCommand::SetStepSwap {
            attempt_id,
            enabled,
        } => Command::SetStepSwap {
            attempt_id,
            enabled,
        },
        WireCommand::UndoStepSwap { attempt_id } => Command::UndoStepSwap { attempt_id },
        WireCommand::SetManualMounting {
            tracker,
            epoch,
            fixed,
            rotation_xyzw,
        } => Command::ManualMountingAtEpoch {
            tracker: tracker.0,
            epoch: ProfileEpoch(epoch),
            fixed,
            mounting: dangofbt_domain::Rotation::try_from_xyzw(rotation_xyzw)
                .map_err(|err| err.to_string())?,
        },
        WireCommand::SetPauseTracking { paused } => Command::SetPauseTracking(paused),
        WireCommand::SwitchSettingsProfile { profile } => Command::SwitchSettingsProfile(profile),
        WireCommand::SwitchUserProfile { profile } => Command::SwitchUserProfile(profile),
        WireCommand::StartBvhRecording { path } => Command::StartBvhRecording { path },
        WireCommand::StopBvhRecording => Command::StopBvhRecording,
        WireCommand::StartHeightCalibration => Command::StartEyeMeasurement,
        WireCommand::RecenterMocap => Command::RecenterMocap,
        WireCommand::SetTapSetupMode { enabled } => Command::SetTapSetupMode(enabled),
        WireCommand::ResetTrackerAssignments { epoch } => Command::ResetTrackerAssignments {
            epoch: ProfileEpoch(epoch),
        },
    })
}

pub(super) fn receipt_json(receipt: CommandReceipt) -> JsonValue {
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
pub(super) enum WireHardwareId<'a> {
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
    External {
        scheme: &'a str,
        id: &'a str,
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
            HardwareTrackerId::External { scheme, id } => Self::External { scheme, id },
        }
    }
}

#[derive(Serialize)]
#[serde(tag = "kind", rename_all_fields = "camelCase")]
pub(super) enum WireIdentity<'a> {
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
pub(super) enum WireStatus {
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
    continuous_calibration_yaw_deg: Option<f32>,
    continuous_calibration_sigma_deg: Option<f32>,
    mounting_yaw_deg: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    mounting_yaw_offset_deg: Option<f32>,
    mounting_fixed: bool,
    mounting_mismatch_deg: Option<f32>,
    continuous_calibration_locked: bool,
    warmup_state: WireWarmupState,
    #[serde(skip_serializing_if = "Option::is_none")]
    firmware_state: Option<WireTrackerFirmwareState>,
    drift_rate_deg_per_min: Option<f32>,
    drift_stability_deg_per_min: Option<f32>,
    fallback_active: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct WireTrackerRestState {
    state: &'static str,
    detail: &'static str,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct WireFusionRestState {
    state: &'static str,
    backend: &'static str,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct WireTrackerCalibrationState {
    kind: &'static str,
    auto_origin: bool,
    event: &'static str,
    outcome: &'static str,
    operation_id: u16,
    phase: u8,
    detail: u8,
    active: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct WireTrackerFirmwareState {
    #[serde(skip_serializing_if = "Option::is_none")]
    tracker_rest: Option<WireTrackerRestState>,
    #[serde(skip_serializing_if = "Option::is_none")]
    fusion_rest: Option<WireFusionRestState>,
    #[serde(skip_serializing_if = "Option::is_none")]
    power_phase: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    calibration: Option<WireTrackerCalibrationState>,
}

impl WireTrackerFirmwareState {
    fn from_state(fw: dangofbt_state::TrackerFirmwareState) -> Option<Self> {
        use dangofbt_domain::{
            FusionBackend, FusionRestState, TrackerCalibrationEvent, TrackerCalibrationKind,
            TrackerCalibrationOutcome, TrackerPowerPhase, TrackerRestDetail, TrackerRestState,
        };
        if fw.is_empty() {
            return None;
        }
        Some(Self {
            tracker_rest: fw.tracker_rest.map(|(state, detail)| WireTrackerRestState {
                state: match state {
                    TrackerRestState::NotRest => "not_rest",
                    TrackerRestState::Rest => "rest",
                    TrackerRestState::Unknown => "unknown",
                },
                detail: match detail {
                    TrackerRestDetail::Observed => "observed",
                    TrackerRestDetail::Reset => "reset",
                    TrackerRestDetail::Suspended => "suspended",
                    TrackerRestDetail::NoFreshFrame => "no_fresh_frame",
                    TrackerRestDetail::Initializing => "initializing",
                },
            }),
            fusion_rest: fw.fusion_rest.map(|(state, backend)| WireFusionRestState {
                state: match state {
                    FusionRestState::NotRestDetected => "not_rest_detected",
                    FusionRestState::RestDetected => "rest_detected",
                    FusionRestState::Unknown => "unknown",
                    FusionRestState::Unavailable => "unavailable",
                },
                backend: match backend {
                    FusionBackend::Unknown => "unknown",
                    FusionBackend::Vqf => "vqf",
                    FusionBackend::Eqf => "eqf",
                },
            }),
            power_phase: fw.power_phase.map(|phase| match phase {
                TrackerPowerPhase::WillWom { forced: true } => "will_wom_forced",
                TrackerPowerPhase::WillWom { forced: false } => "will_wom",
                TrackerPowerPhase::WillShutdown => "will_shutdown",
                TrackerPowerPhase::Boot => "boot",
                TrackerPowerPhase::Wake => "wake",
                TrackerPowerPhase::WillReboot => "will_reboot",
                TrackerPowerPhase::WomCancelled { .. } => "wom_cancelled",
                TrackerPowerPhase::WatchdogReset => "watchdog_reset",
            }),
            calibration: fw.calibration.map(|cal| WireTrackerCalibrationState {
                kind: match cal.kind {
                    TrackerCalibrationKind::ImuZro => "imu_zro",
                    TrackerCalibrationKind::AccelPoses => "accel_poses",
                    TrackerCalibrationKind::MagManual => "mag_manual",
                    TrackerCalibrationKind::MagOnline => "mag_online",
                    TrackerCalibrationKind::GyroSens => "gyro_sens",
                    TrackerCalibrationKind::TcalBoot => "tcal_boot",
                    TrackerCalibrationKind::TcalRuntime => "tcal_runtime",
                },
                auto_origin: cal.auto_origin,
                event: match cal.event {
                    TrackerCalibrationEvent::Accepted => "accepted",
                    TrackerCalibrationEvent::Begin => "begin",
                    TrackerCalibrationEvent::Step => "step",
                    TrackerCalibrationEvent::End => "end",
                    TrackerCalibrationEvent::Rejected => "rejected",
                },
                outcome: match cal.outcome {
                    TrackerCalibrationOutcome::None => "none",
                    TrackerCalibrationOutcome::Success => "success",
                    TrackerCalibrationOutcome::Failed => "failed",
                    TrackerCalibrationOutcome::Cancelled => "cancelled",
                    TrackerCalibrationOutcome::Skipped => "skipped",
                    TrackerCalibrationOutcome::Unknown => "unknown",
                },
                operation_id: cal.operation_id,
                phase: cal.phase,
                detail: cal.detail,
                active: cal.is_active(),
            }),
        })
    }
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
            continuous_calibration_yaw_deg: row.continuous_calibration_yaw_deg,
            continuous_calibration_sigma_deg: row.continuous_calibration_sigma_deg,
            mounting_yaw_deg: row.mounting_yaw_deg(),
            mounting_yaw_offset_deg: row.mounting.map(|m| m.yaw_offset_deg).filter(|&v| v != 0.0),
            mounting_fixed: row.mounting_fixed,
            mounting_mismatch_deg: row.mounting_mismatch_deg,
            continuous_calibration_locked: row.continuous_calibration_locked,
            warmup_state: row.warmup_state.into(),
            firmware_state: WireTrackerFirmwareState::from_state(row.firmware_state),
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
    #[serde(skip_serializing_if = "Option::is_none")]
    continuous_calibration_bypassed: Option<bool>,
    #[serde(serialize_with = "serialize_tracker_rows")]
    updated_trackers: &'delta [&'snapshot TrackerSummary],
    #[serde(serialize_with = "serialize_tracker_keys")]
    removed_trackers: &'delta [TrackerKey],
    dongles: Option<WireDongles<'snapshot>>,
    checklist_bits: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    checklist_checking: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    last_reset: Option<WireResetFeedback>,
}

pub(super) fn overview_json(delta: &OverviewDelta<'_>) -> JsonValue {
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
        continuous_calibration_bypassed: delta.continuous_calibration_bypassed,
        updated_trackers: &delta.updated_trackers,
        removed_trackers: &delta.removed_trackers,
        dongles: delta.dongles.map(WireDongles),
        checklist_bits: delta.checklist_bits,
        checklist_checking: delta.checklist_checking,
        last_reset: delta.last_reset.map(WireResetFeedback::from),
    })
    .expect("the overview wire format contains only JSON values")
}

pub(super) fn wire_object<const N: usize>(fields: [(&str, JsonValue); N]) -> JsonValue {
    JsonValue::Object(
        fields
            .into_iter()
            .map(|(key, value)| (key.to_owned(), value))
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn external_hardware_id_serializes_with_pascal_case_tag() {
        let identity = TrackerIdentity::Persistent(HardwareTrackerId::External {
            scheme: "ble".into(),
            id: "AA:BB:CC:DD:EE:FF".into(),
        });
        let encoded = serde_json::to_value(WireIdentity::from(&identity))
            .expect("WireIdentity serializes to JSON");
        assert_eq!(
            encoded,
            json!({
                "kind": "Persistent",
                "hardwareId": {
                    "kind": "External",
                    "scheme": "ble",
                    "id": "AA:BB:CC:DD:EE:FF",
                }
            })
        );
    }
}
