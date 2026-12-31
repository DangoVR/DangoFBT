use super::*;
use crate::{StepEvent, StepGap};
use dangofbt_domain::{
    FusionBackend, FusionRestState, Point, TrackerEventSource, TrackerFirmwareEvent,
    TrackerFirmwareEventKind, TrackerKey, TrackerPowerPhase, TrackerRestDetail, TrackerRestState,
};
use dangofbt_solver::{ResetLifecycle, StepIssue, StepMotion, StepMountingStatus};
use dangofbt_state::{DevicesConfig, GlobalConfig, PersistentSnapshot, UserProfile};

type Basis = Rotation<WorldSpace, WorldSpace>;

struct Rig {
    core: TrackingCore,
    ring: AdmissionRing,
    saved: Option<PersistentSnapshot>,
    chest: TrackerKey,
    head_yaw: f32,
}

fn chest_id() -> HardwareTrackerId {
    HardwareTrackerId::HidRadioV3 {
        hardware_id: [81; 8],
    }
}

fn input(
    ch: LiveChannel,
    captured: u64,
    pose: u64,
    q: Option<Basis>,
    a: Option<Vector<WorldSpace>>,
    p: Option<[f32; 3]>,
) -> WorldInput {
    WorldInput::Ingress(IngressEvent::Sample {
        channel: ch,
        sample: RawSample {
            captured_at: CaptureTime(ms(captured)),
            pose_time: PoseTime(ms(pose)),
            rotation: q.map(|q| RawRotation::from_wire_xyzw(q.xyzw())),
            accel_mps2: a.map(Vector::into_space),
            position: p.map(|p| Point::new(p[0], p[1], p[2])),
            mag_ut: None,
        },
    })
}

fn firmware(t: u64, kind: TrackerFirmwareEventKind) -> WorldInput {
    WorldInput::Ingress(IngressEvent::TrackerEvent {
        channel: channel(2, 0),
        captured_at: CaptureTime(ms(t)),
        event: TrackerFirmwareEvent {
            source: TrackerEventSource::Tracker,
            boot_nonce: 1,
            event_seq: t as u16,
            kind,
        },
    })
}

fn rest(t: u64, state: TrackerRestState) -> WorldInput {
    firmware(
        t,
        TrackerFirmwareEventKind::TrackerRest {
            state,
            detail: TrackerRestDetail::Observed,
        },
    )
}

fn smooth_step(t: f32) -> (f32, f32) {
    if t <= 0.0 {
        return (0.0, 0.0);
    }
    if t >= 1.2 {
        return (0.6, 0.0);
    }
    let u = t / 1.2;
    (
        0.6 * (10.0 * u.powi(3) - 15.0 * u.powi(4) + 6.0 * u.powi(5)),
        0.6 / 1.2_f32.powi(2) * (60.0 * u - 180.0 * u.powi(2) + 120.0 * u.powi(3)),
    )
}

impl Rig {
    fn new(mounting_yaw: f32, head_yaw: f32, neck: f32) -> Self {
        let mut user = UserProfile::default();
        user.proportions.insert("NECK".into(), neck);
        let initial = PersistentSnapshot::from_profiles(
            dangofbt_domain::Revision(0),
            GlobalConfig::default(),
            SettingsProfile::from_json(r#"{"resetsConfig":{"saveMountingReset":true}}"#).unwrap(),
            user,
            DevicesConfig::default(),
        );
        let mut rig = Self {
            core: TrackingCore::with_snapshot(
                SkeletonSolver::new([BoneState::DEFAULT; BONE_COUNT]),
                &initial,
            ),
            ring: AdmissionRing::new(64, 8),
            saved: None,
            chest: TrackerKey {
                slot: 0,
                generation: NonZeroU64::MIN,
            },
            head_yaw,
        };
        rig.advance(
            0,
            [
                open(channel(1, 0), TransportOrigin::Driver),
                open(channel(2, 0), TransportOrigin::HidV3),
                WorldInput::Ingress(IngressEvent::TrackerRegistered {
                    channel: channel(1, 0),
                    identity: TrackerIdentity::Persistent(HardwareTrackerId::Driver {
                        hardware_id: "step-head".into(),
                    }),
                    meta: TrackerHardwareMeta {
                        intended_role: Some(Bone::Head),
                        reliable_reference: true,
                        ..Default::default()
                    },
                }),
                registered(channel(2, 0), chest_id(), None),
            ],
        );
        rig.chest = rig
            .core
            .project_overview()
            .trackers
            .iter()
            .find(|row| row.identity == TrackerIdentity::Persistent(chest_id()))
            .unwrap()
            .key;
        rig.advance(
            1,
            [
                command(
                    1,
                    Command::AssignTracker {
                        tracker: rig.chest,
                        bone: Some(Bone::UpperChest),
                        epoch: ProfileEpoch(0),
                    },
                ),
                command(
                    2,
                    Command::ManualMounting {
                        tracker: rig.chest,
                        mounting: Basis::from_euler_yxz(0.0, mounting_yaw, 0.0).into_space(),
                    },
                ),
                rig.head(1, 0.0),
                input(
                    channel(2, 0),
                    1,
                    1,
                    Some(Basis::from_euler_yxz(0.0, head_yaw, 0.0)),
                    Some(Vector::new(0.0, 9.81, 0.0)),
                    None,
                ),
                command(3, Command::Reset(ResetKind::Full)),
            ],
        );
        rig.advance(2, [command(4, Command::Reset(ResetKind::MountingStep))]);
        assert_eq!(
            rig.core.calibration_status().step_mounting_lifecycle,
            ResetLifecycle::Running
        );
        rig
    }

    fn advance(&mut self, at: u64, inputs: impl IntoIterator<Item = WorldInput>) -> Collect {
        for event in inputs {
            admit(&mut self.ring, at, event);
        }
        let mut out = Collect::default();
        self.core.advance(self.ring.seal(ms(at)), &mut out);
        for effect in &out.effects {
            if let EngineEffect::ScheduleSave { snapshot, .. } = effect {
                self.saved = Some(snapshot.clone());
            }
        }
        out
    }

    fn head(&self, t: u64, displacement: f32) -> WorldInput {
        let q = Basis::from_euler_yxz(0.0, self.head_yaw, 0.0);
        let d = q.rotate_vector(Vector::new(0.0, 0.0, -displacement));
        input(
            channel(1, 0),
            t,
            t,
            Some(q),
            None,
            Some([d.0[0], 1.65, d.0[2]]),
        )
    }

    fn frame(&mut self, t: u64, split: bool, weak: Option<LiveChannel>) -> Collect {
        let (s, a) = smooth_step((t as f32 - 1500.0) / 1000.0);
        let q = Basis::from_euler_yxz(0.0, self.head_yaw, 0.0);
        let noise = 0.015 * (t as f32 * 0.031).sin();
        let sensor_a = Vector::new(noise, 9.81, -a + noise);
        let mut events = vec![self.head(t, s)];
        if split {
            let accel = input(channel(2, 0), t, t, None, Some(sensor_a), None);
            let rotation = input(channel(2, 0), t, t.saturating_sub(20), Some(q), None, None);
            events.extend([accel.clone(), accel, rotation.clone(), rotation]);
        } else {
            events.push(input(channel(2, 0), t, t, Some(q), Some(sensor_a), None));
        }
        if let Some(ch) = weak {
            events.push(input(
                ch,
                t,
                t,
                Some(q),
                Some(Vector::new(0.0, 9.81, 0.0)),
                None,
            ));
        }
        self.advance(t, events)
    }

    fn lean_frame(&mut self, t: u64, pitch: f32) {
        let q =
            Basis::from_euler_yxz(0.0, self.head_yaw, 0.0) * Basis::from_euler_yxz(pitch, 0.0, 0.0);
        let (s, _) = smooth_step((t as f32 - 1500.0) / 1000.0);
        self.advance(
            t,
            [
                self.head(t, s),
                input(channel(2, 0), t, t, Some(q), None, None),
            ],
        );
    }

    fn mounting(&self) -> Option<[f32; 4]> {
        self.saved
            .as_ref()
            .unwrap()
            .devices()
            .tracker(&chest_id())
            .unwrap()
            .mounting_reset_orientation
    }
}

#[test]
fn turning_from_the_menu_to_face_forward_keeps_the_attempt_and_saves_the_stride() {
    for algorithm in ["quick", "enhanced"] {
        let mut rig = Rig::new(0.4, 0.0, 0.2);
        rig.advance(
            3,
            [
                command(5, Command::CancelStepMounting),
                command(
                    6,
                    Command::SetEngineSetting {
                        key: "stepMountingAlgorithm".into(),
                        json: format!("\"{algorithm}\"").into(),
                    },
                ),
                command(7, Command::Reset(ResetKind::MountingStep)),
            ],
        );
        let attempt = rig.core.calibration_status().step_attempt_id;
        for t in (20..=900).step_by(20) {
            let yaw = 0.6 * ((900 - t) as f32 / 400.0).min(1.0);
            let head = input(
                channel(1, 0),
                t,
                t,
                Some(Basis::from_euler_yxz(0.0, yaw, 0.0)),
                None,
                Some([0.0, 1.65, 0.0]),
            );
            rig.advance(t, [head, sample(channel(2, 0), t, 0.0)]);
        }
        assert_eq!(rig.mounting(), None);
        for t in (920..=5000).step_by(20) {
            rig.frame(t, false, None);
            if rig.core.calibration_status().step_mounting_lifecycle != ResetLifecycle::Running {
                break;
            }
        }
        let status = rig.core.calibration_status();
        assert_eq!(status.step_attempt_id, attempt);
        assert_eq!(
            status.step_mounting_status,
            StepMountingStatus::Done,
            "{algorithm}"
        );
        let saved = Basis::try_from_xyzw(rig.mounting().unwrap()).unwrap();
        assert!(saved.angle_between(Basis::IDENTITY) < 2.0_f32.to_radians());
    }
}

#[test]
fn guided_pause_discards_an_unfinished_stride_without_losing_the_attempt() {
    let mut rig = Rig::new(0.4, 0.0, 0.2);
    for t in (20..=2100).step_by(20) {
        rig.frame(t, false, None);
    }
    let status = rig.core.calibration_status();
    assert_eq!(status.step_mounting_status, StepMountingStatus::Recording);
    let attempt = status.step_attempt_id;
    let pause = |id, paused| Command::SetCalibrationPaused {
        epoch: ProfileEpoch(0),
        target: dangofbt_domain::CalibrationTarget::Guided(id),
        paused,
    };
    rig.advance(2101, [command(5, pause(attempt + 1, true))]);
    assert!(!rig.core.calibration_status().measurement_paused);
    rig.advance(2102, [command(6, pause(attempt, true))]);
    rig.advance(42_000, [rig.head(42_000, 2.0)]);
    let frozen = rig.core.calibration_status();
    assert!(frozen.measurement_paused);
    assert_eq!(frozen.step_progress, status.step_progress);
    assert_eq!(frozen.step_mounting_status, StepMountingStatus::Recording);
    rig.advance(42_001, [command(7, pause(attempt, false))]);
    let resumed = rig.core.calibration_status();
    assert!(!resumed.measurement_paused);
    assert_eq!(resumed.step_attempt_id, attempt);
    assert_eq!(
        resumed.step_mounting_status,
        StepMountingStatus::WaitingForMovement
    );
    assert_eq!(resumed.step_progress.motion, StepMotion::Stand);
    for t in (42_020..=42_500).step_by(20) {
        rig.frame(t, false, None);
    }
    assert_eq!(
        rig.core.calibration_status().step_progress.motion,
        StepMotion::Step
    );
    rig.advance(
        42_501,
        [
            command(8, pause(attempt, true)),
            command(9, Command::CancelStepMounting),
        ],
    );
    assert!(!rig.core.calibration_status().measurement_paused);
    let recording = rig.core.take_step_recording().unwrap();
    assert!(
        recording
            .events
            .iter()
            .any(|e| matches!(e, StepEvent::Resume(at) if *at == ms(42_001)))
    );
    assert!(!recording.events.iter().any(
        |e| matches!(e, StepEvent::Head(at, ..) | StepEvent::Raw(at, ..) if *at == ms(42_000))
    ));
}

#[test]
fn recording_keeps_wire_samples_and_solver_clocks_through_a_failed_gap() {
    let mut rig = Rig::new(0.4, 0.0, 0.2);
    let wire = [0.0, 0.0, 0.0, -2.0];
    let sample = RawSample {
        captured_at: CaptureTime(ms(19)),
        pose_time: PoseTime(ms(17)),
        rotation: Some(RawRotation::from_wire_xyzw(wire)),
        accel_mps2: Some(Vector::new(0.0, 9.81, 0.0)),
        mag_ut: Some(Vector::new(1.0, 2.0, 3.0)),
        position: None,
    };
    let chest = WorldInput::Ingress(IngressEvent::Sample {
        channel: channel(2, 0),
        sample,
    });
    rig.advance(20, [rig.head(18, 0.0), chest.clone(), chest]);
    assert!(rig.core.take_step_recording().is_none());

    let gap = |ch: LiveChannel| {
        WorldInput::Ingress(IngressEvent::ContinuityGap {
            session: ch.session,
            channel: Some(ch),
            dropped_packets: std::num::NonZeroU16::MIN,
        })
    };
    rig.advance(22, [gap(channel(2, 0)), gap(channel(1, 0))]);
    let recording = rig.core.take_step_recording().unwrap();
    let status = rig.core.calibration_status();
    assert_eq!(recording.started, ms(2));
    assert_eq!(recording.attempt, status.step_attempt_id);
    assert_eq!(recording.selected, [Bone::UpperChest]);
    assert_eq!(recording.status, StepMountingStatus::ErrorHeadTracking);
    assert_eq!(recording.progress, status.step_progress);
    assert!(!recording.truncated);
    let mut events = recording
        .events
        .iter()
        .filter(|e| !matches!(e, StepEvent::Progress(..)))
        .skip_while(|e| matches!(e, StepEvent::Advance(_)));
    assert!(matches!(events.next(), Some(StepEvent::Raw(t, Bone::Head, _)) if *t == ms(20)));
    assert!(matches!(events.next(), Some(StepEvent::Head(t, ..)) if *t == ms(18)));
    let Some(StepEvent::Raw(at, Bone::UpperChest, raw)) = events.next() else {
        panic!("missing chest sample");
    };
    assert_eq!(*at, ms(20));
    assert_eq!(raw.captured_at.0, ms(19));
    assert_eq!(raw.pose_time.0, ms(17));
    assert_eq!(raw.rotation.unwrap().observed_xyzw(), wire);
    assert_eq!(raw.mag_ut.unwrap().0, [1.0, 2.0, 3.0]);
    assert!(matches!(events.next(), Some(StepEvent::Pose(t, Bone::UpperChest, _)) if *t == ms(17)));
    assert!(
        matches!(events.next(), Some(StepEvent::Accel(t, Bone::UpperChest, _)) if *t == ms(17))
    );
    assert!(matches!(events.next(), Some(StepEvent::Raw(t, Bone::UpperChest, _)) if *t == ms(20)));
    assert!(matches!(events.next(), Some(StepEvent::Advance(t)) if *t == ms(20)));
    assert!(
        matches!(events.next(), Some(StepEvent::Gap(t, Bone::UpperChest, StepGap::Source)) if *t == ms(22))
    );
    assert!(
        matches!(events.next(), Some(StepEvent::InvalidHead(t, StepGap::Source)) if *t == ms(22))
    );
    assert!(matches!(events.next(), Some(StepEvent::Advance(t)) if *t == ms(22)));
    assert!(events.next().is_none());
    assert!(rig.core.take_step_recording().is_none());
}

#[test]
fn recording_distinguishes_late_pose_from_transport_gap() {
    let mut rig = Rig::new(0.4, 0.0, 0.2);
    for t in (20..=220).step_by(20) {
        rig.frame(t, false, None);
    }
    rig.advance(
        222,
        [
            input(channel(2, 0), 222, 19, Some(Basis::IDENTITY), None, None),
            input(
                channel(1, 0),
                222,
                19,
                Some(Basis::IDENTITY),
                None,
                Some([0.0, 1.65, 0.0]),
            ),
        ],
    );
    let recording = rig.core.take_step_recording().unwrap();
    let mut late = recording
        .events
        .iter()
        .skip_while(|e| !matches!(e, StepEvent::Raw(t, ..) if *t == ms(222)));
    assert!(
        matches!(late.next(), Some(StepEvent::Raw(_, Bone::UpperChest, raw)) if raw.pose_time.0 == ms(19))
    );
    assert!(
        matches!(late.next(), Some(StepEvent::Gap(t, Bone::UpperChest, StepGap::Stale)) if *t == ms(222))
    );
    assert!(matches!(
        late.next(),
        Some(StepEvent::Raw(_, Bone::Head, _))
    ));
    assert!(
        matches!(late.next(), Some(StepEvent::InvalidHead(t, StepGap::Stale)) if *t == ms(222))
    );
    assert_eq!(recording.status, StepMountingStatus::ErrorHeadTracking);
}

#[test]
fn recording_drains_replaced_and_canceled_attempts_in_batch_order() {
    let mut rig = Rig::new(0.4, 0.0, 0.2);
    rig.advance(
        4,
        [
            command(5, Command::Reset(ResetKind::MountingStep)),
            rig.head(4, 0.0),
            command(6, Command::CancelStepMounting),
            rig.head(4, 0.0),
        ],
    );
    let replaced = rig.core.take_step_recording().unwrap();
    let canceled = rig.core.take_step_recording().unwrap();
    assert_eq!((replaced.started, canceled.started), (ms(2), ms(4)));
    assert_eq!(replaced.attempt + 1, canceled.attempt);
    assert_eq!(replaced.status, StepMountingStatus::None);
    assert_eq!(canceled.status, StepMountingStatus::None);
    assert_eq!(
        canceled.progress,
        rig.core.calibration_status().step_progress
    );
    assert_eq!(
        canceled
            .events
            .iter()
            .filter(|e| matches!(e, StepEvent::Raw(..)))
            .count(),
        1
    );
    assert!(rig.core.take_step_recording().is_none());
}

#[test]
fn enhanced_step_applies_correct_direction_with_noise_split_events_and_body_length_changes() {
    let mut answers = Vec::new();
    for (split, neck) in [(false, 0.02), (true, 0.02), (true, 0.9)] {
        let mut rig = Rig::new(0.65, 0.8, neck);
        let mut saw_same_status_progress = false;
        for t in (20..=10_000).step_by(20) {
            let before = rig.core.calibration_status();
            let rev = rig.core.calibration_status_revision();
            rig.frame(t, split, None);
            let after = rig.core.calibration_status();
            if before.step_progress != after.step_progress
                && before.step_mounting_status == after.step_mounting_status
            {
                saw_same_status_progress = true;
                assert_ne!(rev, rig.core.calibration_status_revision());
            }
            if after.step_mounting_lifecycle != ResetLifecycle::Running {
                break;
            }
        }
        let status = rig.core.calibration_status();
        assert_eq!(
            status.step_mounting_lifecycle,
            ResetLifecycle::Done,
            "{status:?}"
        );
        assert_eq!(status.step_mounting_status, StepMountingStatus::Done);
        let recording = rig.core.take_step_recording().unwrap();
        assert_eq!(
            recording.algorithm,
            dangofbt_solver::StepMountingAlgorithm::Enhanced
        );
        let alignment = recording.applied_yaw_deg[Bone::UpperChest.index()].unwrap();
        assert!(
            alignment.abs() < 2.0,
            "unexpected saved twist: {alignment}°"
        );
        assert_eq!(recording.progress, status.step_progress);
        let mut previous = None;
        for event in &recording.events {
            if let StepEvent::Progress(_, state, progress) = event {
                let transition = (*state, **progress);
                assert_ne!(previous, Some(transition));
                previous = Some(transition);
            }
        }
        assert_eq!(
            previous,
            Some((status.step_mounting_status, status.step_progress))
        );
        assert_eq!(
            status.step_progress.bones[Bone::UpperChest.index()],
            Some(StepIssue::Applied)
        );
        assert!(
            saw_same_status_progress,
            "Stand -> Step must notify without a status change"
        );
        let q = Basis::try_from_xyzw(rig.mounting().unwrap()).unwrap();
        assert!(
            q.angle_between(Basis::IDENTITY) < 2.0_f32.to_radians(),
            "wrong correction direction: {q:?}"
        );
        let applied = status.step_applied_yaw_deg[Bone::UpperChest.index()].unwrap();
        assert!(
            applied.abs() < 2.0,
            "expected the composed mount, got {applied}°"
        );
        answers.push(q);
    }
    assert!(answers[0].angle_between(answers[1]) < 0.1_f32.to_radians());
    assert_eq!(answers[1].xyzw(), answers[2].xyzw());
}

#[test]
fn inverted_chest_shows_front_while_step_recording_keeps_the_applied_twist() {
    let mut rig = Rig::new(0.0, 0.0, 0.2);
    let sensor = Basis::from_axis_angle(Vector::X, std::f32::consts::PI);
    let chest = |t, acceleration: f32| {
        input(
            channel(2, 0),
            t,
            t,
            Some(sensor),
            Some(
                sensor
                    .inverse()
                    .rotate_vector(Vector::new(0.0, 9.81, -acceleration)),
            ),
            None,
        )
    };
    rig.advance(
        3,
        [
            command(5, Command::CancelStepMounting),
            rig.head(3, 0.0),
            chest(3, 0.0),
            command(6, Command::Reset(ResetKind::Full)),
        ],
    );
    let canceled = rig.core.take_step_recording().unwrap();
    assert_eq!(canceled.status, StepMountingStatus::None);
    rig.advance(4, [command(7, Command::Reset(ResetKind::MountingStep))]);
    for t in (20..=10_000).step_by(20) {
        let (s, a) = smooth_step((t as f32 - 1500.0) / 1000.0);
        rig.advance(t, [rig.head(t, s), chest(t, a)]);
        if rig.core.calibration_status().step_mounting_lifecycle != ResetLifecycle::Running {
            break;
        }
    }
    let status = rig.core.calibration_status();
    let i = Bone::UpperChest.index();
    assert_eq!(status.step_progress.bones[i], Some(StepIssue::Applied));
    let overview = rig.core.project_overview();
    let row = overview
        .trackers
        .iter()
        .find(|r| r.key == rig.chest)
        .unwrap();
    let mount = row.mounting.unwrap();
    assert!(mount.yaw_deg.unwrap().abs() > 178.0);
    assert_eq!(status.step_applied_yaw_deg[i], mount.yaw_deg);
    assert!(mount.yaw_offset_deg.abs() > 179.99);
    let case = mount.sensor_to_bone.unwrap();
    assert!(case.rotate_vector(Vector::Y).0[1] < -0.999);
    assert!(case.rotate_vector(Vector::Z).0[2] < -0.999);
    let saved = Basis::try_from_xyzw(rig.mounting().unwrap()).unwrap();
    assert!(saved.angle_between(Basis::IDENTITY).to_degrees() < 2.0);
    let log = rig.core.take_step_recording().unwrap();
    assert!(log.applied_yaw_deg[i].unwrap().abs() < 2.0);
}

#[test]
fn step_mounting_angle_uses_final_alignment_without_saving() {
    let mut rig = Rig::new(0.65, 0.8, 0.2);
    let initial = rig.core.project_overview();
    let chest = initial
        .trackers
        .iter()
        .find(|row| row.key == rig.chest)
        .unwrap();
    assert!((chest.mounting_yaw_deg().unwrap() - 0.65_f32.to_degrees()).abs() < 0.001);
    assert!(
        initial
            .trackers
            .iter()
            .filter(|row| row.key != rig.chest)
            .all(|row| row.mounting_yaw_deg().is_none())
    );
    rig.core.register_settings_profile(
        "no-save".into(),
        SettingsProfile::from_json(r#"{"resetsConfig":{"saveMountingReset":false}}"#).unwrap(),
    );
    rig.advance(
        3,
        [command(5, Command::SwitchSettingsProfile("no-save".into()))],
    );
    let mut before = chest.row_revision;
    for t in (20..=10_000).step_by(20) {
        rig.frame(t, false, None);
        if rig.core.calibration_status().step_mounting_lifecycle != ResetLifecycle::Running {
            break;
        }
        before = rig
            .core
            .project_overview()
            .trackers
            .iter()
            .find(|row| row.key == rig.chest)
            .unwrap()
            .row_revision;
    }
    assert_eq!(
        rig.core.calibration_status().step_progress.bones[Bone::UpperChest.index()],
        Some(StepIssue::Applied)
    );
    assert_eq!(rig.mounting(), None);
    let overview = rig.core.project_overview();
    let applied = overview
        .trackers
        .iter()
        .find(|row| row.key == rig.chest)
        .unwrap();
    assert!(applied.row_revision > before);
    assert!(applied.mounting_yaw_deg().unwrap().abs() < 2.0);
}

#[test]
fn reversed_stride_needs_consent_and_same_pair_on_next_attempt_and_supports_undo() {
    use crate::StepSwapStatus::{Armed, Suggested, Swapped};

    let mut rig = Rig::new(0.0, 0.0, 0.1);
    let other_id = HardwareTrackerId::HidRadioV3 {
        hardware_id: [82; 8],
    };
    rig.advance(
        3,
        [
            command(5, Command::CancelStepMounting),
            command(
                6,
                Command::SetEngineSetting {
                    key: "stepMountingAlgorithm".into(),
                    json: "\"quick\"".into(),
                },
            ),
            registered(channel(2, 1), other_id.clone(), None),
        ],
    );
    let overview = rig.core.project_overview();
    let other = overview
        .trackers
        .iter()
        .find(|row| row.identity == TrackerIdentity::Persistent(other_id.clone()))
        .unwrap()
        .key;
    let assign = |ticket, key, bone| {
        command(
            ticket,
            Command::AssignTracker {
                tracker: key,
                epoch: overview.profile_epoch,
                bone: Some(bone),
            },
        )
    };
    let roles = [Bone::LeftLowerLeg, Bone::RightLowerLeg];
    rig.advance(
        4,
        [
            assign(7, rig.chest, roles[0]),
            assign(8, other, roles[1]),
            sample(channel(2, 0), 4, 0.0),
            sample(channel(2, 1), 4, 0.0),
            rig.head(4, 0.0),
            command(9, Command::Reset(ResetKind::Full)),
        ],
    );
    let saved_roles = |rig: &Rig| {
        let devices = rig.saved.as_ref().unwrap().devices();
        [&chest_id(), &other_id].map(|id| devices.tracker(id).unwrap().body_part.unwrap())
    };
    let mut t = 4;
    let mut stride = |rig: &mut Rig, reversed: bool| {
        t += 3;
        rig.advance(t, [command(t, Command::Reset(ResetKind::MountingStep))]);
        let start = t;
        for elapsed in (20..=5000).step_by(20) {
            t = start + elapsed;
            let time = (elapsed as f32 - 1000.0) / 1000.0;
            let (distance, _) = smooth_step(time);
            let swing = |onset: f32| {
                let phase = ((time / 1.2 - onset) / 0.46).clamp(0.0, 1.0);
                (std::f32::consts::PI * phase).sin().powi(2)
            };
            let (a, b) = (swing(0.02), swing(0.52));
            let leg = |side| {
                let pitch = if (side == 1) == reversed {
                    0.53 * a - 0.17 * b
                } else {
                    -0.2 * a + 0.46 * b
                };
                input(
                    channel(2, side),
                    t,
                    t,
                    Some(Basis::from_axis_angle(Vector::X, pitch)),
                    None,
                    None,
                )
            };
            rig.advance(t, [rig.head(t, distance), leg(0), leg(1)]);
            if rig.core.calibration_status().step_mounting_lifecycle != ResetLifecycle::Running {
                break;
            }
        }
        assert_eq!(
            rig.core.calibration_status().step_mounting_lifecycle,
            ResetLifecycle::Done
        );
        t
    };
    let set = |attempt_id, enabled| {
        command(
            10,
            Command::SetStepSwap {
                attempt_id,
                enabled,
            },
        )
    };
    let end = stride(&mut rig, true);
    let first = rig.core.calibration_status();
    assert_eq!(first.step_swap, Some(Suggested));
    assert_eq!(saved_roles(&rig), roles);
    rig.advance(end + 1, [set(first.step_attempt_id, true)]);
    assert_eq!(rig.core.calibration_status().step_swap, Some(Armed));
    stride(&mut rig, false);
    assert_eq!(rig.core.calibration_status().step_swap, None);
    assert_eq!(saved_roles(&rig), roles);

    let end = stride(&mut rig, true);
    rig.advance(end + 1, [set(first.step_attempt_id, true)]);
    assert_eq!(rig.core.calibration_status().step_swap, Some(Suggested));
    let id = rig.core.calibration_status().step_attempt_id;
    rig.advance(end + 2, [set(id, true), set(id, false)]);
    assert_eq!(rig.core.calibration_status().step_swap, Some(Suggested));
    let end = stride(&mut rig, true);
    assert_eq!(saved_roles(&rig), roles);
    let id = rig.core.calibration_status().step_attempt_id;
    rig.advance(end + 1, [set(id, true)]);
    let end = stride(&mut rig, true);
    let result = rig.core.calibration_status();
    assert_eq!(result.step_swap, Some(Swapped));
    assert_eq!(saved_roles(&rig), [roles[1], roles[0]]);
    assert!(result.step_mounting_needs_full);
    for bone in roles {
        assert_eq!(
            result.step_progress.bones[bone.index()],
            Some(StepIssue::Unavailable)
        );
        assert_eq!(result.step_applied_yaw_deg[bone.index()], None);
    }
    for id in [&chest_id(), &other_id] {
        let config = rig.saved.as_ref().unwrap().devices().tracker(id).unwrap();
        assert!(config.mounting_reset_orientation.is_none());
        assert!(config.full_reset_attitude.is_none());
    }
    rig.advance(
        end + 1,
        [command(
            11,
            Command::UndoStepSwap {
                attempt_id: result.step_attempt_id,
            },
        )],
    );
    assert_eq!(saved_roles(&rig), roles);
    assert!(rig.core.calibration_status().step_mounting_needs_full);
    assert_eq!(rig.core.calibration_status().step_swap, None);
}

#[test]
fn quick_setting_is_latched_and_static_pose_without_acceleration_does_not_write() {
    use dangofbt_solver::StepMountingAlgorithm;
    let mut rig = Rig::new(0.6, 0.8, 0.2);
    let algorithm = |value: &str| Command::SetEngineSetting {
        key: "stepMountingAlgorithm".into(),
        json: format!("\"{value}\"").into(),
    };
    rig.advance(
        3,
        [
            command(5, Command::CancelStepMounting),
            command(6, algorithm("quick")),
            command(7, Command::Reset(ResetKind::MountingStep)),
        ],
    );
    let _ = rig.core.take_step_recording();
    let saved = rig.saved.as_ref().unwrap().settings().to_json();
    assert_eq!(
        SettingsProfile::from_json(&saved)
            .unwrap()
            .step_mounting_algorithm(),
        "QUICK"
    );
    rig.advance(4, [command(8, algorithm("enhanced"))]);
    let before = rig.core.project_overview().last_reset;
    for t in (20..=5000).step_by(20) {
        rig.lean_frame(t, 0.0);
        let status = rig.core.calibration_status();
        assert_eq!(status.step_progress.algorithm, StepMountingAlgorithm::Quick);
        assert_ne!(
            status.step_mounting_status,
            StepMountingStatus::NeedMoreMovement
        );
        if status.step_mounting_lifecycle != ResetLifecycle::Running {
            break;
        }
    }
    let recording = rig.core.take_step_recording().unwrap();
    assert_eq!(recording.algorithm, StepMountingAlgorithm::Quick);
    assert_eq!(recording.status, StepMountingStatus::ErrorThresholdExceeded);
    assert_eq!(rig.mounting(), None);
    assert_eq!(rig.core.project_overview().last_reset, before);
}

#[test]
fn guided_repeat_rejects_delayed_cues_and_keeps_the_current_attempt() {
    let mut rig = Rig::new(0.6, 0.8, 0.2);
    let attempt = rig.core.calibration_status().step_attempt_id;
    let repeat = |ticket, attempt_id, motion| {
        command(
            ticket,
            Command::RepeatStepMotion {
                attempt_id,
                motion,
                retry: 0,
            },
        )
    };
    let mut t = 0;
    while t < 10_000 && rig.core.calibration_status().step_progress.motion != StepMotion::Lean {
        t += 20;
        rig.lean_frame(t, 0.0);
    }
    let out = rig.advance(
        t + 1,
        [
            repeat(41, attempt - 1, StepMotion::Lean),
            repeat(42, attempt, StepMotion::Step),
            repeat(43, attempt, StepMotion::Lean),
            repeat(44, attempt, StepMotion::Lean),
        ],
    );
    for ticket in [41, 42, 44] {
        assert!(
            out.effects
                .iter()
                .any(|effect| matches!(effect, EngineEffect::CommandReply {
            ticket_id, result: Err(CommandError::Precondition(_))
        } if ticket_id.get() == ticket))
        );
    }
    let status = rig.core.calibration_status();
    assert_eq!(status.step_attempt_id, attempt);
    assert_eq!(status.step_progress.motion, StepMotion::Lean);
    assert_eq!(status.step_progress.retry, 1);
    assert_eq!(status.step_progress.prepare_seconds, 2);
    assert_eq!(rig.mounting(), None);
}

#[test]
fn low_acceleration_imu_can_finish_with_directed_lean_poses() {
    replay_lean(&[25.0]);
}

#[test]
fn weak_lean_restarts_countdown_in_same_attempt_and_applies_only_after_replay() {
    replay_lean(&[8.0, 25.0]);
}

fn replay_lean(excursions_deg: &[f32]) {
    let mut rig = Rig::new(0.6, 0.8, 0.2);
    let attempt = rig.core.calibration_status().step_attempt_id;
    let chest = Bone::UpperChest.index();
    let mut t = 0;
    while t < 10_000 && rig.core.calibration_status().step_progress.motion != StepMotion::Lean {
        t += 20;
        rig.lean_frame(t, 0.0);
    }

    for (retry, excursion) in excursions_deg.iter().enumerate() {
        let start = t;
        loop {
            let status = rig.core.calibration_status();
            let progress = status.step_progress;
            assert_eq!(status.step_attempt_id, attempt);
            assert_eq!(status.step_mounting_lifecycle, ResetLifecycle::Running);
            assert_eq!(progress.motion, StepMotion::Lean);
            assert_eq!(usize::from(progress.retry), retry);
            if retry == 1 && t == start {
                assert_eq!(progress.bones[chest], Some(StepIssue::Weak));
            }
            assert_ne!(progress.bones[chest], Some(StepIssue::Applied));
            assert_eq!(status.step_applied_yaw_deg[chest], None);
            assert_eq!(rig.mounting(), None);

            let elapsed = t - start;
            assert!(elapsed < 6_000, "lean did not resolve: {status:?}");
            let countdown = match elapsed {
                0..1000 => 2,
                1000..2000 => 1,
                _ => 0,
            };
            assert_eq!(progress.prepare_seconds, countdown);
            let pitch = if (2600..=4600).contains(&elapsed) {
                let phase = (elapsed - 2600) as f32 / 2000.0;
                -excursion.to_radians() * (std::f32::consts::PI * phase).sin().powi(2)
            } else {
                0.0
            };
            t += 20;
            rig.lean_frame(t, pitch);
            let after = rig.core.calibration_status();
            if after.step_mounting_lifecycle != ResetLifecycle::Running
                || after.step_progress.retry != progress.retry
            {
                assert!(elapsed >= 3600, "lean ended before peak: {after:?}");
                break;
            }
        }
    }
    let status = rig.core.calibration_status();
    assert_eq!(status.step_attempt_id, attempt);
    assert_eq!(
        status.step_mounting_lifecycle,
        ResetLifecycle::Done,
        "{status:?}"
    );
    assert_eq!(status.step_mounting_status, StepMountingStatus::Done);
    assert_eq!(status.step_progress.bones[chest], Some(StepIssue::Applied));
    assert!(status.step_applied_yaw_deg[chest].unwrap().abs() < 2.0);
    let q = Basis::try_from_xyzw(rig.mounting().unwrap()).unwrap();
    assert!(
        q.angle_between(Basis::IDENTITY) < 2.0_f32.to_radians(),
        "wrong lean direction: {q:?}"
    );
}

#[test]
fn directed_recovery_ignores_late_acceleration_but_not_a_pose_stream_break() {
    for interrupt_pose in [false, true] {
        let mut rig = Rig::new(0.6, 0.8, 0.2);
        let mut start = None;
        let mut injected = false;
        for t in (20..=12_000).step_by(20) {
            let progress = rig.core.calibration_status().step_progress;
            if progress.motion != StepMotion::Lean || progress.prepare_seconds != 0 {
                rig.lean_frame(t, 0.0);
                continue;
            }
            let elapsed = t - *start.get_or_insert(t);
            if elapsed == 1200 {
                let ch = channel(2, 0);
                let event = if interrupt_pose {
                    WorldInput::Ingress(IngressEvent::ContinuityGap {
                        session: ch.session,
                        channel: Some(ch),
                        dropped_packets: std::num::NonZeroU16::MIN,
                    })
                } else {
                    input(ch, t, t - 260, None, Some(Vector::Y), None)
                };
                rig.advance(t, [event]);
                injected = true;
            }
            let phase = ((elapsed as f32 - 500.0) / 1800.0).clamp(0.0, 1.0);
            rig.lean_frame(t, -0.5 * (std::f32::consts::PI * phase).sin());
            let state = rig.core.calibration_status();
            if state.step_progress.retry != 0
                || state.step_mounting_lifecycle != ResetLifecycle::Running
            {
                break;
            }
        }
        assert!(injected);
        let status = rig.core.calibration_status();
        if interrupt_pose {
            assert_eq!(status.step_progress.retry, 1);
            assert_eq!(
                status.step_progress.bones[Bone::UpperChest.index()],
                Some(StepIssue::Gap)
            );
            assert!(rig.mounting().is_none());
        } else {
            assert_eq!(status.step_mounting_status, StepMountingStatus::Done);
            assert_eq!(status.step_progress.retry, 0);
            assert!(rig.mounting().is_some());
        }
    }
}

#[test]
fn reliable_already_aligned_candidate_completes_mounting() {
    let mut rig = Rig::new(0.0, 0.0, 0.2);
    for t in (20..=10_000).step_by(20) {
        let (s, a) = smooth_step((t as f32 - 1500.0) / 1000.0);
        rig.advance(
            t,
            [
                rig.head(t, s),
                input(
                    channel(2, 0),
                    t,
                    t,
                    Some(Basis::IDENTITY),
                    Some(Vector::new(0.0, 9.81, -a)),
                    None,
                ),
            ],
        );
        if rig.core.calibration_status().step_mounting_lifecycle != ResetLifecycle::Running {
            break;
        }
    }
    let status = rig.core.calibration_status();
    assert_eq!(
        status.step_mounting_lifecycle,
        ResetLifecycle::Done,
        "{status:?}"
    );
    assert_eq!(
        status.step_progress.bones[Bone::UpperChest.index()],
        Some(StepIssue::Applied)
    );
    let q = Basis::try_from_xyzw(rig.mounting().unwrap()).unwrap();
    assert!(q.angle_between(Basis::IDENTITY) < 1e-4);
}

#[test]
fn partial_step_commits_only_reliable_wearables_and_preserves_the_other_mounting() {
    partial_step_with_quiet_chest(300);
}

#[test]
fn guided_step_applies_a_ready_fit_while_a_resting_hid_reports_at_one_hz() {
    partial_step_with_quiet_chest(1000);
}

fn partial_step_with_quiet_chest(interval: u64) -> (Rig, u64, HardwareTrackerId, TrackerKey) {
    let mut rig = Rig::new(-0.55, 0.0, 0.2);
    let weak = channel(3, 0);
    let id = HardwareTrackerId::HidRadioV3 {
        hardware_id: [82; 8],
    };
    rig.advance(
        4,
        [
            open(weak, TransportOrigin::HidV3),
            registered(weak, id.clone(), None),
        ],
    );
    let key = rig
        .core
        .project_overview()
        .trackers
        .iter()
        .find(|row| row.identity == TrackerIdentity::Persistent(id.clone()))
        .unwrap()
        .key;
    rig.advance(
        5,
        [
            command(
                5,
                Command::AssignTracker {
                    tracker: key,
                    bone: Some(Bone::Hip),
                    epoch: ProfileEpoch(0),
                },
            ),
            input(
                weak,
                5,
                5,
                Some(Basis::IDENTITY),
                Some(Vector::new(0.0, 9.81, 0.0)),
                None,
            ),
            rig.head(5, 0.0),
            input(
                channel(2, 0),
                5,
                5,
                Some(Basis::IDENTITY),
                Some(Vector::new(0.0, 9.81, 0.0)),
                None,
            ),
            command(6, Command::Reset(ResetKind::Full)),
            command(7, Command::Reset(ResetKind::MountingStep)),
        ],
    );
    let mut recovery = [None; 2];
    let mut last_chest = 0;
    let mut end = 0;
    for t in (20..=40_000).step_by(20) {
        let step = rig.core.calibration_status().step_progress;
        if step.motion == StepMotion::Lean && step.prepare_seconds == 0 {
            let start = *recovery[usize::from(step.retry)].get_or_insert(t);
            if interval == 1000 && t == start {
                rig.advance(
                    t,
                    [
                        rig.head(t, 0.6),
                        sample(weak, t, 0.0),
                        rest(t, TrackerRestState::Rest),
                    ],
                );
            } else if (t - start) % interval == 20 {
                last_chest = t;
                rig.frame(t, false, Some(weak));
            } else {
                rig.advance(t, [rig.head(t, 0.6), sample(weak, t, 0.0)]);
            }
        } else {
            rig.frame(t, false, Some(weak));
        }
        if rig.core.calibration_status().step_mounting_lifecycle != ResetLifecycle::Running {
            let expected_age = if interval == 1000 {
                401..=1000
            } else {
                201..=400
            };
            assert!(expected_age.contains(&(t - last_chest)));
            end = t;
            break;
        }
    }
    let status = rig.core.calibration_status();
    assert_eq!(
        status.step_mounting_lifecycle,
        ResetLifecycle::Done,
        "{status:?}"
    );
    assert_eq!(status.step_mounting_status, StepMountingStatus::Partial);
    assert_eq!(
        status.step_progress.bones[Bone::UpperChest.index()],
        Some(StepIssue::Applied)
    );
    assert_ne!(
        status.step_progress.bones[Bone::Hip.index()],
        Some(StepIssue::Applied)
    );
    assert!(status.step_applied_yaw_deg[Bone::UpperChest.index()].is_some());
    assert_eq!(status.step_applied_yaw_deg[Bone::Hip.index()], None);
    assert!(
        rig.saved
            .as_ref()
            .unwrap()
            .devices()
            .tracker(&id)
            .unwrap()
            .mounting_reset_orientation
            .is_none()
    );
    (rig, end, id, key)
}

#[test]
fn guided_partial_retry_saves_only_the_missing_tracker() {
    let (mut rig, end, hip, _) = partial_step_with_quiet_chest(300);
    let original = rig.core.calibration_status();
    let chest = rig.mounting();
    let retry = |ticket, attempt_id| command(ticket, Command::RetryUnappliedStep { attempt_id });
    let start = end + 20;
    let out = rig.advance(
        start,
        [
            rig.head(start, 0.6),
            sample(channel(2, 0), start, 0.0),
            sample(channel(3, 0), start, 0.0),
            retry(41, original.step_attempt_id - 1),
            retry(42, original.step_attempt_id),
            retry(43, original.step_attempt_id),
        ],
    );
    for ticket in [41, 43] {
        assert!(
            out.effects
                .iter()
                .any(|effect| matches!(effect, EngineEffect::CommandReply {
            ticket_id, result: Err(CommandError::Precondition(_))
        } if ticket_id.get() == ticket))
        );
    }
    let current = rig.core.calibration_status();
    assert_eq!(current.step_attempt_id, original.step_attempt_id + 1);
    assert_eq!(current.step_mounting_lifecycle, ResetLifecycle::Running);
    assert_eq!(
        current.step_progress.bones[Bone::Hip.index()],
        Some(StepIssue::Pending)
    );
    assert_eq!(
        current.step_progress.bones[Bone::UpperChest.index()],
        Some(StepIssue::Applied)
    );
    for dt in (20..=5000).step_by(20) {
        let t = start + dt;
        let (s, a) = smooth_step((dt as f32 - 1500.0) / 1000.0);
        rig.advance(
            t,
            [
                rig.head(t, 0.6 + s),
                sample(channel(2, 0), t, 0.0),
                input(
                    channel(3, 0),
                    t,
                    t,
                    Some(Basis::IDENTITY),
                    Some(Vector::new(0.0, 9.81, -a)),
                    None,
                ),
            ],
        );
        if rig.core.calibration_status().step_mounting_lifecycle != ResetLifecycle::Running {
            break;
        }
    }
    let result = rig.core.calibration_status();
    assert_eq!(
        result.step_mounting_status,
        StepMountingStatus::Done,
        "{result:?}"
    );
    assert_eq!(
        result.step_progress.bones[Bone::Hip.index()],
        Some(StepIssue::Applied)
    );
    assert_eq!(
        result.step_applied_yaw_deg[Bone::UpperChest.index()],
        original.step_applied_yaw_deg[Bone::UpperChest.index()]
    );
    assert_eq!(rig.mounting(), chest);
    assert!(
        rig.saved
            .as_ref()
            .unwrap()
            .devices()
            .tracker(&hip)
            .unwrap()
            .mounting_reset_orientation
            .is_some()
    );
    let recording = std::iter::from_fn(|| rig.core.take_step_recording())
        .last()
        .unwrap();
    assert_eq!(recording.selected, [Bone::Hip]);
}

#[test]
fn guided_partial_retry_rejects_a_changed_assignment() {
    let (mut rig, end, _, key) = partial_step_with_quiet_chest(300);
    let attempt_id = rig.core.calibration_status().step_attempt_id;
    let out = rig.advance(
        end + 1,
        [
            command(
                41,
                Command::AssignTracker {
                    tracker: key,
                    bone: Some(Bone::UpperWaist),
                    epoch: ProfileEpoch(0),
                },
            ),
            command(42, Command::RetryUnappliedStep { attempt_id }),
        ],
    );
    assert!(
        out.effects
            .iter()
            .any(|effect| matches!(effect, EngineEffect::CommandReply {
        ticket_id, result: Err(CommandError::Precondition(_))
    } if ticket_id.get() == 42))
    );
    assert_eq!(rig.core.calibration_status().step_attempt_id, attempt_id);
}

#[test]
fn weak_motion_does_not_write_or_emit_mounting_feedback() {
    let mut rig = Rig::new(0.4, 0.0, 0.2);
    let before = rig.mounting();
    let feedback = rig.core.project_overview().last_reset;
    for t in (20..=16_000).step_by(20) {
        rig.advance(
            t,
            [
                rig.head(t, 0.0),
                input(
                    channel(2, 0),
                    t,
                    t,
                    Some(Basis::IDENTITY),
                    Some(Vector::new(0.0, 9.81, 0.0)),
                    None,
                ),
            ],
        );
    }
    assert_eq!(
        rig.core.calibration_status().step_mounting_lifecycle,
        ResetLifecycle::Failed
    );
    assert_eq!(rig.mounting(), before);
    assert_eq!(rig.core.project_overview().last_reset, feedback);
}

#[test]
fn cancellation_manual_assignment_and_base_reset_never_commit_step_candidates() {
    for edit in 0..4 {
        let mut rig = Rig::new(0.4, 0.0, 0.2);
        for t in (20..=2000).step_by(20) {
            rig.frame(t, false, None);
        }
        let feedback = rig.core.project_overview().last_reset;
        let cmd = match edit {
            0 => Command::CancelStepMounting,
            1 => Command::ManualMounting {
                tracker: rig.chest,
                mounting: Basis::from_euler_yxz(0.0, -0.3, 0.0).into_space(),
            },
            2 => Command::AssignTracker {
                tracker: rig.chest,
                bone: Some(Bone::Hip),
                epoch: ProfileEpoch(0),
            },
            _ => Command::Reset(ResetKind::Yaw),
        };
        rig.advance(2001, [command(88, cmd)]);
        assert_ne!(
            rig.core.calibration_status().step_mounting_lifecycle,
            ResetLifecycle::Running
        );
        for t in (2020..=5000).step_by(20) {
            rig.frame(t, false, None);
        }
        assert!(rig.mounting().is_none());
        if edit != 3 {
            assert_eq!(rig.core.project_overview().last_reset, feedback);
        }
    }
}

#[test]
fn guided_step_selects_a_quiet_foot_between_reports_without_replaying_its_pose() {
    select_foot_between_reports(TrackerRestState::Rest);
}

#[test]
fn guided_step_waits_for_new_poses_after_a_baselined_foot_starts_moving() {
    select_foot_between_reports(TrackerRestState::NotRest);
}

fn start_foot_between_reports(state: TrackerRestState) -> Rig {
    let mut rig = Rig::new(0.0, 0.0, 0.2);
    let foot = channel(2, 0);
    rig.advance(
        5,
        [
            command(40, Command::CancelStepMounting),
            command(
                41,
                Command::AssignTracker {
                    tracker: rig.chest,
                    bone: Some(Bone::RightFoot),
                    epoch: ProfileEpoch(0),
                },
            ),
            rig.head(5, 0.0),
            sample(foot, 5, 0.0),
            rest(5, TrackerRestState::Rest),
        ],
    );
    rig.core.take_step_recording().unwrap();
    rig.advance(
        714,
        [
            rig.head(714, 0.0),
            command(42, Command::Reset(ResetKind::Full)),
        ],
    );
    rig.advance(1007, [rig.head(1007, 0.0), rest(1007, state)]);
    let status = rig.core.calibration_status();
    assert!(status.step_has_trackers);
    assert!(!status.step_mounting_needs_full);
    rig.advance(1008, [command(43, Command::Reset(ResetKind::MountingStep))]);
    assert_eq!(
        rig.core.calibration_status().step_progress.bones[Bone::RightFoot.index()],
        Some(StepIssue::Pending)
    );
    rig
}

fn select_foot_between_reports(state: TrackerRestState) {
    let mut rig = start_foot_between_reports(state);
    let foot = channel(2, 0);
    for t in (1020..=1720).step_by(20) {
        rig.advance(t, [rig.head(t, 0.0)]);
    }
    rig.advance(1721, [sample(foot, 1721, 0.0)]);
    rig.advance(1722, [command(44, Command::CancelStepMounting)]);
    let recording = rig.core.take_step_recording().unwrap();
    assert_eq!(recording.selected, [Bone::RightFoot]);
    let mut poses = recording.events.iter().filter_map(|event| match event {
        StepEvent::Pose(at, Bone::RightFoot, _) => Some(*at),
        _ => None,
    });
    assert_eq!(poses.next(), Some(ms(1721)));
    assert_eq!(poses.next(), None);
}

#[test]
fn guided_heel_raise_wakes_a_one_hz_foot_but_does_not_bridge_a_lost_stream() {
    for lost in [false, true] {
        let mut rig = start_foot_between_reports(TrackerRestState::Rest);
        let foot = channel(2, 0);
        let mut cue = None;
        let mut active = None;
        for t in (1020..=10_000).step_by(20) {
            let progress = rig.core.calibration_status().step_progress;
            let (distance, _) = smooth_step((t as f32 - 2400.0) / 1000.0);
            let mut events = vec![rig.head(t, distance)];
            if progress.motion == StepMotion::Heels {
                cue.get_or_insert(t);
                if progress.prepare_seconds == 0 {
                    active.get_or_insert(t);
                }
            }
            if lost && t == 3400 {
                events.push(WorldInput::Ingress(IngressEvent::ContinuityGap {
                    session: foot.session,
                    channel: Some(foot),
                    dropped_packets: std::num::NonZeroU16::MIN,
                }));
            } else if let Some(start) = active {
                let phase = ((t - start) as f32 / 1000.0 - 0.5).clamp(0.0, 1.0);
                let pitch = -0.6 * (std::f32::consts::PI * phase).sin();
                let pose = Basis::from_axis_angle(Vector::X, pitch);
                events.push(input(foot, t, t, Some(pose), None, None));
            } else if t <= 3020 || (!lost && t % 1000 == 20) {
                // The leading foot is already planted while the trailing foot catches up.
                events.push(sample(foot, t, 0.0));
            }
            rig.advance(t, events);
            if rig.core.calibration_status().step_mounting_lifecycle != ResetLifecycle::Running {
                break;
            }
        }
        let status = rig.core.calibration_status();
        if lost {
            assert_eq!(cue, None);
            assert_eq!(rig.mounting(), None);
        } else {
            let age = cue.expect("heel raise prompt") - 3020;
            assert!((420..1000).contains(&age), "last foot pose age: {age} ms");
            assert_eq!(status.step_mounting_status, StepMountingStatus::Done);
            assert_eq!(
                status.step_progress.bones[Bone::RightFoot.index()],
                Some(StepIssue::Applied)
            );
            assert!(rig.mounting().is_some());
        }
    }
}

#[test]
fn guided_step_requires_uncontested_hid_rest_to_hold_a_rotation_without_a_baseline() {
    let mut rig = Rig::new(0.0, 0.0, 0.2);
    let fusion = |t, state| {
        firmware(
            t,
            TrackerFirmwareEventKind::FusionRest {
                state,
                backend: FusionBackend::Vqf,
            },
        )
    };
    rig.advance(3, [command(40, Command::CancelStepMounting)]);
    rig.advance(
        302,
        [
            rig.head(302, 0.0),
            command(41, Command::Reset(ResetKind::Full)),
        ],
    );
    assert!(!rig.core.calibration_status().step_has_trackers);
    rig.advance(303, [fusion(303, FusionRestState::RestDetected)]);
    assert!(rig.core.calibration_status().step_has_trackers);
    assert!(rig.core.calibration_status().step_mounting_needs_full);
    rig.advance(
        304,
        [
            rest(304, TrackerRestState::NotRest),
            command(42, Command::Reset(ResetKind::Full)),
        ],
    );
    assert!(!rig.core.calibration_status().step_has_trackers);
    assert!(!rig.core.calibration_status().step_mounting_needs_full);
    rig.advance(305, [rest(305, TrackerRestState::Rest)]);
    rig.advance(306, [fusion(306, FusionRestState::NotRestDetected)]);
    assert!(!rig.core.calibration_status().step_has_trackers);
    rig.advance(1501, [fusion(1501, FusionRestState::RestDetected)]);
    let status = rig.core.calibration_status();
    assert!(status.step_has_trackers);
    assert!(!status.step_has_positional_head);
    rig.advance(1502, [rig.head(1502, 0.0)]);
    assert!(rig.core.calibration_status().step_has_trackers);
    assert!(rig.core.calibration_status().step_mounting_needs_full);
    // Once the 2 s radio watchdog times out the silent tracker, it is no longer eligible.
    rig.advance(2001, [rig.head(2001, 0.0)]);
    assert!(!rig.core.calibration_status().step_has_trackers);
    rig.advance(2002, [sample(channel(2, 0), 2002, 0.0)]);
    rig.advance(
        2200,
        [
            rig.head(2200, 0.0),
            WorldInput::Ingress(IngressEvent::TrackerStatusUpdated {
                channel: channel(2, 0),
                status: TrackerStatus::Active(ActiveStatus::Sleeping),
                completed_rest_calibration: None,
            }),
        ],
    );
    let sleeping_unbaselined = rig.core.calibration_status();
    assert!(sleeping_unbaselined.step_has_trackers);
    assert!(sleeping_unbaselined.step_mounting_needs_full);
    let blocked = rig.advance(
        2201,
        [
            rig.head(2201, 0.0),
            command(43, Command::Reset(ResetKind::MountingStep)),
        ],
    );
    assert!(blocked.effects.iter().any(|effect| matches!(
        effect,
        EngineEffect::CommandReply {
            ticket_id,
            result: Err(CommandError::Precondition("full reset required"))
        } if ticket_id.get() == 43
    )));
}

#[test]
fn step_requires_a_fresh_full_baseline_for_newly_assigned_or_stale_wearables() {
    for stale in [false, true] {
        let mut rig = Rig::new(0.4, 0.0, 0.2);
        rig.advance(4, [command(40, Command::CancelStepMounting)]);
        let ch = channel(3, 0);
        let id = HardwareTrackerId::HidRadioV3 {
            hardware_id: [83; 8],
        };
        rig.advance(
            5,
            [
                open(ch, TransportOrigin::HidV3),
                registered(ch, id.clone(), None),
                sample(ch, 5, 0.0),
            ],
        );
        let key = rig
            .core
            .project_overview()
            .trackers
            .iter()
            .find(|row| row.identity == TrackerIdentity::Persistent(id.clone()))
            .unwrap()
            .key;
        rig.advance(
            6,
            [command(
                41,
                Command::AssignTracker {
                    tracker: key,
                    bone: Some(Bone::Hip),
                    epoch: ProfileEpoch(0),
                },
            )],
        );
        if stale {
            rig.advance(
                300,
                [
                    rig.head(300, 0.0),
                    sample(channel(2, 0), 300, 0.0),
                    command(42, Command::Reset(ResetKind::Full)),
                ],
            );
        }
        let t = if stale { 320 } else { 20 };
        let out = rig.advance(
            t,
            [
                rig.head(t, 0.0),
                sample(channel(2, 0), t, 0.0),
                sample(ch, t, 0.0),
                command(43, Command::Reset(ResetKind::MountingStep)),
            ],
        );
        assert!(out.effects.iter().any(|effect| matches!(effect, EngineEffect::CommandReply { ticket_id, result: Err(CommandError::Precondition("full reset required")) } if ticket_id.get() == 43)));
        assert!(rig.core.calibration_status().step_mounting_needs_full);
    }
}

#[test]
fn head_occlusion_gap_stale_and_reversed_timestamps_fail_without_writes() {
    for fault in 0..4 {
        let mut rig = Rig::new(0.4, 0.0, 0.2);
        for t in (20..=2000).step_by(20) {
            rig.frame(t, false, None);
        }
        let feedback = rig.core.project_overview().last_reset;
        let event = match fault {
            0 => WorldInput::Ingress(IngressEvent::OcclusionChanged {
                channel: channel(1, 0),
                occluded: true,
            }),
            1 => WorldInput::Ingress(IngressEvent::ContinuityGap {
                session: channel(1, 0).session,
                channel: Some(channel(1, 0)),
                dropped_packets: std::num::NonZeroU16::MIN,
            }),
            2 => input(
                channel(1, 0),
                2300,
                2000,
                Some(Basis::IDENTITY),
                None,
                Some([0.0, 1.65, -0.3]),
            ),
            _ => input(
                channel(1, 0),
                2020,
                1980,
                Some(Basis::IDENTITY),
                None,
                Some([0.0, 1.65, -0.3]),
            ),
        };
        rig.advance(if fault == 2 { 2300 } else { 2020 }, [event]);
        let status = rig.core.calibration_status();
        assert_eq!(
            status.step_mounting_lifecycle,
            ResetLifecycle::Failed,
            "{fault}: {status:?}"
        );
        assert_eq!(
            status.step_mounting_status,
            StepMountingStatus::ErrorHeadTracking
        );
        assert!(rig.mounting().is_none());
        assert_eq!(rig.core.project_overview().last_reset, feedback);
    }
}

#[test]
fn stale_quaternion_cannot_be_reused_by_acceleration_only_packets() {
    let mut rig = Rig::new(0.4, 0.0, 0.2);
    for t in (20..=16_000).step_by(20) {
        let (s, a) = smooth_step((t as f32 - 1500.0) / 1000.0);
        rig.advance(
            t,
            [
                rig.head(t, s),
                input(
                    channel(2, 0),
                    t,
                    t,
                    None,
                    Some(Vector::new(0.0, 9.81, -a)),
                    None,
                ),
            ],
        );
    }
    assert_eq!(
        rig.core.calibration_status().step_mounting_lifecycle,
        ResetLifecycle::Failed
    );
    assert!(rig.mounting().is_none());
}

#[test]
fn full_reset_centers_a_quiet_hid_chest_after_a_delayed_wake() {
    let mut rig = Rig::new(0.4, 0.0, 0.2);
    let wake = |t| firmware(t, TrackerFirmwareEventKind::Power(TrackerPowerPhase::Wake));
    let tilted = Basis::from_euler_yxz(1.1, -0.7, 1.4);
    let chest = |t, q| input(channel(2, 0), t, t, Some(q), None, None);
    rig.advance(3, [command(40, Command::CancelStepMounting)]);
    rig.advance(100, [rest(100, TrackerRestState::Rest)]);
    rig.advance(1100, [wake(1100)]);
    for t in [1200, 2200, 3200] {
        rig.advance(t, [chest(t, tilted)]);
    }

    let attitude = |rig: &Rig| {
        let overview = rig.core.project_overview();
        let row = overview
            .trackers
            .iter()
            .find(|r| r.key == rig.chest)
            .unwrap();
        let q = Basis::try_from_xyzw(row.rotation_xyzw.unwrap()).unwrap();
        (
            q,
            row.raw_rotation_deg.unwrap(),
            row.firmware_state.tracker_rest,
        )
    };
    let (before, raw, rest_state) = attitude(&rig);
    assert_eq!(rest_state.unwrap().0, TrackerRestState::Rest);
    assert!(before.angle_between(Basis::IDENTITY) > 0.5);
    for (t, event) in [
        (4000, command(41, Command::Reset(ResetKind::Full))),
        (4200, chest(4200, tilted)),
    ] {
        rig.advance(t, [event]);
        let (q, observed, _) = attitude(&rig);
        assert!(q.angle_between(Basis::IDENTITY) < 0.01, "{t}: {q:?}");
        assert_eq!(observed, raw);
    }
    assert!(!rig.core.calibration_status().step_mounting_needs_full);

    rig.advance(6500, []);
    let moved = Basis::from_euler_yxz(-0.8, 0.3, -0.5);
    rig.advance(6600, [chest(6600, moved)]);
    rig.advance(6700, [wake(6700)]);
    let (recovered, moved_raw, rest_state) = attitude(&rig);
    assert!(rest_state.is_none());
    assert!(recovered.angle_between(Basis::IDENTITY) > 0.5);
    rig.advance(7300, [command(42, Command::Reset(ResetKind::Full))]);
    let (centered, observed, _) = attitude(&rig);
    assert!(centered.angle_between(Basis::IDENTITY) < 0.01);
    assert_eq!(observed, moved_raw);
}

#[test]
fn full_reset_centers_quiet_feet_between_hid_reports() {
    let mut rig = Rig::new(0.4, 0.0, 0.2);
    let left = channel(2, 0);
    let right = channel(3, 0);
    let id = HardwareTrackerId::HidRadioV3 {
        hardware_id: [83; 8],
    };
    rig.advance(
        3,
        [
            command(40, Command::CancelStepMounting),
            open(right, TransportOrigin::HidV3),
            registered(right, id.clone(), None),
        ],
    );
    let right_key = rig
        .core
        .project_overview()
        .trackers
        .iter()
        .find(|row| row.identity == TrackerIdentity::Persistent(id.clone()))
        .unwrap()
        .key;
    let assign = |ticket, tracker, bone| {
        command(
            ticket,
            Command::AssignTracker {
                tracker,
                bone: Some(bone),
                epoch: ProfileEpoch(0),
            },
        )
    };
    rig.advance(
        4,
        [
            assign(41, rig.chest, Bone::LeftFoot),
            assign(42, right_key, Bone::RightFoot),
        ],
    );
    let initial = [45.0, -8.0];
    let feet = |t, [l, r]: [f32; 2]| {
        [
            sample(left, t, l.to_radians()),
            sample(right, t, r.to_radians()),
        ]
    };
    for t in [400, 480, 560] {
        rig.advance(t, feet(t, initial));
    }
    rig.advance(600, [rest(600, TrackerRestState::Rest)]);
    let foot_state = |rig: &Rig, [l, r]: [f32; 2], centered: bool| {
        let overview = rig.core.project_overview();
        [(Bone::LeftFoot, l), (Bone::RightFoot, r)].map(|(bone, raw)| {
            let row = overview
                .trackers
                .iter()
                .find(|row| row.assigned_bone == Some(bone))
                .unwrap();
            let yaw = if centered { 0.0 } else { raw };
            assert_eq!(row.raw_rotation_deg.unwrap()[1], raw, "{bone:?}");
            assert_eq!(row.rotation_deg.unwrap()[1], yaw, "{bone:?}");
            let q = Basis::try_from_xyzw(row.rotation_xyzw.unwrap()).unwrap();
            let expected = Basis::from_euler_yxz(0.0, yaw.to_radians(), 0.0);
            assert!(q.angle_between(expected) < 0.01, "{bone:?}: {q:?}");
            row.mounting_orientation
        })
    };
    let mounting = foot_state(&rig, initial, false);
    for (ticket, t) in [(43, 840), (44, 920)] {
        let out = rig.advance(
            t,
            [
                rig.head(t, 0.0),
                command(ticket, Command::Reset(ResetKind::Full)),
            ],
        );
        for bone in [Bone::LeftFoot, Bone::RightFoot] {
            let q = out.poses.last().unwrap().bones[bone.index()].rotation;
            assert!(
                q.project_yaw().angle_between(Rotation::IDENTITY) < 0.01,
                "{bone:?}: {q:?}"
            );
        }
        assert_eq!(foot_state(&rig, initial, true), mounting);
    }
    rig.advance(1000, feet(1000, initial));
    assert_eq!(foot_state(&rig, initial, true), mounting);

    rig.advance(1300, [rest(1300, TrackerRestState::NotRest)]);
    let moved = [0.0, 46.0];
    rig.advance(1400, feet(1400, [0.0, 0.0]));
    rig.advance(1480, feet(1480, [0.0, 23.0]));
    rig.advance(1560, feet(1560, moved));
    rig.advance(
        1840,
        [
            rig.head(1840, 0.0),
            command(45, Command::Reset(ResetKind::Full)),
        ],
    );
    assert_eq!(foot_state(&rig, moved, true), mounting);
    rig.advance(1900, feet(1900, moved));
    assert_eq!(foot_state(&rig, moved, true), mounting);

    rig.advance(2300, feet(2300, initial));
    rig.advance(
        3700,
        [
            rest(3700, TrackerRestState::Rest),
            firmware(
                3700,
                TrackerFirmwareEventKind::FusionRest {
                    state: FusionRestState::NotRestDetected,
                    backend: FusionBackend::Vqf,
                },
            ),
            input(
                left,
                3700,
                3700,
                None,
                Some(Vector::new(4.0, 9.81, 0.0)),
                None,
            ),
        ],
    );
    rig.advance(
        3800,
        [
            rig.head(3800, 0.0),
            command(46, Command::Reset(ResetKind::Full)),
        ],
    );
    assert_eq!(foot_state(&rig, initial, true), mounting);

    rig.advance(4100, feet(4100, moved));
    rig.advance(
        5601,
        [
            rig.head(5601, 0.0),
            command(47, Command::Reset(ResetKind::Full)),
        ],
    );
    rig.advance(5700, feet(5700, initial));
    assert_eq!(foot_state(&rig, initial, true), mounting);
}

#[test]
fn full_neutral_reference_averages_recent_raw_rotations() {
    let mut rig = Rig::new(0.0, 0.0, 0.2);
    rig.advance(3, [command(90, Command::CancelStepMounting)]);
    for t in (20..=320).step_by(20) {
        let pitch: f32 = if t % 40 == 0 { 1.5 } else { -1.5 };
        rig.advance(
            t,
            [
                rig.head(t, 0.0),
                input(
                    channel(2, 0),
                    t,
                    t,
                    Some(Basis::from_euler_yxz(pitch.to_radians(), 0.0, 0.0)),
                    None,
                    None,
                ),
            ],
        );
    }
    rig.advance(321, [command(91, Command::Reset(ResetKind::Full))]);
    let attitude = rig
        .saved
        .as_ref()
        .unwrap()
        .devices()
        .tracker(&chest_id())
        .unwrap()
        .full_reset_attitude
        .unwrap();
    let q = Basis::try_from_xyzw(attitude).unwrap();
    assert!(
        q.angle_between(Basis::IDENTITY) < 0.3_f32.to_radians(),
        "neutral reference followed the final packet: {q:?}"
    );
}

#[test]
fn step_after_full_reset_uses_quiet_hid_history_while_fusion_still_reports_motion() {
    use dangofbt_solver::StepMountingAlgorithm;

    for (name, algorithm) in [
        ("quick", StepMountingAlgorithm::Quick),
        ("enhanced", StepMountingAlgorithm::Enhanced),
        ("classic", StepMountingAlgorithm::Classic),
    ] {
        let allow_hold = algorithm != StepMountingAlgorithm::Classic;
        for (turn, acceleration, age, gap, safe) in [
            (0.02, 0.04, 750, false, allow_hold),
            (0.02, 0.04, 1500, false, allow_hold),
            (0.02, 0.04, 750, true, false),
            (0.3, 0.04, 750, false, false),
            (0.02, 1.5, 750, false, false),
            (0.02, 0.04, 1501, false, false),
        ] {
            let mut rig = Rig::new(0.0, 0.0, 0.2);
            let chest = channel(2, 0);
            rig.advance(
                4,
                [
                    command(40, Command::CancelStepMounting),
                    command(
                        41,
                        Command::SetEngineSetting {
                            key: "stepMountingAlgorithm".into(),
                            json: format!("\"{name}\"").into(),
                        },
                    ),
                    rest(3, TrackerRestState::NotRest),
                    firmware(
                        4,
                        TrackerFirmwareEventKind::FusionRest {
                            state: FusionRestState::NotRestDetected,
                            backend: FusionBackend::Vqf,
                        },
                    ),
                ],
            );
            rig.advance(100, [sample(chest, 100, 0.4)]);
            let pose = Basis::from_euler_yxz(0.0, 0.4 + turn, 0.0);
            rig.advance(
                1100,
                [input(
                    chest,
                    1100,
                    1100,
                    Some(pose),
                    Some(Vector::new(acceleration, 0.0, 0.0)),
                    None,
                )],
            );
            if gap {
                rig.advance(
                    1400,
                    [WorldInput::Ingress(IngressEvent::ContinuityGap {
                        session: chest.session,
                        channel: Some(chest),
                        dropped_packets: std::num::NonZeroU16::MIN,
                    })],
                );
            }
            let reset = 1100 + age;
            rig.advance(
                reset,
                [
                    rig.head(reset, 0.0),
                    command(42, Command::Reset(ResetKind::Full)),
                ],
            );
            let t = reset + 20;
            if safe {
                let status = rig.core.calibration_status();
                assert!(status.step_has_trackers && !status.step_mounting_needs_full);
            }
            if !safe || age == 750 {
                rig.advance(t, [input(chest, t, t, Some(pose), None, None)]);
            }
            let status = rig.core.calibration_status();
            assert!(status.step_has_trackers);
            assert_eq!(status.step_mounting_needs_full, !safe);
            let start = rig.advance(
                t + 1,
                [command(43, Command::Reset(ResetKind::MountingStep))],
            );
            assert!(start.effects.iter().any(|effect| matches!(
                effect,
                EngineEffect::CommandReply { ticket_id, result } if ticket_id.get() == 43
                    && matches!((safe, result),
                        (true, Ok(_)) | (false, Err(CommandError::Precondition("full reset required"))))
            )));
            if safe {
                let status = rig.core.calibration_status();
                assert_eq!(status.step_mounting_lifecycle, ResetLifecycle::Running);
                assert_eq!(status.step_progress.algorithm, algorithm);
                assert!(status.step_progress.bones[Bone::UpperChest.index()].is_some());
            }
        }
    }
}

#[test]
fn low_rate_quiet_hid_tracker_without_rest_report_seeds_step_baseline_on_full_reset() {
    let mut rig = Rig::new(0.0, 0.0, 0.2);
    let legacy = channel(4, 0);
    let id = HardwareTrackerId::HidRadio {
        wireless_addr: [9; 6],
    };
    rig.advance(
        3,
        [
            command(92, Command::CancelStepMounting),
            open(legacy, TransportOrigin::HidLegacy),
            registered(legacy, id.clone(), None),
        ],
    );
    let legacy_key = rig
        .core
        .project_overview()
        .trackers
        .iter()
        .find(|row| row.identity == TrackerIdentity::Persistent(id.clone()))
        .unwrap()
        .key;
    rig.advance(
        4,
        [command(
            93,
            Command::AssignTracker {
                tracker: legacy_key,
                bone: Some(Bone::LeftFoot),
                epoch: ProfileEpoch(0),
            },
        )],
    );

    // Moving low-rate legacy HID tracker (> 4 deg shift) must NOT seed the baseline.
    let quiet_pose = Basis::from_euler_yxz(0.0, 25.0_f32.to_radians(), 0.0);
    let moved_pose = Basis::from_euler_yxz(0.0, 35.0_f32.to_radians(), 0.0);
    rig.advance(
        100,
        [
            rig.head(100, 0.0),
            input(legacy, 100, 100, Some(quiet_pose), None, None),
        ],
    );
    rig.advance(
        450,
        [
            rig.head(450, 0.0),
            input(legacy, 450, 450, Some(moved_pose), None, None),
        ],
    );
    rig.advance(
        700,
        [
            rig.head(700, 0.0),
            command(94, Command::Reset(ResetKind::Full)),
        ],
    );
    rig.advance(
        710,
        [
            rig.head(710, 0.0),
            command(95, Command::Reset(ResetKind::MountingStep)),
        ],
    );
    assert_eq!(
        rig.core.calibration_status().step_progress.bones[Bone::LeftFoot.index()],
        None,
        "moving low-rate legacy HID tracker must not seed Step Mounting baseline"
    );
    rig.advance(720, [command(96, Command::CancelStepMounting)]);

    // Low-rate (350 ms interval) quiet legacy HID tracker without firmware rest report seeds cleanly
    // even when Full Reset lands 250 ms after the last packet (past MAX_SENSOR_AGE).
    rig.advance(
        2100,
        [
            rig.head(2100, 0.0),
            input(legacy, 2100, 2100, Some(moved_pose), None, None),
        ],
    );
    rig.advance(
        2450,
        [
            rig.head(2450, 0.0),
            input(legacy, 2450, 2450, Some(moved_pose), None, None),
        ],
    );
    rig.advance(
        2700,
        [
            rig.head(2700, 0.0),
            command(97, Command::Reset(ResetKind::Full)),
        ],
    );
    rig.advance(
        2710,
        [
            rig.head(2710, 0.0),
            command(98, Command::Reset(ResetKind::MountingStep)),
        ],
    );
    assert!(
        rig.core.calibration_status().step_progress.bones[Bone::LeftFoot.index()].is_some(),
        "quiet low-rate legacy HID tracker should seed Step Mounting baseline on Full Reset"
    );
}

#[test]
fn full_reset_seeds_step_baseline_for_sleeping_resting_and_post_yaw_wearables() {
    let mut rig = Rig::new(0.0, 0.0, 0.2);
    let chest = channel(2, 0);
    let tilted = Basis::from_euler_yxz(0.5, -0.4, 0.3);
    rig.advance(3, [command(100, Command::CancelStepMounting)]);

    rig.advance(
        100,
        [
            rig.head(100, 0.0),
            input(chest, 100, 100, Some(tilted), None, None),
        ],
    );
    rig.advance(
        2500,
        [
            rig.head(2500, 0.0),
            WorldInput::Ingress(IngressEvent::TrackerStatusUpdated {
                channel: chest,
                status: TrackerStatus::Active(ActiveStatus::Sleeping),
                completed_rest_calibration: None,
            }),
        ],
    );
    rig.advance(
        2600,
        [
            rig.head(2600, 0.0),
            command(101, Command::Reset(ResetKind::Full)),
        ],
    );
    let woken_pose = Basis::from_euler_yxz(0.52, -0.4, 0.3);
    rig.advance(
        2900,
        [
            rig.head(2900, 0.0),
            input(chest, 2900, 2900, Some(woken_pose), None, None),
        ],
    );
    assert!(
        !rig.core.calibration_status().step_mounting_needs_full,
        "waking a WoM-sleeping tracker after Full Reset must not require another Full Reset"
    );
    let out = rig.advance(
        2910,
        [
            rig.head(2910, 0.0),
            input(chest, 2910, 2910, Some(woken_pose), None, None),
            command(102, Command::Reset(ResetKind::MountingStep)),
        ],
    );
    assert!(
        out.effects.iter().any(|effect| matches!(
            effect,
            EngineEffect::CommandReply {
                ticket_id,
                result: Ok(_)
            } if ticket_id.get() == 102
        )),
        "MountingStep should start cleanly after a sleeping tracker wakes"
    );
    rig.advance(2920, [command(103, Command::CancelStepMounting)]);

    rig.advance(
        3100,
        [
            rig.head(3100, 0.0),
            input(chest, 3100, 3100, Some(tilted), None, None),
            rest(3100, TrackerRestState::Rest),
        ],
    );
    for t in [4000, 5000] {
        rig.advance(
            t,
            [
                rig.head(t, 0.0),
                WorldInput::Ingress(IngressEvent::Telemetry {
                    channel: chest,
                    captured_at: CaptureTime(ms(t)),
                    battery_pct: Some(85.0),
                    volts: Some(4.0),
                    temp_c: Some(30.0),
                    rssi_dbm: Some(-55),
                }),
            ],
        );
    }
    rig.advance(
        5200,
        [
            rig.head(5200, 0.0),
            command(104, Command::Reset(ResetKind::Full)),
        ],
    );
    rig.advance(
        5500,
        [
            rig.head(5500, 0.0),
            input(chest, 5500, 5500, Some(woken_pose), None, None),
        ],
    );
    assert!(
        !rig.core.calibration_status().step_mounting_needs_full,
        "resting HID tracker kept alive by telemetry past 1.5s must keep its Full Reset baseline"
    );

    rig.advance(
        6000,
        [
            rig.head(6000, 0.0),
            rest(6000, TrackerRestState::NotRest),
            input(
                chest,
                6000,
                6000,
                Some(tilted),
                Some(Vector::new(0.05, 0.02, 0.01)),
                None,
            ),
        ],
    );
    rig.advance(
        6200,
        [
            rig.head(6200, 0.0),
            input(
                chest,
                6200,
                6200,
                Some(tilted),
                Some(Vector::new(0.03, 0.01, 0.02)),
                None,
            ),
        ],
    );
    rig.advance(
        6350,
        [
            rig.head(6350, 0.0),
            input(
                chest,
                6350,
                6350,
                None,
                Some(Vector::new(0.02, 0.02, 0.01)),
                None,
            ),
        ],
    );
    rig.advance(
        6500,
        [
            rig.head(6500, 0.0),
            command(105, Command::Reset(ResetKind::Full)),
        ],
    );
    rig.advance(
        6700,
        [
            rig.head(6700, 0.0),
            input(chest, 6700, 6700, Some(woken_pose), None, None),
        ],
    );
    assert!(
        !rig.core.calibration_status().step_mounting_needs_full,
        "quiet multi-sample tracker with NotRest and quiet accel must seed Full Reset baseline"
    );

    rig.advance(
        6800,
        [
            rig.head(6800, 0.35),
            input(chest, 6800, 6800, Some(woken_pose), None, None),
            command(106, Command::Reset(ResetKind::Yaw)),
        ],
    );
    assert!(
        !rig.core.calibration_status().step_mounting_needs_full,
        "Yaw Reset after Full Reset should preserve the Step Mounting baseline"
    );

    let moving_pose = Basis::from_euler_yxz(0.5, 0.25, 0.3);
    let settled_pose = Basis::from_euler_yxz(0.5, 0.0, 0.3);
    rig.advance(
        7000,
        [
            rig.head(7000, 0.0),
            rest(7000, TrackerRestState::NotRest),
            input(chest, 7000, 7000, Some(moving_pose), None, None),
        ],
    );
    rig.advance(
        7300,
        [
            rig.head(7300, 0.0),
            input(chest, 7300, 7300, Some(settled_pose), None, None),
        ],
    );
    rig.advance(
        7550,
        [
            rig.head(7550, 0.0),
            input(chest, 7550, 7550, Some(settled_pose), None, None),
        ],
    );
    rig.advance(
        7850,
        [
            rig.head(7850, 0.0),
            command(107, Command::Reset(ResetKind::Full)),
        ],
    );
    rig.advance(
        8000,
        [
            rig.head(8000, 0.0),
            input(chest, 8000, 8000, Some(settled_pose), None, None),
        ],
    );
    assert!(
        !rig.core.calibration_status().step_mounting_needs_full,
        "trailing quiet hold after settling into Full Reset stance must seed Step Mounting baseline"
    );

    rig.advance(
        8100,
        [
            rig.head(8100, 0.0),
            firmware(
                8100,
                TrackerFirmwareEventKind::Power(TrackerPowerPhase::Boot),
            ),
            input(chest, 8100, 8100, Some(settled_pose), None, None),
        ],
    );
    assert!(
        rig.core.calibration_status().step_mounting_needs_full,
        "mid-session reboot must invalidate Step Mounting baseline"
    );

    rig.advance(
        8200,
        [
            rig.head(8200, 0.0),
            input(chest, 8200, 8200, Some(settled_pose), None, None),
            command(108, Command::Reset(ResetKind::Full)),
        ],
    );
    assert!(!rig.core.calibration_status().step_mounting_needs_full);
    rig.advance(
        8250,
        [WorldInput::Ingress(IngressEvent::SessionClosed {
            session: chest.session,
        })],
    );
    rig.advance(
        8300,
        [
            rig.head(8300, 0.0),
            open(chest, TransportOrigin::HidV3),
            registered(chest, chest_id(), None),
            input(chest, 8300, 8300, Some(settled_pose), None, None),
        ],
    );
    assert!(
        rig.core.calibration_status().step_mounting_needs_full,
        "detached and reconnected tracker must invalidate Step Mounting baseline"
    );

    rig.advance(
        8400,
        [
            rig.head(8400, 0.0),
            input(chest, 8400, 8400, Some(settled_pose), None, None),
            command(
                109,
                Command::SetEngineSetting {
                    key: "yawResetSmoothTime".into(),
                    json: "0.5".into(),
                },
            ),
            command(110, Command::Reset(ResetKind::Full)),
        ],
    );
    let drifted_pose = Basis::from_euler_yxz(0.5, 0.4, 0.3);
    rig.advance(
        8450,
        [
            rig.head(8450, 0.0),
            input(chest, 8450, 8450, Some(drifted_pose), None, None),
            command(111, Command::Reset(ResetKind::Yaw)),
        ],
    );
    let start_out = rig.advance(
        8500,
        [
            rig.head(8500, 0.0),
            input(chest, 8500, 8500, Some(drifted_pose), None, None),
            command(112, Command::Reset(ResetKind::MountingStep)),
        ],
    );
    assert!(start_out.effects.iter().any(|effect| matches!(
        effect,
        EngineEffect::CommandReply {
            ticket_id,
            result: Ok(_)
        } if ticket_id.get() == 112
    )));
    let spare = channel(9, 0);
    let spare_id = HardwareTrackerId::HidRadioV3 {
        hardware_id: [99; 8],
    };
    rig.advance(
        8510,
        [
            rig.head(8510, 0.0),
            input(chest, 8510, 8510, Some(drifted_pose), None, None),
            open(spare, TransportOrigin::HidV3),
            registered(spare, spare_id, None),
        ],
    );
    rig.advance(
        8515,
        [
            rig.head(8515, 0.0),
            input(chest, 8515, 8515, Some(drifted_pose), None, None),
            WorldInput::Ingress(IngressEvent::SessionClosed {
                session: spare.session,
            }),
        ],
    );
    for t in [8520, 8560, 8600] {
        rig.advance(
            t,
            [
                rig.head(t, 0.0),
                input(chest, t, t, Some(drifted_pose), None, None),
            ],
        );
    }
    assert_eq!(
        rig.core.calibration_status().step_mounting_lifecycle,
        ResetLifecycle::Running,
        "settling active yaw_smoothing and detaching an unrelated tracker must keep Step Mounting running"
    );
}

#[test]
fn step_selects_resting_and_legacy_quiet_hid_trackers_past_stationary_hold_in_enhanced_and_quick() {
    for algorithm in ["enhanced", "quick"] {
        let mut rig = Rig::new(0.4, 0.0, 0.2);
        let legacy = channel(4, 0);
        let legacy_id = HardwareTrackerId::HidRadio {
            wireless_addr: [0x11, 0x22, 0x33, 0x44, 0x55, 0x66],
        };
        rig.advance(
            3,
            [
                command(40, Command::CancelStepMounting),
                command(
                    41,
                    Command::SetEngineSetting {
                        key: "stepMountingAlgorithm".into(),
                        json: format!("\"{algorithm}\"").into(),
                    },
                ),
                open(legacy, TransportOrigin::HidLegacy),
                registered(legacy, legacy_id.clone(), None),
            ],
        );
        let legacy_key = rig
            .core
            .project_overview()
            .trackers
            .iter()
            .find(|row| row.identity == TrackerIdentity::Persistent(legacy_id.clone()))
            .unwrap()
            .key;
        rig.advance(
            4,
            [command(
                42,
                Command::AssignTracker {
                    tracker: legacy_key,
                    bone: Some(Bone::RightFoot),
                    epoch: ProfileEpoch(0),
                },
            )],
        );

        let telemetry = |ch, t| {
            WorldInput::Ingress(IngressEvent::Telemetry {
                channel: ch,
                captured_at: CaptureTime(ms(t)),
                battery_pct: Some(0.8),
                volts: Some(3.9),
                temp_c: Some(30.0),
                rssi_dbm: Some(-50),
            })
        };

        // Establish quiet poses on both the resting V3 tracker and a standard legacy HID tracker
        // without firmware rest events, then keep both alive via telemetry for > 3 s before Full Reset.
        let pose = Basis::IDENTITY;
        for t in [100, 350] {
            rig.advance(
                t,
                [
                    rig.head(t, 0.0),
                    input(channel(2, 0), t, t, Some(pose), None, None),
                    input(legacy, t, t, Some(pose), None, None),
                ],
            );
        }
        rig.advance(360, [rest(360, TrackerRestState::Rest)]);
        for t in [1300, 2300, 3300] {
            rig.advance(
                t,
                [
                    rig.head(t, 0.0),
                    telemetry(channel(2, 0), t),
                    telemetry(legacy, t),
                ],
            );
        }
        rig.advance(
            3500,
            [
                rig.head(3500, 0.0),
                command(43, Command::Reset(ResetKind::Full)),
            ],
        );

        // Keep both trackers quiet with telemetry past 1.5 s again before starting Step Mounting.
        for t in [4500, 5500, 6500] {
            rig.advance(
                t,
                [
                    rig.head(t, 0.0),
                    telemetry(channel(2, 0), t),
                    telemetry(legacy, t),
                ],
            );
        }
        let before_start = rig.core.calibration_status();
        assert!(before_start.step_has_trackers, "{algorithm}");
        assert!(!before_start.step_mounting_needs_full, "{algorithm}");

        let start = rig.advance(
            6700,
            [
                rig.head(6700, 0.0),
                command(44, Command::Reset(ResetKind::MountingStep)),
            ],
        );
        assert!(
            start.effects.iter().any(|effect| matches!(
                effect,
                EngineEffect::CommandReply {
                    ticket_id,
                    result: Ok(_)
                } if ticket_id.get() == 44
            )),
            "{algorithm}: MountingStep should start with quiet/resting HID trackers past 1.5 s"
        );
        let started = rig.core.calibration_status();
        assert_eq!(
            started.step_progress.bones[Bone::UpperChest.index()],
            Some(StepIssue::Pending),
            "{algorithm}: resting V3 tracker must appear in pre-step checklist"
        );
        assert_eq!(
            started.step_progress.bones[Bone::RightFoot.index()],
            Some(StepIssue::Pending),
            "{algorithm}: quiet legacy HID tracker without rest events must appear in pre-step checklist"
        );

        // Step once with chest moving while right foot stays quiet; verify chest still commits
        // even in Quick mode when its final rotation settles past 200 ms.
        for dt in (20..=4500).step_by(20) {
            let t = 6700 + dt;
            let (s, a) = smooth_step((dt as f32 - 1500.0) / 1000.0);
            let mut events = vec![rig.head(t, s)];
            if dt % 1000 == 0 {
                events.push(telemetry(legacy, t));
            }
            if dt <= 2800 || algorithm == "enhanced" {
                events.push(input(
                    channel(2, 0),
                    t,
                    t,
                    Some(pose),
                    Some(Vector::new(0.0, 9.81, -a)),
                    None,
                ));
            } else if dt % 500 == 0 {
                events.push(telemetry(channel(2, 0), t));
            }
            rig.advance(t, events);
            if rig.core.calibration_status().step_mounting_lifecycle != ResetLifecycle::Running {
                break;
            }
        }
        let finished = rig.core.calibration_status();
        assert_eq!(
            finished.step_mounting_lifecycle,
            ResetLifecycle::Done,
            "{algorithm}: {finished:?}"
        );
        assert!(
            matches!(
                finished.step_progress.bones[Bone::UpperChest.index()],
                Some(StepIssue::Applied | StepIssue::AppliedEstimate)
            ),
            "{algorithm}: solved HID tracker must still commit when quiet at completion: {finished:?}"
        );
    }
}

#[test]
fn step_selects_baselined_sleeping_hid_tracker_and_applies_after_wake() {
    let mut rig = Rig::new(0.4, 0.0, 0.2);
    let chest = channel(2, 0);
    rig.advance(3, [command(50, Command::CancelStepMounting)]);
    rig.advance(
        100,
        [
            rig.head(100, 0.0),
            input(chest, 100, 100, Some(Basis::IDENTITY), None, None),
        ],
    );
    rig.advance(
        2500,
        [
            rig.head(2500, 0.0),
            WorldInput::Ingress(IngressEvent::TrackerStatusUpdated {
                channel: chest,
                status: TrackerStatus::Active(ActiveStatus::Sleeping),
                completed_rest_calibration: None,
            }),
        ],
    );
    rig.advance(
        2600,
        [
            rig.head(2600, 0.0),
            command(51, Command::Reset(ResetKind::Full)),
        ],
    );

    // Start Step Mounting while the baselined HID tracker is still in WoM sleep.
    let status = rig.core.calibration_status();
    assert!(status.step_has_trackers);
    assert!(!status.step_mounting_needs_full);
    let start = rig.advance(
        5000,
        [
            rig.head(5000, 0.0),
            command(52, Command::Reset(ResetKind::MountingStep)),
        ],
    );
    assert!(start.effects.iter().any(|effect| matches!(
        effect,
        EngineEffect::CommandReply {
            ticket_id,
            result: Ok(_)
        } if ticket_id.get() == 52
    )));
    assert_eq!(
        rig.core.calibration_status().step_progress.bones[Bone::UpperChest.index()],
        Some(StepIssue::Pending),
        "baselined sleeping HID tracker must appear in pre-step checklist"
    );

    // Hold still briefly while still sleeping, then wake up on movement and complete calibration.
    for t in (5020..=5500).step_by(20) {
        rig.advance(t, [rig.head(t, 0.0)]);
    }
    for dt in (20..=5000).step_by(20) {
        let t = 5500 + dt;
        let (s, a) = smooth_step((dt as f32 - 1000.0) / 1000.0);
        rig.advance(
            t,
            [
                rig.head(t, s),
                input(
                    chest,
                    t,
                    t,
                    Some(Basis::IDENTITY),
                    Some(Vector::new(0.0, 9.81, -a)),
                    None,
                ),
            ],
        );
        if rig.core.calibration_status().step_mounting_lifecycle != ResetLifecycle::Running {
            break;
        }
    }
    let finished = rig.core.calibration_status();
    assert_eq!(
        finished.step_mounting_lifecycle,
        ResetLifecycle::Done,
        "{finished:?}"
    );
    assert_eq!(finished.step_mounting_status, StepMountingStatus::Done);
    assert_eq!(
        finished.step_progress.bones[Bone::UpperChest.index()],
        Some(StepIssue::Applied)
    );
}

#[test]
fn step_single_sample_telemetry_quiet_legacy_hid_seeds_baseline_and_enters_checklist() {
    let mut rig = Rig::new(0.0, 0.0, 0.2);
    let legacy = channel(4, 0);
    let legacy_id = HardwareTrackerId::HidRadio {
        wireless_addr: [0x21, 0x22, 0x23, 0x24, 0x25, 0x26],
    };
    rig.advance(
        3,
        [
            command(60, Command::CancelStepMounting),
            open(legacy, TransportOrigin::HidLegacy),
            registered(legacy, legacy_id.clone(), None),
        ],
    );
    let legacy_key = rig
        .core
        .project_overview()
        .trackers
        .iter()
        .find(|row| row.identity == TrackerIdentity::Persistent(legacy_id.clone()))
        .unwrap()
        .key;
    rig.advance(
        4,
        [command(
            61,
            Command::AssignTracker {
                tracker: legacy_key,
                bone: Some(Bone::RightFoot),
                epoch: ProfileEpoch(0),
            },
        )],
    );

    let telemetry = |ch, t| {
        WorldInput::Ingress(IngressEvent::Telemetry {
            channel: ch,
            captured_at: CaptureTime(ms(t)),
            battery_pct: Some(0.8),
            volts: Some(3.9),
            temp_c: Some(30.0),
            rssi_dbm: Some(-50),
        })
    };

    // Standard SlimeNRF sends a single rotation sample at startup, then only 1 Hz telemetry.
    rig.advance(
        100,
        [
            rig.head(100, 0.0),
            input(channel(2, 0), 100, 100, Some(Basis::IDENTITY), None, None),
            input(legacy, 100, 100, Some(Basis::IDENTITY), None, None),
        ],
    );
    for t in [1100, 2100, 3100] {
        rig.advance(
            t,
            [
                rig.head(t, 0.0),
                telemetry(channel(2, 0), t),
                telemetry(legacy, t),
            ],
        );
    }
    rig.advance(
        3200,
        [
            rig.head(3200, 0.0),
            command(62, Command::Reset(ResetKind::Full)),
        ],
    );
    for t in [4200, 5200] {
        rig.advance(
            t,
            [
                rig.head(t, 0.0),
                telemetry(channel(2, 0), t),
                telemetry(legacy, t),
            ],
        );
    }
    let start = rig.advance(
        5400,
        [
            rig.head(5400, 0.0),
            command(63, Command::Reset(ResetKind::MountingStep)),
        ],
    );
    assert!(start.effects.iter().any(|effect| matches!(
        effect,
        EngineEffect::CommandReply {
            ticket_id,
            result: Ok(_)
        } if ticket_id.get() == 63
    )));
    let started = rig.core.calibration_status();
    assert_eq!(
        started.step_progress.bones[Bone::UpperChest.index()],
        Some(StepIssue::Pending)
    );
    assert_eq!(
        started.step_progress.bones[Bone::RightFoot.index()],
        Some(StepIssue::Pending),
        "single-sample telemetry-quiet legacy HID tracker must enter pre-step checklist"
    );
}

#[test]
fn step_rebooted_hid_tracker_cannot_reuse_pre_reboot_rotation_or_commit_stale_result() {
    let mut rig = Rig::new(0.4, 0.0, 0.2);
    let chest = channel(2, 0);
    let hip = channel(2, 1);
    let hip_id = HardwareTrackerId::HidRadioV3 {
        hardware_id: [85; 8],
    };
    rig.advance(
        3,
        [
            command(70, Command::CancelStepMounting),
            registered(hip, hip_id.clone(), None),
        ],
    );
    let hip_key = rig
        .core
        .project_overview()
        .trackers
        .iter()
        .find(|row| row.identity == TrackerIdentity::Persistent(hip_id.clone()))
        .unwrap()
        .key;
    rig.advance(
        4,
        [command(
            71,
            Command::AssignTracker {
                tracker: hip_key,
                bone: Some(Bone::Hip),
                epoch: ProfileEpoch(0),
            },
        )],
    );

    let telemetry = |ch, t| {
        WorldInput::Ingress(IngressEvent::Telemetry {
            channel: ch,
            captured_at: CaptureTime(ms(t)),
            battery_pct: Some(0.8),
            volts: Some(3.9),
            temp_c: Some(30.0),
            rssi_dbm: Some(-50),
        })
    };
    let boot = |ch, t, nonce| {
        WorldInput::Ingress(IngressEvent::TrackerEvent {
            channel: ch,
            captured_at: CaptureTime(ms(t)),
            event: TrackerFirmwareEvent {
                source: TrackerEventSource::Tracker,
                boot_nonce: nonce,
                event_seq: 1,
                kind: TrackerFirmwareEventKind::Power(TrackerPowerPhase::Boot),
            },
        })
    };

    // Part A: pre-reboot rotation history cannot seed a Full baseline after Power(Boot) until a
    // post-boot rotation sample arrives.
    for t in [100, 350] {
        rig.advance(
            t,
            [
                rig.head(t, 0.0),
                input(chest, t, t, Some(Basis::IDENTITY), None, None),
                input(hip, t, t, Some(Basis::IDENTITY), None, None),
            ],
        );
    }
    rig.advance(2500, [rig.head(2500, 0.0), boot(chest, 2500, 0xBEEF)]);
    rig.advance(
        3000,
        [
            rig.head(3000, 0.0),
            telemetry(chest, 3000),
            telemetry(hip, 3000),
        ],
    );
    rig.advance(
        3100,
        [
            rig.head(3100, 0.0),
            command(72, Command::Reset(ResetKind::Full)),
        ],
    );
    // Chest never sent a post-boot rotation, so Full must NOT have seeded its baseline.
    let after_boot_full = rig.advance(
        3200,
        [
            rig.head(3200, 0.0),
            command(73, Command::Reset(ResetKind::MountingStep)),
        ],
    );
    assert!(after_boot_full.effects.iter().any(|effect| matches!(
        effect,
        EngineEffect::CommandReply {
            ticket_id,
            result: Ok(_)
        } if ticket_id.get() == 73
    )));
    assert_eq!(
        rig.core.calibration_status().step_progress.bones[Bone::UpperChest.index()],
        None,
        "rebooted tracker without a post-boot rotation must not reuse pre-reboot history for Full"
    );
    assert_eq!(
        rig.core.calibration_status().step_progress.bones[Bone::Hip.index()],
        Some(StepIssue::Pending)
    );
    rig.advance(3210, [command(74, Command::CancelStepMounting)]);

    // Part B: once chest sends a post-boot rotation and gets a Full baseline, if it reboots
    // mid-session after solving while hip is still in Enhanced recovery, hip must commit cleanly
    // while chest's pre-reboot result is refused.
    rig.advance(
        3300,
        [
            rig.head(3300, 0.0),
            input(chest, 3300, 3300, Some(Basis::IDENTITY), None, None),
            input(hip, 3300, 3300, Some(Basis::IDENTITY), None, None),
            command(75, Command::Reset(ResetKind::Full)),
        ],
    );
    rig.advance(
        3320,
        [
            rig.head(3320, 0.0),
            input(chest, 3320, 3320, Some(Basis::IDENTITY), None, None),
            input(hip, 3320, 3320, Some(Basis::IDENTITY), None, None),
            command(76, Command::Reset(ResetKind::MountingStep)),
        ],
    );
    // Step forward with chest accelerating cleanly while hip stays stationary, transitioning to
    // NeedMoreMovement (Bend) with chest already Ready.
    let mut t = 3320;
    for dt in (20..=5000).step_by(20) {
        t = 3320 + dt;
        let (s, a) = smooth_step((dt as f32 - 1500.0) / 1000.0);
        rig.advance(
            t,
            [
                rig.head(t, s),
                input(
                    chest,
                    t,
                    t,
                    Some(Basis::IDENTITY),
                    Some(Vector::new(0.0, 9.81, -a)),
                    None,
                ),
                input(
                    hip,
                    t,
                    t,
                    Some(Basis::IDENTITY),
                    Some(Vector::new(0.0, 9.81, 0.0)),
                    None,
                ),
            ],
        );
        if rig.core.calibration_status().step_mounting_status
            == StepMountingStatus::NeedMoreMovement
        {
            break;
        }
    }
    assert_eq!(
        rig.core.calibration_status().step_mounting_status,
        StepMountingStatus::NeedMoreMovement
    );
    assert_eq!(
        rig.core.calibration_status().step_progress.bones[Bone::UpperChest.index()],
        Some(StepIssue::Ready)
    );

    // Chest reboots mid-session and even resumes streaming fresh rotations.
    t += 20;
    rig.advance(t, [rig.head(t, 0.6), boot(chest, t, 0xCAFE)]);
    let bend_start = t;
    let hip_before = rig
        .saved
        .as_ref()
        .and_then(|s| s.devices().tracker(&hip_id))
        .and_then(|c| c.mounting_reset_orientation);
    let chest_before = rig
        .saved
        .as_ref()
        .and_then(|s| s.devices().tracker(&chest_id()))
        .and_then(|c| c.mounting_reset_orientation);

    // Complete the Bend cue on Hip while chest streams fresh post-reboot rotations.
    for dt in (20..=12000).step_by(20) {
        t = bend_start + dt;
        let phase = ((dt as f32 - 2200.0) / 1800.0).clamp(0.0, 1.0);
        let pitch = -0.55 * (std::f32::consts::PI * phase).sin();
        rig.advance(
            t,
            [
                rig.head(t, 0.6),
                input(chest, t, t, Some(Basis::IDENTITY), None, None),
                input(
                    hip,
                    t,
                    t,
                    Some(Basis::from_axis_angle(Vector::X, pitch)),
                    None,
                    None,
                ),
            ],
        );
        if rig.core.calibration_status().step_mounting_lifecycle != ResetLifecycle::Running {
            break;
        }
    }
    let finished = rig.core.calibration_status();
    assert_eq!(finished.step_mounting_lifecycle, ResetLifecycle::Done);
    assert_eq!(
        finished.step_progress.bones[Bone::Hip.index()],
        Some(StepIssue::Applied),
        "healthy hip tracker must still commit after sibling tracker reboots: {finished:?}"
    );
    assert_eq!(
        finished.step_progress.bones[Bone::UpperChest.index()],
        Some(StepIssue::Unavailable),
        "rebooted chest tracker must not commit its pre-reboot result: {finished:?}"
    );
    let chest_after = rig
        .saved
        .as_ref()
        .and_then(|s| s.devices().tracker(&chest_id()))
        .and_then(|c| c.mounting_reset_orientation);
    assert_eq!(chest_after, chest_before);
    let hip_after = rig
        .saved
        .as_ref()
        .and_then(|s| s.devices().tracker(&hip_id))
        .and_then(|c| c.mounting_reset_orientation);
    assert!(hip_after.is_some() && hip_after != hip_before);
}

#[test]
fn classic_step_rejects_mid_motion_dropout_but_accepts_settled_quiet_hid() {
    let mut rig = Rig::new(0.4, 0.0, 0.2);
    let chest = channel(2, 0);
    let hip = channel(2, 1);
    let hip_id = HardwareTrackerId::HidRadioV3 {
        hardware_id: [86; 8],
    };
    rig.advance(
        3,
        [
            command(80, Command::CancelStepMounting),
            command(
                81,
                Command::SetEngineSetting {
                    key: "stepMountingAlgorithm".into(),
                    json: "\"classic\"".into(),
                },
            ),
            registered(hip, hip_id.clone(), None),
        ],
    );
    let hip_key = rig
        .core
        .project_overview()
        .trackers
        .iter()
        .find(|row| row.identity == TrackerIdentity::Persistent(hip_id.clone()))
        .unwrap()
        .key;
    rig.advance(
        4,
        [
            command(
                82,
                Command::AssignTracker {
                    tracker: hip_key,
                    bone: Some(Bone::Hip),
                    epoch: ProfileEpoch(0),
                },
            ),
            rig.head(4, 0.0),
            input(chest, 4, 4, Some(Basis::IDENTITY), None, None),
            input(hip, 4, 4, Some(Basis::IDENTITY), None, None),
            command(83, Command::Reset(ResetKind::Full)),
        ],
    );
    rig.advance(
        20,
        [
            rig.head(20, 0.0),
            input(chest, 20, 20, Some(Basis::IDENTITY), None, None),
            input(hip, 20, 20, Some(Basis::IDENTITY), None, None),
            command(84, Command::Reset(ResetKind::MountingStep)),
        ],
    );

    let telemetry = |ch, t| {
        WorldInput::Ingress(IngressEvent::Telemetry {
            channel: ch,
            captured_at: CaptureTime(ms(t)),
            battery_pct: Some(0.8),
            volts: Some(3.9),
            temp_c: Some(30.0),
            rssi_dbm: Some(-50),
        })
    };

    for dt in (20..=5500).step_by(20) {
        let t = 20 + dt;
        let (s, a) = smooth_step((dt as f32 - 1500.0) / 1000.0);
        let mut events = vec![rig.head(t, s)];
        // Chest drops out mid-acceleration (dt = 1800) while telemetry keeps it OK.
        if dt <= 1800 {
            events.push(input(
                chest,
                t,
                t,
                Some(Basis::IDENTITY),
                Some(Vector::new(0.0, 9.81, -a)),
                None,
            ));
        } else if dt % 1000 == 0 {
            events.push(telemetry(chest, t));
        }
        // Hip finishes the full stride, settles quietly past HOLD (> 300 ms after dt = 2700),
        // then stops sending samples while telemetry keeps it OK until Classic finishes.
        if dt <= 3200 {
            events.push(input(
                hip,
                t,
                t,
                Some(Basis::IDENTITY),
                Some(Vector::new(0.0, 9.81, -a)),
                None,
            ));
        } else if dt % 1000 == 0 {
            events.push(telemetry(hip, t));
        }
        rig.advance(t, events);
        if rig.core.calibration_status().step_mounting_lifecycle != ResetLifecycle::Running {
            break;
        }
    }
    let finished = rig.core.calibration_status();
    assert_eq!(finished.step_mounting_lifecycle, ResetLifecycle::Done);
    assert_eq!(finished.step_mounting_status, StepMountingStatus::Partial);
    assert_eq!(
        finished.step_progress.bones[Bone::Hip.index()],
        Some(StepIssue::Applied),
        "settled quiet HID tracker in Classic mode must commit: {finished:?}"
    );
    assert_eq!(
        finished.step_progress.bones[Bone::UpperChest.index()],
        Some(StepIssue::Gap),
        "mid-motion dropout in Classic mode must be rejected as Gap: {finished:?}"
    );
}

#[test]
fn step_wom_watchdog_sleep_supports_selection_and_preserves_swap_undo() {
    use crate::StepSwapStatus::{Armed, Suggested, Swapped};

    let mut rig = Rig::new(0.0, 0.0, 0.1);
    let left_ch = channel(2, 0);
    let right_ch = channel(2, 1);
    let right_id = HardwareTrackerId::HidRadioV3 {
        hardware_id: [87; 8],
    };
    rig.advance(
        3,
        [
            command(90, Command::CancelStepMounting),
            command(
                91,
                Command::SetEngineSetting {
                    key: "stepMountingAlgorithm".into(),
                    json: "\"quick\"".into(),
                },
            ),
            registered(right_ch, right_id.clone(), None),
        ],
    );
    let overview = rig.core.project_overview();
    let right_key = overview
        .trackers
        .iter()
        .find(|row| row.identity == TrackerIdentity::Persistent(right_id.clone()))
        .unwrap()
        .key;
    let roles = [Bone::LeftLowerLeg, Bone::RightLowerLeg];
    rig.advance(
        4,
        [
            command(
                92,
                Command::AssignTracker {
                    tracker: rig.chest,
                    epoch: overview.profile_epoch,
                    bone: Some(roles[0]),
                },
            ),
            command(
                93,
                Command::AssignTracker {
                    tracker: right_key,
                    epoch: overview.profile_epoch,
                    bone: Some(roles[1]),
                },
            ),
            sample(left_ch, 4, 0.0),
            sample(right_ch, 4, 0.0),
            rig.head(4, 0.0),
        ],
    );

    // Put target trackers into real WoM sleep via WakeOnMotion + 2 s radio watchdog expiration,
    // while keeping any other channels alive with 1 Hz telemetry.
    let sleep_via_watchdog =
        |rig: &mut Rig, t: &mut u64, sleeping: &[LiveChannel], awake: &[LiveChannel]| {
            let mut events = vec![rig.head(*t, 0.0)];
            for &ch in sleeping {
                events.push(WorldInput::Ingress(IngressEvent::WakeOnMotion {
                    channel: ch,
                    captured_at: CaptureTime(ms(*t)),
                    deadline: Some(ms(*t)),
                }));
            }
            rig.advance(*t, events);
            for step in [1000, 1100] {
                *t += step;
                let mut tick = vec![rig.head(*t, 0.0)];
                for &ch in awake {
                    tick.push(WorldInput::Ingress(IngressEvent::Telemetry {
                        channel: ch,
                        captured_at: CaptureTime(ms(*t)),
                        battery_pct: Some(0.8),
                        volts: Some(3.9),
                        temp_c: Some(30.0),
                        rssi_dbm: Some(-50),
                    }));
                }
                rig.advance(*t, tick);
            }
        };

    let mut t = 100;
    sleep_via_watchdog(&mut rig, &mut t, &[left_ch, right_ch], &[]);
    for &key in &[rig.chest, right_key] {
        let row = rig
            .core
            .project_overview()
            .trackers
            .into_iter()
            .find(|r| r.key == key)
            .unwrap();
        assert_eq!(row.status, TrackerStatus::Active(ActiveStatus::Sleeping));
    }
    // While both trackers are sleeping without a Full baseline, readiness exposes NeedsFullReset
    // instead of NoTrackers so the user can Full Reset directly from the calibration page.
    let pre_full = rig.core.calibration_status();
    assert!(pre_full.step_has_trackers);
    assert!(pre_full.step_mounting_needs_full);

    // Full Reset while sleeping seeds both baselines cleanly.
    t += 10;
    rig.advance(
        t,
        [
            rig.head(t, 0.0),
            command(94, Command::Reset(ResetKind::Full)),
        ],
    );
    assert!(!rig.core.calibration_status().step_mounting_needs_full);

    let saved_roles = |rig: &Rig| {
        let devices = rig.saved.as_ref().unwrap().devices();
        [&chest_id(), &right_id].map(|id| devices.tracker(id).unwrap().body_part.unwrap())
    };
    let run_reversed = |rig: &mut Rig, t: &mut u64| {
        *t += 10;
        let ticket = *t;
        rig.advance(
            *t,
            [
                rig.head(*t, 0.0),
                command(ticket, Command::Reset(ResetKind::MountingStep)),
            ],
        );
        let start = *t;
        for elapsed in (20..=5000).step_by(20) {
            *t = start + elapsed;
            let time = (elapsed as f32 - 1000.0) / 1000.0;
            let (distance, _) = smooth_step(time);
            let swing = |onset: f32| {
                let phase = ((time / 1.2 - onset) / 0.46).clamp(0.0, 1.0);
                (std::f32::consts::PI * phase).sin().powi(2)
            };
            let (a, b) = (swing(0.02), swing(0.52));
            let leg = |side, ch| {
                let pitch = if side == 1 {
                    0.53 * a - 0.17 * b
                } else {
                    -0.2 * a + 0.46 * b
                };
                input(
                    ch,
                    *t,
                    *t,
                    Some(Basis::from_axis_angle(Vector::X, pitch)),
                    None,
                    None,
                )
            };
            rig.advance(
                *t,
                [rig.head(*t, distance), leg(0, left_ch), leg(1, right_ch)],
            );
            if rig.core.calibration_status().step_mounting_lifecycle != ResetLifecycle::Running {
                break;
            }
        }
        assert_eq!(
            rig.core.calibration_status().step_mounting_lifecycle,
            ResetLifecycle::Done
        );
    };

    run_reversed(&mut rig, &mut t);
    let first = rig.core.calibration_status();
    assert_eq!(first.step_swap, Some(Suggested));

    // One leg falling into WoM sleep must preserve Suggested, Arming, Swapped, and Undo.
    t += 20;
    sleep_via_watchdog(&mut rig, &mut t, &[right_ch], &[left_ch]);
    assert_eq!(rig.core.calibration_status().step_swap, Some(Suggested));
    t += 10;
    rig.advance(
        t,
        [
            rig.head(t, 0.0),
            command(
                95,
                Command::SetStepSwap {
                    attempt_id: first.step_attempt_id,
                    enabled: true,
                },
            ),
        ],
    );
    assert_eq!(rig.core.calibration_status().step_swap, Some(Armed));

    run_reversed(&mut rig, &mut t);
    let swapped = rig.core.calibration_status();
    assert_eq!(swapped.step_swap, Some(Swapped));
    assert_eq!(saved_roles(&rig), [roles[1], roles[0]]);

    t += 20;
    sleep_via_watchdog(&mut rig, &mut t, &[left_ch], &[right_ch]);
    assert_eq!(rig.core.calibration_status().step_swap, Some(Swapped));
    t += 10;
    let undo = rig.advance(
        t,
        [
            rig.head(t, 0.0),
            command(
                96,
                Command::UndoStepSwap {
                    attempt_id: swapped.step_attempt_id,
                },
            ),
        ],
    );
    assert!(undo.effects.iter().any(|effect| matches!(
        effect,
        EngineEffect::CommandReply {
            ticket_id,
            result: Ok(_)
        } if ticket_id.get() == 96
    )));
    assert_eq!(saved_roles(&rig), roles);
    assert_eq!(rig.core.calibration_status().step_swap, None);
}

#[test]
fn step_ten_mixed_state_receiver_trackers_all_appear_in_pre_step_checklist() {
    let mut rig = Rig::new(0.0, 0.0, 0.2);
    rig.advance(3, [command(100, Command::CancelStepMounting)]);

    // Mirror a 13-tracker setup: HMD + 2 positional controllers + 10 dongle trackers.
    let ctrl_l = channel(1, 1);
    let ctrl_r = channel(1, 2);
    let bones = [
        Bone::UpperChest,
        Bone::LowerChest,
        Bone::Hip,
        Bone::LeftUpperLeg,
        Bone::RightUpperLeg,
        Bone::LeftLowerLeg,
        Bone::RightLowerLeg,
        Bone::LeftFoot,
        Bone::RightFoot,
        Bone::LeftUpperArm,
    ];
    let mut setup = vec![
        WorldInput::Ingress(IngressEvent::TrackerRegistered {
            channel: ctrl_l,
            identity: TrackerIdentity::Persistent(HardwareTrackerId::Driver {
                hardware_id: "ctrl-l".into(),
            }),
            meta: TrackerHardwareMeta {
                intended_role: Some(Bone::LeftHand),
                ..Default::default()
            },
        }),
        WorldInput::Ingress(IngressEvent::TrackerRegistered {
            channel: ctrl_r,
            identity: TrackerIdentity::Persistent(HardwareTrackerId::Driver {
                hardware_id: "ctrl-r".into(),
            }),
            meta: TrackerHardwareMeta {
                intended_role: Some(Bone::RightHand),
                ..Default::default()
            },
        }),
        open(channel(3, 0), TransportOrigin::HidLegacy),
    ];
    let mut wearable_channels = vec![channel(2, 0)];
    let mut wearable_ids = vec![chest_id()];
    for idx in 1..bones.len() {
        let (ch, id) = if idx == 6 || idx == 7 {
            let slot = (idx - 6) as u16;
            (
                channel(3, slot),
                HardwareTrackerId::HidRadio {
                    wireless_addr: [0x40, 0x41, 0x42, 0x43, 0x44, idx as u8],
                },
            )
        } else {
            (
                channel(2, idx as u16),
                HardwareTrackerId::HidRadioV3 {
                    hardware_id: [100 + idx as u8; 8],
                },
            )
        };
        setup.push(registered(ch, id.clone(), None));
        wearable_channels.push(ch);
        wearable_ids.push(id);
    }
    rig.advance(4, setup);

    let overview = rig.core.project_overview();
    let mut assigns = Vec::new();
    for (idx, (&bone, id)) in bones.iter().zip(&wearable_ids).enumerate().skip(1) {
        let key = overview
            .trackers
            .iter()
            .find(|r| r.identity == TrackerIdentity::Persistent(id.clone()))
            .unwrap()
            .key;
        assigns.push(command(
            110 + idx as u64,
            Command::AssignTracker {
                tracker: key,
                bone: Some(bone),
                epoch: overview.profile_epoch,
            },
        ));
    }
    rig.advance(5, assigns);

    let telemetry = |ch, t| {
        WorldInput::Ingress(IngressEvent::Telemetry {
            channel: ch,
            captured_at: CaptureTime(ms(t)),
            battery_pct: Some(0.8),
            volts: Some(3.9),
            temp_c: Some(30.0),
            rssi_dbm: Some(-50),
        })
    };

    // Initial pose across all 13 devices.
    let mut initial = vec![
        rig.head(100, 0.0),
        input(
            ctrl_l,
            100,
            100,
            Some(Basis::IDENTITY),
            None,
            Some([-0.3, 1.0, -0.2]),
        ),
        input(
            ctrl_r,
            100,
            100,
            Some(Basis::IDENTITY),
            None,
            Some([0.3, 1.0, -0.2]),
        ),
    ];
    for &ch in &wearable_channels {
        initial.push(input(ch, 100, 100, Some(Basis::IDENTITY), None, None));
    }
    rig.advance(100, initial);

    // 3..6 enter firmware rest; 8..10 announce WakeOnMotion and enter Sleeping via watchdog.
    let mut state_events = Vec::new();
    for &ch in &wearable_channels[3..6] {
        state_events.push(WorldInput::Ingress(IngressEvent::TrackerEvent {
            channel: ch,
            captured_at: CaptureTime(ms(120)),
            event: TrackerFirmwareEvent {
                source: TrackerEventSource::Tracker,
                boot_nonce: 1,
                event_seq: 1,
                kind: TrackerFirmwareEventKind::TrackerRest {
                    state: TrackerRestState::Rest,
                    detail: TrackerRestDetail::Observed,
                },
            },
        }));
    }
    for &ch in &wearable_channels[8..10] {
        state_events.push(WorldInput::Ingress(IngressEvent::WakeOnMotion {
            channel: ch,
            captured_at: CaptureTime(ms(120)),
            deadline: Some(ms(120)),
        }));
    }
    rig.advance(120, state_events);

    // Advance > 3 s: 0..3 stream rotations, 3..8 keep alive via 1 Hz telemetry only (3..6 resting
    // V3, 6..8 single-sample HidLegacy), 8..10 fall into Sleeping via the 2 s radio watchdog.
    for t in [1100, 2200, 3200] {
        let mut tick = vec![
            rig.head(t, 0.0),
            input(
                ctrl_l,
                t,
                t,
                Some(Basis::IDENTITY),
                None,
                Some([-0.3, 1.0, -0.2]),
            ),
            input(
                ctrl_r,
                t,
                t,
                Some(Basis::IDENTITY),
                None,
                Some([0.3, 1.0, -0.2]),
            ),
        ];
        for &ch in &wearable_channels[0..3] {
            tick.push(input(ch, t, t, Some(Basis::IDENTITY), None, None));
        }
        for &ch in &wearable_channels[3..8] {
            tick.push(telemetry(ch, t));
        }
        rig.advance(t, tick);
    }

    // Full Reset while devices are in all four mixed states, then keep quiet past 1.5 s again.
    rig.advance(
        3300,
        [
            rig.head(3300, 0.0),
            input(
                ctrl_l,
                3300,
                3300,
                Some(Basis::IDENTITY),
                None,
                Some([-0.3, 1.0, -0.2]),
            ),
            input(
                ctrl_r,
                3300,
                3300,
                Some(Basis::IDENTITY),
                None,
                Some([0.3, 1.0, -0.2]),
            ),
            command(150, Command::Reset(ResetKind::Full)),
        ],
    );
    for t in [4300, 5300] {
        let mut tick = vec![
            rig.head(t, 0.0),
            input(
                ctrl_l,
                t,
                t,
                Some(Basis::IDENTITY),
                None,
                Some([-0.3, 1.0, -0.2]),
            ),
            input(
                ctrl_r,
                t,
                t,
                Some(Basis::IDENTITY),
                None,
                Some([0.3, 1.0, -0.2]),
            ),
        ];
        for &ch in &wearable_channels[0..3] {
            tick.push(input(ch, t, t, Some(Basis::IDENTITY), None, None));
        }
        for &ch in &wearable_channels[3..8] {
            tick.push(telemetry(ch, t));
        }
        rig.advance(t, tick);
    }

    let start = rig.advance(
        5400,
        [
            rig.head(5400, 0.0),
            input(
                ctrl_l,
                5400,
                5400,
                Some(Basis::IDENTITY),
                None,
                Some([-0.3, 1.0, -0.2]),
            ),
            input(
                ctrl_r,
                5400,
                5400,
                Some(Basis::IDENTITY),
                None,
                Some([0.3, 1.0, -0.2]),
            ),
            command(151, Command::Reset(ResetKind::MountingStep)),
        ],
    );
    assert!(start.effects.iter().any(|effect| matches!(
        effect,
        EngineEffect::CommandReply {
            ticket_id,
            result: Ok(_)
        } if ticket_id.get() == 151
    )));
    let started = rig.core.calibration_status();
    let pending: Vec<Bone> = Bone::ALL
        .into_iter()
        .filter(|bone| started.step_progress.bones[bone.index()] == Some(StepIssue::Pending))
        .collect();
    assert_eq!(
        pending.len(),
        10,
        "all 10 assigned receiver wearables must appear in pre-step checklist, got: {pending:?}"
    );
    for bone in bones {
        assert_eq!(
            started.step_progress.bones[bone.index()],
            Some(StepIssue::Pending),
            "missing {bone:?} from pre-step checklist"
        );
    }
    assert_eq!(started.step_progress.bones[Bone::LeftHand.index()], None);
    assert_eq!(started.step_progress.bones[Bone::RightHand.index()], None);
}
