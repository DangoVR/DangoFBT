//! Device/tracker registries, WOM/timeout watchdogs, tracking checklist, and
//! opaque versioned profile persistence state (`global.json` v1, `settings` v2,
//! `user` v1, `devices.json` v2, one-time `vrconfig.yml` import).

#![forbid(unsafe_code)]

mod checklist;
mod codec;
mod config;
mod legacy;
pub mod legacy_import;
mod proportions;
mod registry;
mod routing;

pub use checklist::{
    ChecklistContext, ChecklistReport, ChecklistStatus, ChecklistStep, ChecklistVisibility,
    TrackingChecklist,
};
pub use config::{
    AutoBoneProportionPatch, ConfigError, ConfigStore, DevicesConfig, DongleConfig,
    ErrorReportingConfig, FALLBACK_DEADZONE_MAX_M, FALLBACK_DEADZONE_MIN_M,
    FALLBACK_INTERP_MIN_GAP_M, FALLBACK_INTERP_RANGE_MAX_M, FALLBACK_INTERP_RANGE_MIN_M,
    GlobalConfig, GloveConfig, JointAxesConfig, KeybindConfig, MacroProportions, MountingMethod,
    OscBridgeMode, OscBridgeSettings, SettingsProfile, TrackerActionConfig, TrackerActionEntry,
    TrackerActionMethod, TrackerConfig, UiSettingValue, UserProfile, atomic_replace,
    redact_recording_setting, validate_driver_fallback_range,
};
pub use legacy_import::{
    OfficialConfigBundle, OfficialConfigKind, OfficialImportError, OfficialImportSummary,
    parse_classic_vrconfig_yaml, parse_official_config_file, parse_official_json_file,
};
pub use proportions::{
    BodyProportionsFormat, BodyProportionsImport, export_body_proportions, parse_body_proportions,
};
pub use registry::{
    CalibrationState, DongleKey, DongleRegistry, HandSlotClass, OverviewBuilder,
    RestorePlacementOutcome, TrackerFacts, TrackerRegistry, TrackerTelemetryMut, UnknownTracker,
    hand_side_for_bone,
};
pub use routing::{
    DRIVER_SUPPORTED_BONES, OVERRIDABLE_BONES, RoutingCell, VMC_SUPPORTED_BONES,
    VRC_OSC_SUPPORTED_BONES, required_bones,
};

use std::sync::Arc;

use dangofbt_domain::{
    BONE_COUNT, Bone, BoneSpace, DongleHardwareMeta, DongleId, FusionBackend, FusionRestState,
    HardwareTrackerId, ImuModelKind, ProfileEpoch, Revision, Rotation, SensorSpace,
    TrackerCalibrationEvent, TrackerCalibrationKind, TrackerCalibrationOutcome,
    TrackerHardwareMeta, TrackerIdentity, TrackerKey, TrackerPowerPhase, TrackerRestDetail,
    TrackerRestState, TrackerStatus,
};

/// Opaque persistence bundle owned exclusively by `dangofbt-state` so on-disk document
/// splitting and selector-last commit ordering never leak into `dangofbt-engine`.
#[derive(Debug, Clone)]
pub struct PersistentSnapshot {
    revision: Revision,
    profiles: Arc<PersistentProfiles>,
}

#[derive(Debug, Clone)]
struct PersistentProfiles {
    global: GlobalConfig,
    settings: SettingsProfile,
    user: UserProfile,
    devices: DevicesConfig,
}

impl PersistentSnapshot {
    /// Creates a persistence bundle with the default profiles.
    pub fn new(revision: Revision) -> Self {
        Self::from_profiles(
            revision,
            GlobalConfig::default(),
            SettingsProfile::default(),
            UserProfile::default(),
            DevicesConfig::default(),
        )
    }

    /// Captures all state needed to save the current revision.
    pub fn from_profiles(
        revision: Revision,
        global: GlobalConfig,
        settings: SettingsProfile,
        user: UserProfile,
        devices: DevicesConfig,
    ) -> Self {
        Self {
            revision,
            profiles: Arc::new(PersistentProfiles {
                global,
                settings,
                user,
                devices,
            }),
        }
    }

    pub fn global(&self) -> &GlobalConfig {
        &self.profiles.global
    }

    pub fn settings(&self) -> &SettingsProfile {
        &self.profiles.settings
    }

    pub fn user(&self) -> &UserProfile {
        &self.profiles.user
    }

    pub fn devices(&self) -> &DevicesConfig {
        &self.profiles.devices
    }

    fn profiles_mut(&mut self) -> &mut PersistentProfiles {
        Arc::make_mut(&mut self.profiles)
    }

    #[inline]
    #[must_use]
    pub const fn revision(&self) -> Revision {
        self.revision
    }
}

/// Wire IMU type discriminant for `BMI160` (`dangofbt_protocol` / `IMUS` table 1-based index).
pub const IMU_TYPE_BMI160: u16 = 8;

/// Informational thermal/startup readiness state computed per tracker.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, bincode::Encode, bincode::Decode)]
pub enum TrackerWarmupState {
    #[default]
    Unknown,
    StartupHold {
        remaining_secs: u8,
    },
    ColdStart,
    WarmingUp {
        elapsed_mins: u16,
    },
    Stable,
}

/// Computed only in the overview. The registry in a recording checkpoint holds `None`.
#[derive(Debug, Clone, Copy, PartialEq, bincode::Encode, bincode::Decode)]
pub struct MountingProjection {
    pub position: Option<[f32; 3]>,
    /// Physical bearing of an active mount, or `None` until mounting is set.
    pub yaw_deg: Option<f32>,
    /// Bearing of a zero-yaw manual preset after the full reset.
    pub yaw_offset_deg: f32,
    pub sensor_to_bone: Option<Rotation<SensorSpace, BoneSpace>>,
}

#[derive(Debug, Clone)]
pub struct TrackerSummary {
    pub key: TrackerKey,
    pub row_revision: Revision,
    pub identity: TrackerIdentity,
    pub hardware: Option<Arc<TrackerHardwareMeta>>,
    /// Receiver currently serving this tracker, or its last receiver when disconnected.
    pub dongle_id: Option<DongleId>,
    pub assigned_bone: Option<Bone>,
    pub status: TrackerStatus,
    pub tps: u16,
    pub battery_pct: Option<f32>,
    pub battery_volts: Option<f32>,
    pub battery_runtime_us: Option<i64>,
    pub temp_c: Option<f32>,
    pub rssi_dbm: Option<i8>,
    pub ping_ms: Option<u16>,
    /// Intrinsic YXZ Euler angles in degrees, ordered as pitch (X), yaw (Y), roll (Z).
    pub rotation_deg: Option<[f32; 3]>,
    /// Uncalibrated intrinsic YXZ Euler angles in degrees, ordered as pitch (X), yaw (Y), roll (Z).
    pub raw_rotation_deg: Option<[f32; 3]>,
    /// Live quaternion `[x, y, z, w]` matching `rotation_deg` for 3D preview and motion glow.
    pub rotation_xyzw: Option<[f32; 4]>,
    /// Latest linear acceleration in sensor coordinates, in m/s².
    pub accel_mps2: Option<[f32; 3]>,
    /// Latest world-space tracker position in metres, when reported by a positional source.
    pub position_m: Option<[f32; 3]>,
    /// Latest raw magnetometer field vector in microtesla, when reported.
    pub mag_ut: Option<[f32; 3]>,
    /// Lost fraction of packets in the latest transport measurement (`0.0..=1.0`).
    pub packet_loss_pct: Option<f32>,
    /// Packets received in the latest packet-loss measurement window.
    pub packets_received: Option<u32>,
    /// Packets lost in the latest packet-loss measurement window.
    pub packets_lost: Option<u32>,
    /// Monotonic cumulative packets received across the tracker's session.
    pub total_packets_received: Option<u32>,
    /// Monotonic cumulative packets lost across the tracker's session.
    pub total_packets_lost: Option<u32>,
    pub continuous_calibration_yaw_deg: Option<f32>,
    /// Posterior heading uncertainty (1-sigma, degrees) from the 6-axis heading estimator.
    pub continuous_calibration_sigma_deg: Option<f32>,
    pub mounting: Option<MountingProjection>,
    pub mounting_orientation: Option<[f32; 4]>,
    pub mounting_reset_orientation: Option<[f32; 4]>,
    pub last_mounting_method: MountingMethod,
    pub bone_offset: Option<[f32; 3]>,
    pub mounting_fixed: bool,
    /// Diagnosed functional-axis mounting mismatch (degrees) from Laidig 5D joint identification.
    pub mounting_mismatch_deg: Option<f32>,
    /// Sustained stationary linear-acceleration residual (m/s²) indicating bad accelerometer calibration.
    pub accel_calibration_anomaly_mps2: Option<f32>,
    /// Whether Continuous Calibration is actively applying and this tracker is in its resting state.
    pub continuous_calibration_locked: bool,
    /// Observational yaw drift rate (deg/min) measured between resets, never driving correction.
    pub drift_rate_deg_per_min: Option<f32>,
    /// Population std-dev of recent observational drift samples (deg/min), once >= 2 samples exist.
    pub drift_stability_deg_per_min: Option<f32>,
    /// True when this offline tracker's torso/leg bone is kept alive via sibling fallback estimation.
    pub fallback_active: bool,
    /// Informational thermal stability / startup hold indicator (never blocks tracking).
    pub warmup_state: TrackerWarmupState,
    /// Latest firmware rest, fusion-rest, power, and calibration telemetry (SlimeNRF tracker events).
    pub firmware_state: TrackerFirmwareState,
}

// Preserves DANGO v3 recording checkpoint wire layout; transient `accel_calibration_anomaly_mps2`
// is recomputed live from raw IMU samples during replay.
impl bincode::Encode for TrackerSummary {
    fn encode<E: bincode::enc::Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), bincode::error::EncodeError> {
        self.key.encode(encoder)?;
        self.row_revision.encode(encoder)?;
        self.identity.encode(encoder)?;
        self.hardware.encode(encoder)?;
        self.dongle_id.encode(encoder)?;
        self.assigned_bone.encode(encoder)?;
        self.status.encode(encoder)?;
        self.tps.encode(encoder)?;
        self.battery_pct.encode(encoder)?;
        self.battery_volts.encode(encoder)?;
        self.battery_runtime_us.encode(encoder)?;
        self.temp_c.encode(encoder)?;
        self.rssi_dbm.encode(encoder)?;
        self.ping_ms.encode(encoder)?;
        self.rotation_deg.encode(encoder)?;
        self.raw_rotation_deg.encode(encoder)?;
        self.rotation_xyzw.encode(encoder)?;
        self.accel_mps2.encode(encoder)?;
        self.position_m.encode(encoder)?;
        self.mag_ut.encode(encoder)?;
        self.packet_loss_pct.encode(encoder)?;
        self.packets_received.encode(encoder)?;
        self.packets_lost.encode(encoder)?;
        self.total_packets_received.encode(encoder)?;
        self.total_packets_lost.encode(encoder)?;
        self.continuous_calibration_yaw_deg.encode(encoder)?;
        self.continuous_calibration_sigma_deg.encode(encoder)?;
        self.mounting.encode(encoder)?;
        self.mounting_orientation.encode(encoder)?;
        self.mounting_reset_orientation.encode(encoder)?;
        self.last_mounting_method.encode(encoder)?;
        self.bone_offset.encode(encoder)?;
        self.mounting_fixed.encode(encoder)?;
        self.mounting_mismatch_deg.encode(encoder)?;
        self.continuous_calibration_locked.encode(encoder)?;
        self.drift_rate_deg_per_min.encode(encoder)?;
        self.drift_stability_deg_per_min.encode(encoder)?;
        self.fallback_active.encode(encoder)?;
        self.warmup_state.encode(encoder)?;
        self.firmware_state.encode(encoder)
    }
}

impl<C> bincode::Decode<C> for TrackerSummary {
    fn decode<D: bincode::de::Decoder<Context = C>>(
        decoder: &mut D,
    ) -> Result<Self, bincode::error::DecodeError> {
        Ok(Self {
            key: bincode::Decode::decode(decoder)?,
            row_revision: bincode::Decode::decode(decoder)?,
            identity: bincode::Decode::decode(decoder)?,
            hardware: bincode::Decode::decode(decoder)?,
            dongle_id: bincode::Decode::decode(decoder)?,
            assigned_bone: bincode::Decode::decode(decoder)?,
            status: bincode::Decode::decode(decoder)?,
            tps: bincode::Decode::decode(decoder)?,
            battery_pct: bincode::Decode::decode(decoder)?,
            battery_volts: bincode::Decode::decode(decoder)?,
            battery_runtime_us: bincode::Decode::decode(decoder)?,
            temp_c: bincode::Decode::decode(decoder)?,
            rssi_dbm: bincode::Decode::decode(decoder)?,
            ping_ms: bincode::Decode::decode(decoder)?,
            rotation_deg: bincode::Decode::decode(decoder)?,
            raw_rotation_deg: bincode::Decode::decode(decoder)?,
            rotation_xyzw: bincode::Decode::decode(decoder)?,
            accel_mps2: bincode::Decode::decode(decoder)?,
            position_m: bincode::Decode::decode(decoder)?,
            mag_ut: bincode::Decode::decode(decoder)?,
            packet_loss_pct: bincode::Decode::decode(decoder)?,
            packets_received: bincode::Decode::decode(decoder)?,
            packets_lost: bincode::Decode::decode(decoder)?,
            total_packets_received: bincode::Decode::decode(decoder)?,
            total_packets_lost: bincode::Decode::decode(decoder)?,
            continuous_calibration_yaw_deg: bincode::Decode::decode(decoder)?,
            continuous_calibration_sigma_deg: bincode::Decode::decode(decoder)?,
            mounting: bincode::Decode::decode(decoder)?,
            mounting_orientation: bincode::Decode::decode(decoder)?,
            mounting_reset_orientation: bincode::Decode::decode(decoder)?,
            last_mounting_method: bincode::Decode::decode(decoder)?,
            bone_offset: bincode::Decode::decode(decoder)?,
            mounting_fixed: bincode::Decode::decode(decoder)?,
            mounting_mismatch_deg: bincode::Decode::decode(decoder)?,
            accel_calibration_anomaly_mps2: None,
            continuous_calibration_locked: bincode::Decode::decode(decoder)?,
            drift_rate_deg_per_min: bincode::Decode::decode(decoder)?,
            drift_stability_deg_per_min: bincode::Decode::decode(decoder)?,
            fallback_active: bincode::Decode::decode(decoder)?,
            warmup_state: bincode::Decode::decode(decoder)?,
            firmware_state: bincode::Decode::decode(decoder)?,
        })
    }
}

bincode::impl_borrow_decode!(TrackerSummary);

impl TrackerSummary {
    #[must_use]
    pub fn mounting_yaw_deg(&self) -> Option<f32> {
        self.mounting?.yaw_deg
    }

    #[must_use]
    pub fn model_kind(&self) -> ImuModelKind {
        match &self.identity {
            TrackerIdentity::Persistent(
                HardwareTrackerId::HidRadio { .. } | HardwareTrackerId::HidRadioV3 { .. },
            ) => ImuModelKind::Hid,
            TrackerIdentity::Persistent(HardwareTrackerId::Udp { .. })
                if self.hardware.as_ref().is_some_and(|hw| {
                    // SolarXR SLIMEVR_LEGACY, DEV, SLIMEVR and V1_2 on ESP8266/32/C3.
                    matches!(hw.board_type, 1 | 2 | 9 | 22) && matches!(hw.mcu_type, 1 | 2 | 6)
                }) =>
            {
                ImuModelKind::Wifi
            }
            _ => ImuModelKind::Generic,
        }
    }
}

/// Snapshot of the latest on-tracker calibration operation reported via firmware tracker events.
#[derive(Debug, Clone, Copy, PartialEq, Eq, bincode::Encode, bincode::Decode)]
pub struct TrackerCalibrationSummary {
    pub kind: TrackerCalibrationKind,
    pub auto_origin: bool,
    pub event: TrackerCalibrationEvent,
    pub outcome: TrackerCalibrationOutcome,
    pub operation_id: u16,
    pub phase: u8,
    pub detail: u8,
}

impl TrackerCalibrationSummary {
    #[must_use]
    pub const fn is_active(self) -> bool {
        matches!(
            self.event,
            TrackerCalibrationEvent::Accepted
                | TrackerCalibrationEvent::Begin
                | TrackerCalibrationEvent::Step
        )
    }
}

/// Latest firmware-reported lifecycle, rest, and calibration states for a tracker.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, bincode::Encode, bincode::Decode)]
pub struct TrackerFirmwareState {
    pub tracker_rest: Option<(TrackerRestState, TrackerRestDetail)>,
    pub fusion_rest: Option<(FusionRestState, FusionBackend)>,
    pub power_phase: Option<TrackerPowerPhase>,
    pub calibration: Option<TrackerCalibrationSummary>,
}

impl TrackerFirmwareState {
    #[must_use]
    pub const fn is_empty(self) -> bool {
        self.tracker_rest.is_none()
            && self.fusion_rest.is_none()
            && self.power_phase.is_none()
            && self.calibration.is_none()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, bincode::Encode, bincode::Decode)]
pub struct DongleSummary {
    pub id: DongleId,
    pub hardware: Arc<DongleHardwareMeta>,
    pub connected: bool,
    pub paired_count: u16,
}

/// Authoritative reset completion class emitted to UI feedback consumers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, bincode::Encode, bincode::Decode)]
pub enum ResetFeedbackKind {
    Full,
    Yaw,
    Mounting,
}

/// Monotonic reset-completion cue recorded when an engine reset succeeds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, bincode::Encode, bincode::Decode)]
pub struct ResetFeedbackEvent {
    pub seq: u64,
    pub kind: ResetFeedbackKind,
}

/// Coalesced low-rate snapshot projected at 10 Hz (or 90 Hz fast-mode) for NSH TSX UI & SolarXR feeds.
#[derive(Debug, Clone)]
pub struct OverviewSnapshot {
    pub accepted_revision: Revision,
    pub applied_revision: Revision,
    pub durable_revision: Revision,
    pub profile_epoch: ProfileEpoch,
    pub active_settings_profile: Box<str>,
    pub active_user_profile: Box<str>,
    pub tracking_paused: bool,
    pub continuous_calibration_bypassed: bool,
    pub trackers: Box<[TrackerSummary]>,
    pub dongles: Box<[DongleSummary]>,
    pub checklist_bits: u32,
    pub checklist_checking: bool,
    pub last_reset: Option<ResetFeedbackEvent>,
}

/// Reliable topology snapshot consumed by external bridges (SteamVR driver, VRChat OSC, VMC)
/// so slow consumers resynchronize cleanly instead of missing disconnect+reconnect pairs.
#[derive(Debug, Clone, bincode::Encode, bincode::Decode)]
pub struct BridgeTopology {
    pub topology_revision: Revision,
    /// Per-bone `dangofbt_domain::RoutingOutput` bits. The driver bit on Head also
    /// identifies the driver's active head reference; Head is not a virtual driver tracker.
    pub active_routes: [u8; BONE_COUNT],
    pub driver_trackers: Box<[(TrackerKey, Option<Bone>, TrackerStatus)]>,
}

#[cfg(test)]
mod summary_codec_tests {
    use super::*;
    use dangofbt_domain::ActiveStatus;
    use std::num::NonZeroU64;

    #[test]
    fn tracker_summary_bincode_round_trip_omits_transient_accel_anomaly() {
        let summary = TrackerSummary {
            key: TrackerKey {
                slot: 3,
                generation: NonZeroU64::new(2).unwrap(),
            },
            row_revision: Revision(9),
            identity: TrackerIdentity::Persistent(HardwareTrackerId::HidRadio {
                wireless_addr: [0, 1, 2, 3, 4, 5],
            }),
            hardware: None,
            dongle_id: None,
            assigned_bone: Some(Bone::Hip),
            status: TrackerStatus::Active(ActiveStatus::Ok),
            tps: 100,
            battery_pct: Some(0.85),
            battery_volts: Some(4.05),
            battery_runtime_us: Some(123_456),
            temp_c: Some(31.5),
            rssi_dbm: Some(-42),
            ping_ms: Some(4),
            rotation_deg: Some([1.0, 2.0, 3.0]),
            raw_rotation_deg: Some([4.0, 5.0, 6.0]),
            rotation_xyzw: Some([0.0, 0.0, 0.0, 1.0]),
            accel_mps2: Some([0.1, 0.2, 0.3]),
            position_m: None,
            mag_ut: None,
            packet_loss_pct: Some(0.5),
            packets_received: Some(500),
            packets_lost: Some(2),
            total_packets_received: Some(1000),
            total_packets_lost: Some(4),
            continuous_calibration_yaw_deg: Some(1.5),
            continuous_calibration_sigma_deg: Some(0.8),
            mounting: None,
            mounting_orientation: None,
            mounting_reset_orientation: None,
            last_mounting_method: MountingMethod::Step,
            bone_offset: None,
            mounting_fixed: true,
            mounting_mismatch_deg: Some(6.5),
            accel_calibration_anomaly_mps2: Some(1.73),
            continuous_calibration_locked: true,
            drift_rate_deg_per_min: Some(0.4),
            drift_stability_deg_per_min: Some(0.2),
            fallback_active: false,
            warmup_state: TrackerWarmupState::Stable,
            firmware_state: TrackerFirmwareState::default(),
        };
        let config = bincode::config::standard();
        let bytes = bincode::encode_to_vec(&summary, config).unwrap();
        let (decoded, len): (TrackerSummary, usize) =
            bincode::decode_from_slice(&bytes, config).unwrap();
        assert_eq!(len, bytes.len());
        assert_eq!(decoded.key, summary.key);
        assert_eq!(decoded.assigned_bone, summary.assigned_bone);
        assert_eq!(decoded.mounting_mismatch_deg, Some(6.5));
        assert_eq!(decoded.accel_calibration_anomaly_mps2, None);
        assert_eq!(decoded.warmup_state, TrackerWarmupState::Stable);
        assert_eq!(decoded.total_packets_received, Some(1000));
    }
}
