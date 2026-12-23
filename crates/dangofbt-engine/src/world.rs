//! Deterministic session state and its projections onto solver inputs and subscribers.

mod autobone;
mod commands;
mod fallback;
mod glove;
mod handoff;
mod heading;
mod ingress;
mod recording;
mod sample;
mod step_mounting;
mod tap_detection;
mod telemetry;
mod timed_history;
mod tracker_input;

use std::collections::{BTreeMap, BTreeSet};
use std::num::NonZeroUsize;
use std::time::Duration;

use dangofbt_domain::{
    ActiveStatus, BONE_COUNT, Bone, BoneSpace, CaptureTime, MonoTime, ProfileEpoch, Revision,
    Rotation, SensorSpace, SessionId, TrackerKey, TrackerStatus, TransportOrigin, WorldSpace,
};
use dangofbt_solver::{
    HeadingEstimator, HeadingTrackerSnapshot, HeightCalibration, ResetTracker, ResetsManager,
    SkeletonSolver,
};
use dangofbt_state::{
    BridgeTopology, DevicesConfig, DongleRegistry, GlobalConfig, PersistentSnapshot,
    ResetFeedbackEvent, ResetFeedbackKind, SettingsProfile, TrackerRegistry, TrackingChecklist,
    UserProfile,
};

pub use self::handoff::{
    SESSION_HANDOFF_CONNECT_WINDOW, SESSION_HANDOFF_TTL_MS, SESSION_HANDOFF_VERSION,
    SessionHandoff, SessionHandoffTracker,
};
pub use self::step_mounting::{StepEvent, StepGap, StepRecording};
pub use self::telemetry::TrackerRadioSnapshot;
use self::telemetry::{ConnectionHealthTracker, DriftEstimator};
use self::tracker_input::{Session, TrackerInput, UDP_TIMEOUT};
use crate::topology::empty_topology;
use crate::{
    BridgeTopologyLog, ConnectionHealthSnapshot, EngineSink, StampedWorldInput, WorldInput,
};

const TOPOLOGY_CAPACITY: NonZeroUsize = NonZeroUsize::new(128).expect("positive topology capacity");
const OK: TrackerStatus = TrackerStatus::Active(ActiveStatus::Ok);

type Orientation = Rotation<BoneSpace, WorldSpace>;
type Mounting = Rotation<SensorSpace, BoneSpace>;

#[derive(Debug, Clone, bincode::Encode, bincode::Decode)]
struct RevisionState {
    overview_revision: Revision,
    urgent_overview_revision: Revision,
    accepted_revision: Revision,
    durable_revision: Revision,
    save_revision: Revision,
}

impl RevisionState {
    fn new(revision: Revision) -> Self {
        Self {
            overview_revision: revision,
            urgent_overview_revision: revision,
            accepted_revision: revision,
            durable_revision: revision,
            save_revision: revision,
        }
    }

    fn advance_urgent(&mut self) -> Revision {
        self.overview_revision.0 += 1;
        self.urgent_overview_revision = self.overview_revision;
        self.overview_revision
    }

    fn advance_telemetry(&mut self) -> Revision {
        self.overview_revision.0 += 1;
        self.overview_revision
    }
}

#[derive(Debug, Clone, bincode::Encode, bincode::Decode)]
struct ProfileState {
    epoch: ProfileEpoch,
    global: GlobalConfig,
    settings: SettingsProfile,
    continuous_calibration_enabled: bool,
    udp_disconnect_after: Duration,
    user: UserProfile,
    devices: DevicesConfig,
    settings_profiles: BTreeMap<String, SettingsProfile>,
    user_profiles: BTreeMap<String, UserProfile>,
    profile_edits: BTreeMap<std::num::NonZeroU64, commands::PendingProfileEdit>,
}

impl ProfileState {
    fn from_snapshot(snapshot: &PersistentSnapshot) -> Self {
        let settings = snapshot.settings();
        Self {
            epoch: ProfileEpoch(0),
            global: snapshot.global().clone(),
            settings: settings.clone(),
            continuous_calibration_enabled: settings.continuous_calibration_enabled(),
            udp_disconnect_after: configured_udp_disconnect(settings),
            user: snapshot.user().clone(),
            devices: snapshot.devices().clone(),
            settings_profiles: BTreeMap::new(),
            user_profiles: BTreeMap::new(),
            profile_edits: BTreeMap::new(),
        }
    }
}

#[derive(Debug, Default, Clone, bincode::Encode, bincode::Decode)]
struct TelemetryState {
    active_inputs: u64,
    tracked_physical_bones: u64,
    fallback_physical_bones: u64,
    paused_routing_bones: u64,
    connection_health: ConnectionHealthTracker,
    drift_estimators: BTreeMap<TrackerKey, DriftEstimator>,
    last_warmup_eval_at: Option<MonoTime>,
}

// The first two varint tags match the former height_in_progress bool in checkpoints.
#[derive(Debug, Clone, Copy, PartialEq, Eq, bincode::Encode, bincode::Decode)]
enum HeightJob {
    Idle,
    Scale,
    Measure,
}

#[derive(Debug, Clone, bincode::Encode, bincode::Decode)]
struct CalibrationState {
    resets: ResetsManager,
    last_full_reset: Option<MonoTime>,
    last_reset: Option<ResetFeedbackEvent>,
    mounting_available: bool,
    reset_scratch: Vec<ResetTracker>,
    reset_keys: Vec<TrackerKey>,
    height: HeightCalibration,
    height_job: HeightJob,
    tap_detector: tap_detection::TapDetector,
    calibration_status_rev: u64,
    step_attempt_id: u64,
    step_epoch: Option<ProfileEpoch>,
    step_kept: Vec<(Bone, u64, dangofbt_solver::StepIssue, Option<f32>)>,
    step_sides: Option<commands::StepSides>,
    step_recorder: step_mounting::StepRecorder,
    step_readiness: (bool, bool, bool),
    step_head: Option<(TrackerKey, dangofbt_domain::LiveChannel)>,
    step_cursors: BTreeMap<TrackerKey, step_mounting::StepCursor>,
}

impl CalibrationState {
    fn height_in_progress(&self) -> bool {
        self.height_job != HeightJob::Idle
    }

    fn from_snapshot(_snapshot: &PersistentSnapshot) -> Self {
        Self {
            resets: ResetsManager::default(),
            last_full_reset: None,
            last_reset: None,
            mounting_available: false,
            reset_scratch: Vec::new(),
            reset_keys: Vec::new(),
            height: HeightCalibration::default(),
            height_job: HeightJob::Idle,
            tap_detector: tap_detection::TapDetector::default(),
            calibration_status_rev: 0,
            step_attempt_id: 0,
            step_epoch: None,
            step_kept: Vec::new(),
            step_sides: None,
            step_recorder: step_mounting::StepRecorder::default(),
            step_readiness: (false, false, true),
            step_head: None,
            step_cursors: BTreeMap::new(),
        }
    }
}

#[derive(Debug, Clone, bincode::Encode, bincode::Decode)]
struct AutoBoneRuntime {
    autobone: autobone::AutoBoneWorldState,
    autobone_worker_available: bool,
    autobone_readiness_cache: Option<dangofbt_solver::AutoBoneReadiness>,
    autobone_idle_checked_at: Option<MonoTime>,
    next_autobone_job_id: u64,
}

impl Default for AutoBoneRuntime {
    fn default() -> Self {
        Self {
            autobone: autobone::AutoBoneWorldState::default(),
            autobone_worker_available: true,
            autobone_readiness_cache: None,
            autobone_idle_checked_at: None,
            next_autobone_job_id: 1,
        }
    }
}

#[derive(Debug, Clone, bincode::Encode, bincode::Decode)]
pub(crate) struct World {
    trackers: TrackerRegistry,
    dongles: DongleRegistry,
    sessions: BTreeMap<SessionId, Session>,
    inputs: BTreeMap<TrackerKey, TrackerInput>,
    manually_unassigned_head: BTreeSet<TrackerKey>,
    revisions: RevisionState,
    profiles: ProfileState,
    topology: BridgeTopologyLog,
    topology_dirty: bool,
    telemetry: TelemetryState,
    orientations: [Option<Orientation>; BONE_COUNT],
    last_rotation_at: [Option<CaptureTime>; BONE_COUNT],
    heading: Box<HeadingEstimator>,
    heading_scratch: Vec<HeadingTrackerSnapshot>,
    last_heading_slot_at: Option<MonoTime>,
    continuous_calibration_bypassed: bool,
    paused: bool,
    bvh_active: bool,
    next_watchdog: Option<MonoTime>,
    checklist: TrackingChecklist,
    host_checklist: crate::HostChecklistFacts,
    calibration: CalibrationState,
    glove: glove::GloveState,
    fallback: fallback::FallbackWorldState,
    handoff: handoff::SessionHandoffState,
    autobone: AutoBoneRuntime,
    last_engine_at: MonoTime,
}

impl World {
    pub(crate) fn new(snapshot: &PersistentSnapshot) -> Self {
        let revision = snapshot.revision();
        let settings = snapshot.settings();
        let initial_topology = BridgeTopology {
            active_routes: settings.effective_routes(
                0,
                false,
                settings.vrchat_osc_enabled(),
                settings.vmc_enabled(),
            ),
            ..empty_topology()
        };
        Self {
            trackers: TrackerRegistry::default(),
            dongles: DongleRegistry::default(),
            sessions: BTreeMap::new(),
            inputs: BTreeMap::new(),
            manually_unassigned_head: BTreeSet::new(),
            revisions: RevisionState::new(revision),
            profiles: ProfileState::from_snapshot(snapshot),
            topology: BridgeTopologyLog::new(TOPOLOGY_CAPACITY, initial_topology),
            topology_dirty: false,
            telemetry: TelemetryState::default(),
            orientations: [None; BONE_COUNT],
            last_rotation_at: [None; BONE_COUNT],
            heading: Box::new(HeadingEstimator::new()),
            heading_scratch: Vec::with_capacity(BONE_COUNT),
            last_heading_slot_at: None,
            continuous_calibration_bypassed: false,
            paused: false,
            bvh_active: false,
            next_watchdog: None,
            checklist: TrackingChecklist::default(),
            host_checklist: crate::HostChecklistFacts::default(),
            calibration: CalibrationState::from_snapshot(snapshot),
            glove: glove::GloveState::default(),
            fallback: fallback::FallbackWorldState::default(),
            handoff: handoff::SessionHandoffState::default(),
            autobone: AutoBoneRuntime::default(),
            last_engine_at: MonoTime::ZERO,
        }
    }

    pub(crate) const fn bvh_active(&self) -> bool {
        self.bvh_active
    }
    pub(super) const fn continuous_calibration_applying(&self) -> bool {
        self.profiles.continuous_calibration_enabled && !self.continuous_calibration_bypassed
    }
    pub(crate) const fn has_active_inputs(&self) -> bool {
        self.telemetry.active_inputs != 0
    }
    pub(crate) const fn next_watchdog(&self) -> Option<MonoTime> {
        self.next_watchdog
    }
    pub(crate) const fn overview_revision(&self) -> Revision {
        self.revisions.overview_revision
    }
    pub(crate) const fn urgent_overview_revision(&self) -> Revision {
        self.revisions.urgent_overview_revision
    }
    pub(crate) const fn profile_epoch(&self) -> ProfileEpoch {
        self.profiles.epoch
    }
    pub(crate) const fn topology(&self) -> &BridgeTopologyLog {
        &self.topology
    }
    pub(crate) const fn calibration_status_revision(&self) -> u64 {
        self.calibration.calibration_status_rev
    }
    pub(crate) const fn connection_health_revision(&self) -> u64 {
        self.telemetry.connection_health.revision
    }
    pub(crate) fn connection_health(&self) -> ConnectionHealthSnapshot {
        self.telemetry
            .connection_health
            .snapshot(&self.trackers, &self.profiles.devices)
    }

    pub(crate) const fn game_offsets(&self) -> dangofbt_domain::GameOffsets {
        self.profiles.user.game_offsets
    }

    pub(crate) fn game_avatars(
        &self,
    ) -> (&BTreeMap<String, dangofbt_domain::GameProportions>, bool) {
        (
            &self.profiles.user.game_avatars,
            self.profiles.settings.vrchat_avatar_info(),
        )
    }

    pub(crate) fn skeleton_proportions(&self) -> dangofbt_domain::SkeletonProportions {
        self.profiles.user.skeleton_proportions()
    }

    pub(crate) fn profile_catalog(&self) -> crate::ProfileCatalog {
        crate::ProfileCatalog {
            settings: sorted_profile_names(
                &self.profiles.global.selected_settings_profile,
                &self.profiles.settings_profiles,
            ),
            user: sorted_profile_names(
                &self.profiles.global.selected_user_profile,
                &self.profiles.user_profiles,
            ),
        }
    }

    pub(crate) fn apply(
        &mut self,
        event: &StampedWorldInput,
        solver: &mut SkeletonSolver,
        sink: &mut impl EngineSink,
    ) {
        let at = event.stamp.at;
        self.last_engine_at = at;
        match &event.input {
            WorldInput::Ingress(ingress) => self.ingress(at, ingress, solver, sink),
            WorldInput::Command { ticket_id, command } => {
                self.command(at, *ticket_id, command, solver, sink)
            }
            WorldInput::AsyncCompleted(outcome) => self.async_completed(outcome, sink),
            WorldInput::ImportConfig { ticket_id, payload } => {
                self.handle_import_config(*ticket_id, payload, sink);
            }
            WorldInput::ConfigImported { ticket_id, ok } => {
                self.handle_config_imported(at, *ticket_id, *ok, solver, sink);
            }
        }
        self.update_step_recording(at);
    }

    fn changed(&mut self) -> Revision {
        let rev = self.revisions.advance_urgent();
        self.bump_calibration_status();
        rev
    }

    fn bump_calibration_status(&mut self) {
        self.calibration.calibration_status_rev =
            self.calibration.calibration_status_rev.wrapping_add(1);
    }

    fn record_reset_feedback(
        &mut self,
        at: MonoTime,
        kind: ResetFeedbackKind,
        sink: &mut impl EngineSink,
    ) {
        let seq = self
            .calibration
            .last_reset
            .map_or(1, |event| event.seq.saturating_add(1));
        self.calibration.last_reset = Some(ResetFeedbackEvent { seq, kind });
        sink.on_reset(at, kind);
        self.changed();
    }

    #[cfg(test)]
    pub(crate) fn settings_profile(&self) -> &SettingsProfile {
        &self.profiles.settings
    }

    fn telemetry_changed(&mut self) -> Revision {
        self.revisions.advance_telemetry()
    }
}

fn tracker_key_id(key: TrackerKey) -> u64 {
    (u64::from(key.generation) << 32) | u64::from(key.slot)
}

const fn is_output_transport(origin: TransportOrigin) -> bool {
    origin.policy().is_external_output()
}

fn sorted_profile_names<T>(active: &str, inactive: &BTreeMap<String, T>) -> Vec<String> {
    let mut names = Vec::with_capacity(inactive.len() + 1);
    names.push(active.to_owned());
    names.extend(inactive.keys().cloned());
    names.sort();
    names.dedup();
    names
}

fn configured_udp_disconnect(settings: &SettingsProfile) -> Duration {
    let delay = Duration::try_from_secs_f32(settings.udp_timeout_delay().max(0.0))
        .unwrap_or(Duration::from_secs(15));
    UDP_TIMEOUT.saturating_add(delay)
}

#[cfg(test)]
mod tests {
    use std::num::NonZeroU64;
    use std::time::Duration;

    use dangofbt_domain::{
        ActiveStatus, BONE_COUNT, Bone, BoneState, CaptureTime, ChannelIndex, Command,
        HardwareTrackerId, IngressEvent, LiveChannel, MonoTime, PoseFrame, PoseTime, RawRotation,
        RawSample, Rotation, SessionId, TrackerHardwareMeta, TrackerIdentity, TrackerStatus,
        TransportOrigin, TransportPolicy, WorldSpace,
    };
    use dangofbt_solver::SkeletonSolver;

    use crate::{Admission, AdmissionRing, EngineEffect, EngineSink, TrackingCore, WorldInput};

    #[derive(Default)]
    struct PoseCollector {
        poses: Vec<PoseFrame>,
    }

    impl EngineSink for PoseCollector {
        fn on_pose_solved(&mut self, frame: &PoseFrame) {
            self.poses.push(*frame);
        }

        fn on_effect(&mut self, _effect: EngineEffect) {}
    }

    fn ms(ms: u64) -> MonoTime {
        MonoTime::from_elapsed(Duration::from_millis(ms))
    }

    #[test]
    fn external_physical_imu_registers_solves_and_runs_watchdog_timeout() {
        let mut solver = SkeletonSolver::new([BoneState::DEFAULT; BONE_COUNT]);
        solver.options.smoothing_strength = 0.0;
        solver.options.prediction_strength = 0.0;
        let mut core = TrackingCore::new(solver);
        let mut ring = AdmissionRing::new(16, 4);
        let mut sink = PoseCollector::default();

        let session = SessionId(NonZeroU64::new(1).expect("non-zero session"));
        let channel = LiveChannel {
            session,
            channel: ChannelIndex(0),
        };
        let id = HardwareTrackerId::external("ble", "AA:BB:CC").expect("valid external ID");
        let origin = TransportOrigin::External(TransportPolicy::physical_imu());

        assert!(matches!(
            ring.admit(
                ms(0),
                WorldInput::Ingress(IngressEvent::SessionOpened { session, origin }),
            )
            .unwrap(),
            Admission::Accepted(_)
        ));
        assert!(matches!(
            ring.admit(
                ms(0),
                WorldInput::Ingress(IngressEvent::TrackerRegistered {
                    channel,
                    identity: TrackerIdentity::Persistent(id.clone()),
                    meta: TrackerHardwareMeta {
                        imu_type: 3,
                        firmware: "1.0.0".into(),
                        ..TrackerHardwareMeta::default()
                    },
                }),
            )
            .unwrap(),
            Admission::Accepted(_)
        ));
        core.advance(ring.seal(ms(0)), &mut sink);

        let initial = core.project_overview();
        assert_eq!(initial.trackers.len(), 1);
        let key = initial.trackers[0].key;
        assert_eq!(
            initial.trackers[0].identity,
            TrackerIdentity::Persistent(id.clone())
        );
        assert_eq!(
            initial.trackers[0].status,
            TrackerStatus::Active(ActiveStatus::Ok)
        );

        assert!(matches!(
            ring.admit(
                ms(10),
                WorldInput::Command {
                    ticket_id: NonZeroU64::new(1).expect("non-zero ticket"),
                    command: Command::AssignTracker {
                        tracker: key,
                        epoch: initial.profile_epoch,
                        bone: Some(Bone::UpperChest),
                    },
                },
            )
            .unwrap(),
            Admission::Accepted(_)
        ));
        let yaw_rot = Rotation::<WorldSpace, WorldSpace>::from_euler_yxz(0.0, 0.5, 0.0);
        assert!(matches!(
            ring.admit(
                ms(10),
                WorldInput::Ingress(IngressEvent::Sample {
                    channel,
                    sample: RawSample {
                        captured_at: CaptureTime(ms(10)),
                        pose_time: PoseTime(ms(10)),
                        rotation: Some(RawRotation::from_wire_xyzw(yaw_rot.xyzw())),
                        position: None,
                        accel_mps2: None,
                        mag_ut: None,
                    },
                }),
            )
            .unwrap(),
            Admission::Accepted(_)
        ));
        core.advance(ring.seal(ms(10)), &mut sink);

        let solved = sink
            .poses
            .last()
            .expect("external physical IMU should produce a solved pose");
        assert!(
            solved.bones[Bone::UpperChest.index()]
                .rotation
                .angle_between(Rotation::IDENTITY)
                > 0.1
        );
        let cal = core.calibration_status();
        assert!(!cal.driver_connected);
        assert_ne!(
            cal.tracked_physical_bones & (1u64 << Bone::UpperChest.index()),
            0
        );

        // WatchdogPolicy::RadioFixed2s expires 2_000 ms after the last sample (at 2_010 ms).
        core.advance(ring.seal(ms(2_010)), &mut sink);
        assert_eq!(
            core.project_overview().trackers[0].status,
            TrackerStatus::Active(ActiveStatus::TimedOut)
        );

        // Fresh sample recovers the external physical IMU back to Active(Ok).
        assert!(matches!(
            ring.admit(
                ms(2_100),
                WorldInput::Ingress(IngressEvent::Sample {
                    channel,
                    sample: RawSample {
                        captured_at: CaptureTime(ms(2_100)),
                        pose_time: PoseTime(ms(2_100)),
                        rotation: Some(RawRotation::from_wire_xyzw(yaw_rot.xyzw())),
                        position: None,
                        accel_mps2: None,
                        mag_ut: None,
                    },
                }),
            )
            .unwrap(),
            Admission::Accepted(_)
        ));
        core.advance(ring.seal(ms(2_100)), &mut sink);
        assert_eq!(
            core.project_overview().trackers[0].status,
            TrackerStatus::Active(ActiveStatus::Ok)
        );
    }
}
