//! Deterministic sans-I/O `TrackingCore` state machine and replay journal.

#![forbid(unsafe_code)]

mod admission;
mod coalescer;
mod pose_pool;
mod replay;
mod topology;
#[path = "core.rs"]
mod tracking;
mod world;

#[cfg(test)]
mod tests;

pub use admission::{Admission, AdmissionFull, AdmissionRing};
pub use coalescer::{OverviewCadence, OverviewCoalescer, OverviewDelta, OverviewHeader};
pub use dangofbt_solver::{
    AutoBoneAppliedValues, AutoBoneAvailability, AutoBoneBoneEstimate, AutoBoneFailure,
    AutoBoneOptions, AutoBoneProgress, AutoBoneReadiness, AutoBoneRecording,
    AutoBoneRecordingSubPhase, AutoBoneResult, BoneSupport,
};
pub use pose_pool::{PosePin, PosePool, PoseReader};
pub use replay::{ReplayBatch, ReplayJournal, ReplayRunner};
pub use topology::{BridgeTopologyLog, TopologyCursor, TopologyRead};
pub use tracking::TrackingCore;
pub use world::{
    SESSION_HANDOFF_CONNECT_WINDOW, SESSION_HANDOFF_TTL_MS, SESSION_HANDOFF_VERSION,
    SessionHandoff, SessionHandoffTracker, StepEvent, StepGap, StepRecording, TrackerRadioSnapshot,
};

use std::collections::BTreeMap;
use std::num::NonZeroU64;
use std::path::PathBuf;
use std::time::Duration;

use dangofbt_domain::{
    CaptureTime, Command, CommandError, CommandReceipt, FallbackFrameMeta, IngressEvent, JobId,
    MonoTime, PoseFrame, ProfileEpoch, Revision, Stamp, TrackerKey,
};
use dangofbt_state::{
    BridgeTopology, ChecklistStep, DevicesConfig, GlobalConfig, PersistentSnapshot,
    SettingsProfile, UserProfile,
};

/// Bit in `checklist_bits` / `ChecklistSnapshot` representing desktop `STEAMVR_DISCONNECTED`.
pub const CHECKLIST_STEAMVR_DISCONNECTED_BIT: u32 = 1 << 12;
/// Bit in `checklist_bits` / `ChecklistSnapshot` representing desktop `STANDABLE_INSTALLED`.
pub const CHECKLIST_STANDABLE_INSTALLED_BIT: u32 = 1 << 13;
/// Desktop-only warning for concurrent SteamVR and OSC tracker outputs.
pub const CHECKLIST_STEAMVR_OSC_TRACKERS_BIT: u32 = 1 << 14;

/// Host-evaluated OS and external-bridge facts consumed by the tracking checklist.
#[derive(Debug, Clone, PartialEq, Eq, bincode::Encode, bincode::Decode)]
pub struct HostChecklistFacts {
    /// Connected public network adapter names (`None` when network profile inspection is unsupported).
    pub public_networks: Option<Box<[Option<Box<str>>]>>,
    /// Evaluated VRChat IK config validity (`None` when VRChat config is absent or unsupported).
    pub vrchat_settings_valid: Option<bool>,
    /// True when VRChat is connected over OSC/OSCQuery without sending head/wrist pose data.
    pub osc_tracking_disabled_in_vrchat: bool,
    /// True when desktop SteamVR/Standable checklist evaluation is supported on this host.
    pub desktop_steamvr_supported: bool,
    pub steamvr_driver_installed: bool,
    pub steamvr_driver_blocked: bool,
    pub steamvr_driver_enabled_in_steamvr: bool,
    pub standable_installed: bool,
}

impl Default for HostChecklistFacts {
    fn default() -> Self {
        Self {
            public_networks: None,
            vrchat_settings_valid: None,
            osc_tracking_disabled_in_vrchat: false,
            desktop_steamvr_supported: false,
            steamvr_driver_installed: true,
            steamvr_driver_blocked: false,
            steamvr_driver_enabled_in_steamvr: true,
            standable_installed: false,
        }
    }
}

/// Rich checklist evaluation details projected alongside [`dangofbt_state::OverviewSnapshot`].
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ChecklistSnapshot {
    /// Enabled steps: bits 0..=11 are `ChecklistStep::ALL`, 12..=14 are desktop checks.
    pub enabled_bits: u32,
    /// Bitmask of pending (`enabled && !valid && !muted`) steps across bits 0..=14.
    pub pending_bits: u32,
    /// Connected public network adapter names when `NetworkProfilePublic` is invalid.
    pub public_adapters: Box<[Box<str>]>,
    /// Per-step affected tracker keys for steps with non-empty `affected_trackers`.
    pub affected_trackers: Box<[(ChecklistStep, Box<[TrackerKey]>)]>,
    pub steamvr_driver_connected: bool,
    pub steamvr_driver_installed: bool,
    pub steamvr_driver_blocked: bool,
    pub steamvr_driver_enabled_in_steamvr: bool,
    pub standable_installed: bool,
}

pub const ACTIVE_TICK: Duration = Duration::from_millis(2); // 500 Hz
pub const IDLE_TICK: Duration = Duration::from_millis(100); // 10 Hz
pub const MAX_CONNECTION_EVENTS: usize = 64;

#[derive(Debug, Clone, Copy, PartialEq, Eq, bincode::Encode, bincode::Decode)]
pub enum ConnectionEventReason {
    Disconnected,
    TimedOut,
    Error,
    Occluded,
    Frozen,
    Reconnected,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TrackerConnectionHealth {
    pub key: TrackerKey,
    pub is_frozen: bool,
    pub drop_count: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConnectionEventSnapshot {
    pub seq: u64,
    pub at: MonoTime,
    pub key: TrackerKey,
    pub tracker_name: Box<str>,
    pub reason: ConnectionEventReason,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ConnectionHealthSnapshot {
    pub revision: u64,
    pub session_started_at: MonoTime,
    pub tracker_health: Box<[TrackerConnectionHealth]>,
    pub events: Box<[ConnectionEventSnapshot]>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AutoBonePhase {
    #[default]
    Idle,
    Recording,
    Processing,
    Ready,
    Failed,
}

#[derive(Debug, Clone, PartialEq, bincode::Encode, bincode::Decode)]
pub struct AutoBoneRecordingProgressSnapshot {
    pub sub_phase: AutoBoneRecordingSubPhase,
    pub elapsed_secs: f32,
    pub total_secs: f32,
    pub progress_ratio: f32,
    pub hmd_excursion_m: f32,
    pub knee_excursion_deg: f32,
    pub torso_pitch_excursion_deg: f32,
    pub can_finish_early: bool,
    pub usable_frames: usize,
    pub preserve_user_height: bool,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct AutoBoneStatusSnapshot {
    pub availability: AutoBoneAvailability,
    pub phase: AutoBonePhase,
    pub readiness: AutoBoneReadiness,
    pub job_id: Option<JobId>,
    pub epoch: Option<ProfileEpoch>,
    pub recording: Option<AutoBoneRecordingProgressSnapshot>,
    pub processing: Option<AutoBoneProgress>,
    pub result: Option<AutoBoneResult>,
    pub failure: Option<AutoBoneFailure>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, bincode::Encode, bincode::Decode)]
pub enum StepSwapStatus {
    Suggested,
    Armed,
    Swapped,
}

/// Calibration jobs and routing inputs at one point on the engine timeline.
#[derive(Debug, Clone, PartialEq)]
pub struct CalibrationStatusSnapshot {
    pub measurement_paused: bool,
    pub mounting_available: bool,
    pub arm_from_controllers_available: bool,
    pub height_status: dangofbt_solver::HeightCalibrationStatus,
    pub height_result_metres: Option<f32>,
    pub step_mounting_lifecycle: dangofbt_solver::ResetLifecycle,
    pub step_mounting_status: dangofbt_solver::StepMountingStatus,
    pub step_progress: dangofbt_solver::StepProgress,
    pub step_applied_yaw_deg: [Option<f32>; dangofbt_domain::BONE_COUNT],
    pub step_attempt_id: u64,
    pub step_swap: Option<StepSwapStatus>,
    pub step_mounting_needs_full: bool,
    pub step_has_positional_head: bool,
    pub step_has_trackers: bool,
    pub driver_connected: bool,
    /// Active, assigned UDP/HID trackers, indexed by `Bone::index()`.
    pub tracked_physical_bones: u64,
    /// Physical and fallback bones eligible for automatic routing, frozen during tracking pause.
    pub routing_bones: u64,
    /// Monotonic tap/button setup-mode event `(seq, tracker_key)`.
    pub last_tap_setup: Option<(u64, dangofbt_domain::TrackerKey)>,
    pub autobone: AutoBoneStatusSnapshot,
}

/// Sorted, deduplicated settings and user profile names known to the engine.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ProfileCatalog {
    pub settings: Vec<String>,
    pub user: Vec<String>,
}

/// Full imported configuration bundle applied atomically to the live engine world.
#[derive(Debug, Clone, bincode::Encode, bincode::Decode)]
pub struct ImportedConfigPayload {
    pub global: GlobalConfig,
    pub active_settings: SettingsProfile,
    pub active_user: UserProfile,
    pub devices: DevicesConfig,
    pub extra_settings_profiles: BTreeMap<String, SettingsProfile>,
    pub extra_user_profiles: BTreeMap<String, UserProfile>,
    /// When `true`, replaces the entire in-memory inactive profile catalog (backup restore).
    /// When `false`, merges `extra_*_profiles` while preserving unrelated live profiles.
    pub replace_catalog: bool,
}

/// Typed profile catalog mutation sent from the engine to the host config store.
#[derive(Debug, Clone)]
pub enum ProfileEditOp {
    CreateSettings(Box<str>),
    CreateUser(Box<str>),
    DeleteSettings(Box<str>),
    DeleteUser(Box<str>),
    DuplicateSettings {
        name: Box<str>,
        profile: Box<SettingsProfile>,
    },
    DuplicateUser {
        name: Box<str>,
        profile: Box<UserProfile>,
    },
    RenameSettings {
        old_name: Box<str>,
        new_name: Box<str>,
        active_global: Option<GlobalConfig>,
        active_profile: Option<Box<SettingsProfile>>,
    },
    RenameUser {
        old_name: Box<str>,
        new_name: Box<str>,
        active_global: Option<GlobalConfig>,
        active_profile: Option<Box<UserProfile>>,
    },
}

/// Inputs admitted to the engine's single ordered world timeline.
#[derive(Debug, Clone, bincode::Encode, bincode::Decode)]
pub enum WorldInput {
    Ingress(IngressEvent),
    Command {
        ticket_id: NonZeroU64,
        command: Command,
    },
    ImportConfig {
        ticket_id: NonZeroU64,
        payload: Box<ImportedConfigPayload>,
    },
    ConfigImported {
        ticket_id: NonZeroU64,
        ok: bool,
    },
    AsyncCompleted(AsyncOutcome),
}

/// Typed failure category reported when an off-thread profile I/O operation fails.
#[derive(Debug, Clone, Copy, PartialEq, Eq, bincode::Encode, bincode::Decode)]
pub enum ProfileIoFailure {
    /// Underlying filesystem or persistence error.
    DiskIo,
    /// The target profile already exists on disk.
    AlreadyExists,
    /// The target profile could not be found on disk.
    NotFound,
    /// The configuration document failed schema or syntax validation.
    InvalidDocument,
}

impl ProfileIoFailure {
    /// Returns a concise stable message suitable for command error replies.
    #[must_use]
    pub const fn as_message(self) -> &'static str {
        match self {
            Self::DiskIo => "profile edit could not be completed on disk",
            Self::AlreadyExists => "profile already exists on disk",
            Self::NotFound => "profile not found on disk",
            Self::InvalidDocument => "profile document could not be parsed or validated",
        }
    }
}

/// Completions from work performed off the tracking thread.
#[derive(Debug, Clone, bincode::Encode, bincode::Decode)]
pub enum AsyncOutcome {
    ConfigSaved {
        durable_revision: Revision,
        ok: bool,
    },
    ProfileEdited {
        ticket_id: NonZeroU64,
        result: Result<(), ProfileIoFailure>,
    },
    AutoBoneProgress {
        job: JobId,
        progress: AutoBoneProgress,
    },
    AutoBoneFinished {
        job: JobId,
        epoch: ProfileEpoch,
        result: Result<Box<AutoBoneResult>, AutoBoneFailure>,
    },
    DeviceJobUpdated {
        job: JobId,
        status: JobProgress,
    },
    HostChecklistUpdated(HostChecklistFacts),
}

#[derive(Debug, Clone, bincode::Encode, bincode::Decode)]
pub enum JobProgress {
    Running { pct: u8 },
    Completed,
    Failed(Box<str>),
    Cancelled,
}

/// World input with its admission time and globally ordered sequence.
#[derive(Debug, Clone, bincode::Encode, bincode::Decode)]
pub struct StampedWorldInput {
    pub stamp: Stamp,
    pub input: WorldInput,
}

/// Sealed monotonic batch from live runtime admission or offline capture replay.
///
/// The horizon is inclusive, monotonic, and final: events must be ordered by
/// `(at, seq)` and a later batch cannot add events at an already sealed time.
#[derive(Debug)]
pub struct SealedAdvance<'a> {
    pub horizon: MonoTime,
    pub events: &'a [StampedWorldInput],
}

#[derive(Debug)]
pub enum EngineEffect {
    CommandReply {
        ticket_id: NonZeroU64,
        result: Result<CommandReceipt, CommandError>,
    },
    ScheduleSave {
        revision: Revision,
        snapshot: PersistentSnapshot,
    },
    /// Synchronizes the host's in-memory snapshot without scheduling a redundant disk save.
    PersistentSynced {
        snapshot: Box<PersistentSnapshot>,
    },
    /// A catalog change is a write barrier for all previously queued snapshots.
    EditProfile {
        ticket_id: NonZeroU64,
        op: ProfileEditOp,
    },
    /// Atomic persistence barrier for an imported configuration bundle.
    ImportConfig {
        ticket_id: NonZeroU64,
        snapshot: Box<PersistentSnapshot>,
        extra_settings_profiles: BTreeMap<String, SettingsProfile>,
        extra_user_profiles: BTreeMap<String, UserProfile>,
    },
    WifiDeviceForgotten {
        mac_or_host: Box<str>,
    },
    TopologyChanged(BridgeTopology),
    /// Contiguous range of unsolved grid slots, retained in capture journals.
    PoseSlotsSkipped {
        first: MonoTime,
        interval: Duration,
        count: u128,
    },
    /// The sink records every solved pose after this effect until recording stops.
    BvhRecordingStarted {
        path: PathBuf,
        proportions: dangofbt_domain::SkeletonProportions,
    },
    BvhRecordingStopped,
    /// Deduplicated SlimeNRF firmware tracker event forwarded for session logging.
    TrackerFirmwareEvent {
        key: TrackerKey,
        event: dangofbt_domain::TrackerFirmwareEvent,
    },
    AutoBoneAvailability {
        ticket_id: NonZeroU64,
        availability: AutoBoneAvailability,
    },
    StartAutoBoneJob {
        job: JobId,
        epoch: ProfileEpoch,
        recording: Box<AutoBoneRecording>,
        options: AutoBoneOptions,
    },
    CancelAutoBoneJob {
        job: JobId,
    },
    DeviceJobUpdated {
        job: JobId,
        status: JobProgress,
    },
}

/// One tracker IMU diagnostic sample recorded at its source capture timestamp.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TrackerImuSample {
    pub key: TrackerKey,
    pub captured_at: CaptureTime,
    pub raw_rotation_deg: Option<[f32; 3]>,
    pub adjusted_rotation_deg: Option<[f32; 3]>,
    pub raw_accel_mps2: Option<[f32; 3]>,
    pub linear_accel_mps2: Option<[f32; 3]>,
}

/// Ordered, synchronous output of the sans-I/O engine. The host owns all I/O.
pub trait EngineSink {
    /// Publishes a latest-value pose independently of any ordered recorder.
    fn on_pose_solved(&mut self, frame: &PoseFrame);

    /// Publishes a latest-value pose atomically paired with engine fallback metadata.
    fn on_pose_solved_with_fallback(&mut self, frame: &PoseFrame, _fallback: &FallbackFrameMeta) {
        self.on_pose_solved(frame);
    }

    /// Called when a reset takes effect, including delayed taps and completed step mounting.
    fn on_reset(&mut self, _at: MonoTime, _kind: dangofbt_state::ResetFeedbackKind) {}

    /// Receives one tracker IMU diagnostic sample at its source capture timestamp.
    fn on_tracker_imu(&mut self, _sample: TrackerImuSample) {}

    /// Validates and opens a BVH recording target before the engine marks BVH active.
    fn on_bvh_start(
        &mut self,
        _path: &std::path::Path,
        _proportions: dangofbt_domain::SkeletonProportions,
    ) -> Result<(), &'static str> {
        Ok(())
    }

    /// Receives every solved frame, in order, between BVH start and stop effects.
    fn on_bvh_frame(&mut self, _frame: &PoseFrame) {}

    /// Receives side effects in the same order as causal inputs and pose slots.
    fn on_effect(&mut self, effect: EngineEffect);
}
