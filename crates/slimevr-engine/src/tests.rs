mod profile_controls;

use std::num::NonZeroU64;
use std::time::Duration;

use slimevr_domain::{
    ActiveStatus, AutoBoneCommand, BONE_COUNT, Bone, BoneState, CaptureTime, ChannelIndex, Command,
    CommandError, CommandReceipt, DongleId, HardwareTrackerId, IngressEvent, LiveChannel, MonoTime,
    PoseFrame, PoseTime, ProfileEpoch, RawRotation, RawSample, ResetKind, Rotation, SessionId,
    TrackerHardwareMeta, TrackerIdentity, TrackerStatus, TransportOrigin, Vector, WorldSpace,
};
use slimevr_solver::SkeletonSolver;
use slimevr_state::SettingsProfile;

use crate::{
    ACTIVE_TICK, Admission, AdmissionRing, AutoBoneAvailability, EngineEffect, EngineSink,
    IDLE_TICK, ReplayJournal, ReplayRunner, SealedAdvance, TopologyRead, TrackerImuSample,
    TrackingCore, WorldInput,
};

#[derive(Default)]
pub(crate) struct Collect {
    poses: Vec<PoseFrame>,
    bvh: Vec<u64>,
    effects: Vec<EngineEffect>,
    imu_samples: Vec<TrackerImuSample>,
}

impl EngineSink for Collect {
    fn on_pose_solved(&mut self, frame: &PoseFrame) {
        self.poses.push(*frame);
    }
    fn on_bvh_frame(&mut self, frame: &PoseFrame) {
        self.bvh.push(frame.sequence);
    }
    fn on_tracker_imu(&mut self, sample: TrackerImuSample) {
        self.imu_samples.push(sample);
    }
    fn on_effect(&mut self, effect: EngineEffect) {
        self.effects.push(effect);
    }
}

fn ms(ms: u64) -> MonoTime {
    MonoTime::from_elapsed(Duration::from_millis(ms))
}

fn channel(session: u64, channel: u16) -> LiveChannel {
    LiveChannel {
        session: SessionId(NonZeroU64::new(session).unwrap()),
        channel: ChannelIndex(channel),
    }
}

fn engine() -> TrackingCore {
    let mut solver = SkeletonSolver::new([BoneState::DEFAULT; BONE_COUNT]);
    solver.options.smoothing_strength = 0.0;
    solver.options.prediction_strength = 0.0;
    TrackingCore::new(solver)
}

fn admit(ring: &mut AdmissionRing, at: u64, input: WorldInput) {
    assert!(matches!(
        ring.admit(ms(at), input).unwrap(),
        Admission::Accepted(_)
    ));
}

fn registered(channel: LiveChannel, id: HardwareTrackerId, bone: Option<Bone>) -> WorldInput {
    WorldInput::Ingress(IngressEvent::TrackerRegistered {
        channel,
        identity: TrackerIdentity::Persistent(id),
        meta: TrackerHardwareMeta {
            imu_type: 3,
            board_type: 0,
            mcu_type: 0,
            firmware: "test".into(),
            intended_role: bone,
            reliable_reference: false,
            has_mag: false,
            ..TrackerHardwareMeta::default()
        },
    })
}

fn open(channel: LiveChannel, origin: TransportOrigin) -> WorldInput {
    WorldInput::Ingress(IngressEvent::SessionOpened {
        session: channel.session,
        origin,
    })
}

fn close(channel: LiveChannel) -> WorldInput {
    WorldInput::Ingress(IngressEvent::SessionClosed {
        session: channel.session,
    })
}

fn sample(channel: LiveChannel, at: u64, yaw: f32) -> WorldInput {
    let rotation = Rotation::<WorldSpace, WorldSpace>::from_euler_yxz(0.0, yaw, 0.0);
    WorldInput::Ingress(IngressEvent::Sample {
        channel,
        sample: RawSample {
            captured_at: CaptureTime(ms(at)),
            pose_time: PoseTime(ms(at)),
            rotation: Some(RawRotation::from_wire_xyzw(rotation.xyzw())),
            position: None,
            accel_mps2: None,
            mag_ut: None,
        },
    })
}

fn command(ticket: u64, command: Command) -> WorldInput {
    WorldInput::Command {
        ticket_id: NonZeroU64::new(ticket).unwrap(),
        command,
    }
}

fn start_driver(ring: &mut AdmissionRing, at: u64, channel: LiveChannel) {
    admit(ring, at, open(channel, TransportOrigin::Driver));
    admit(
        ring,
        at,
        registered(
            channel,
            HardwareTrackerId::Driver {
                hardware_id: "T".into(),
            },
            Some(Bone::UpperChest),
        ),
    );
}

#[test]
fn reliable_admission_preserves_pending_commands_at_capacity() {
    let mut ring = AdmissionRing::new(3, 1);
    let channel = channel(1, 0);
    admit(&mut ring, 0, sample(channel, 0, 0.1));
    admit(&mut ring, 0, sample(channel, 0, 0.2));
    assert_eq!(
        ring.admit(ms(0), sample(channel, 0, 0.3)).unwrap(),
        Admission::SampleDropped
    );
    admit(&mut ring, 0, open(channel, TransportOrigin::Driver));
    let command = ring
        .admit(ms(0), command(1, Command::Reset(ResetKind::Full)))
        .unwrap_err()
        .into_input();
    let first = ring.seal(ms(0));
    assert_eq!(first.events.len(), 3);
    assert!(
        first
            .events
            .windows(2)
            .all(|pair| pair[0].stamp < pair[1].stamp)
    );
    let last = first.events[2].stamp;
    let Admission::Accepted(retried) = ring.admit(ms(0), command).unwrap() else {
        panic!("reliable command must not drop");
    };
    assert!(retried.at > last.at);
    assert!(retried.seq > last.seq);
    assert!(ring.seal(ms(0)).events.is_empty());
    assert_eq!(ring.seal(ms(1)).events[0].stamp, retried);
}

#[test]
fn same_time_reset_and_sample_apply_in_global_sequence_order() {
    fn solve(reset_first: bool) -> PoseFrame {
        let channel = channel(1, 0);
        let mut ring = AdmissionRing::new(16, 4);
        let mut core = engine();
        let mut out = Collect::default();
        start_driver(&mut ring, 0, channel);
        admit(&mut ring, 0, sample(channel, 0, 0.0));
        core.advance(ring.seal(ms(0)), &mut out);
        assert_eq!(core.next_deadline().as_duration(), ACTIVE_TICK);
        let reset = command(1, Command::Reset(ResetKind::Full));
        let sample = sample(channel, 2, 0.8);
        let [first, second] = if reset_first {
            [reset, sample]
        } else {
            [sample, reset]
        };
        admit(&mut ring, 2, first);
        admit(&mut ring, 2, second);
        core.advance(ring.seal(ms(2)), &mut out);
        assert!(out.effects.iter().any(|effect| matches!(
            effect,
            EngineEffect::CommandReply {
                result: Ok(CommandReceipt::Applied { .. }),
                ..
            }
        )));
        assert_eq!(out.poses.len(), 2);
        out.poses[1]
    }

    let reset_first = solve(true);
    let sample_first = solve(false);
    assert_frame_bits(&reset_first, &solve(true));
    assert_frame_bits(&sample_first, &solve(false));
    let bone = Bone::UpperChest.index();
    assert!(
        reset_first.bones[bone]
            .geometric_orientation
            .angle_between(sample_first.bones[bone].geometric_orientation)
            > 0.1
    );
}

#[test]
fn replay_matches_live_frames_skips_and_ordered_bvh_tap() {
    let mut core = engine();
    let mut live = Collect::default();
    let mut journal = ReplayJournal::default();
    let mut ring = AdmissionRing::new(16, 4);
    let channel = channel(1, 0);
    let mut advance = |horizon, ring: &mut AdmissionRing| {
        let sealed = ring.seal(horizon);
        journal.record(&sealed);
        core.advance(sealed, &mut live);
    };
    start_driver(&mut ring, 0, channel);
    admit(&mut ring, 0, sample(channel, 0, 0.3));
    advance(ms(0), &mut ring);
    admit(
        &mut ring,
        2,
        command(
            1,
            Command::StartBvhRecording {
                path: "capture.bvh".into(),
            },
        ),
    );
    admit(&mut ring, 2, sample(channel, 1, 0.5));
    advance(ms(2), &mut ring);
    // Slots 4 and 6 are late, slot 8 is still within the 500 µs wake-up tolerance.
    admit(&mut ring, 7, sample(channel, 6, 0.8));
    advance(
        MonoTime::from_elapsed(Duration::from_micros(8300)),
        &mut ring,
    );
    admit(&mut ring, 10, command(2, Command::StopBvhRecording));
    advance(ms(10), &mut ring);
    admit(&mut ring, 12, close(channel));
    advance(ms(12), &mut ring);
    advance(ms(100), &mut ring);
    assert_eq!(core.next_deadline().as_duration(), 2 * IDLE_TICK);

    let mut offline = Collect::default();
    let mut runner = ReplayRunner::new(engine());
    runner.run(&journal, &mut offline);
    assert_eq!(runner.now(), ms(100));
    assert_eq!(
        live.poses
            .iter()
            .map(|frame| frame.solved_at.0)
            .collect::<Vec<_>>(),
        [ms(0), ms(2), ms(8), ms(10), ms(100)]
    );
    assert_eq!(live.poses.len(), offline.poses.len());
    for (live, offline) in live.poses.iter().zip(&offline.poses) {
        assert_frame_bits(live, offline);
    }
    assert_eq!(live.bvh, [2, 3]);
    assert_eq!(live.bvh, offline.bvh);

    let total_skipped = |output: &Collect| {
        output
            .effects
            .iter()
            .filter_map(|effect| match effect {
                EngineEffect::PoseSlotsSkipped { count, .. } => Some(count),
                _ => None,
            })
            .sum::<u128>()
    };
    assert_eq!(total_skipped(&live), 2);
    assert_eq!(total_skipped(&live), total_skipped(&offline));
}

#[test]
fn quick_session_reconnect_produces_two_topology_transitions() {
    let mut core = engine();
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(16, 4);
    let old = channel(1, 0);
    let new = channel(2, 0);
    start_driver(&mut ring, 0, old);
    admit(&mut ring, 0, sample(old, 0, 0.0));
    core.advance(ring.seal(ms(0)), &mut out);
    let (topology, mut cursor) = core.topology_log().subscribe();
    let key = topology.driver_trackers[0].0;
    admit(&mut ring, 2, close(old));
    start_driver(&mut ring, 2, new);
    admit(&mut ring, 2, sample(old, 2, 1.2)); // old session is no longer authorized
    admit(&mut ring, 2, sample(new, 2, 0.0));
    core.advance(ring.seal(ms(2)), &mut out);
    let log = core.topology_log();
    for status in [
        TrackerStatus::Disconnected,
        TrackerStatus::Active(ActiveStatus::Ok),
    ] {
        let Some(TopologyRead::Transition(next)) = log.read(&mut cursor) else {
            panic!("missing transition to {status:?}");
        };
        assert_eq!(
            next.driver_trackers[0],
            (key, Some(Bone::UpperChest), status)
        );
    }
    assert!(log.read(&mut cursor).is_none());
}

#[test]
fn hid_watchdog_distinguishes_wom_sleep_from_timeout_and_resumes_on_capture() {
    let mut core = engine();
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(16, 4);
    let sleeping = channel(1, 0);
    let timed_out = channel(1, 1);
    admit(&mut ring, 0, open(sleeping, TransportOrigin::HidV3));
    for (channel, tail, deadline) in [(sleeping, 1, 2500), (timed_out, 2, 10_000)] {
        admit(
            &mut ring,
            0,
            registered(
                channel,
                HardwareTrackerId::HidRadio {
                    wireless_addr: [0, 0, 0, 0, 0, tail],
                },
                None,
            ),
        );
        admit(
            &mut ring,
            0,
            WorldInput::Ingress(IngressEvent::WakeOnMotion {
                channel,
                captured_at: CaptureTime(ms(0)),
                deadline: Some(ms(deadline)),
            }),
        );
    }
    core.advance(ring.seal(ms(0)), &mut out);
    core.advance(ring.seal(ms(2000)), &mut out);
    let overview = core.project_overview();
    assert_eq!(
        overview.trackers[0].status,
        TrackerStatus::Active(ActiveStatus::Sleeping)
    );
    assert_eq!(
        overview.trackers[1].status,
        TrackerStatus::Active(ActiveStatus::TimedOut)
    );
    admit(&mut ring, 2001, sample(sleeping, 2001, 0.0));
    admit(
        &mut ring,
        2001,
        command(3, Command::AutoBone(AutoBoneCommand::QueryAvailability)),
    );
    core.advance(ring.seal(ms(2001)), &mut out);
    assert_eq!(
        core.project_overview().trackers[0].status,
        TrackerStatus::Active(ActiveStatus::Ok)
    );
    assert!(out.effects.iter().any(|effect| matches!(
        effect,
        EngineEffect::AutoBoneAvailability {
            availability: AutoBoneAvailability::Available,
            ..
        }
    )));
    core.set_autobone_worker_available(false);
    out.effects.clear();
    admit(
        &mut ring,
        2002,
        command(4, Command::AutoBone(AutoBoneCommand::QueryAvailability)),
    );
    core.advance(ring.seal(ms(2002)), &mut out);
    assert!(out.effects.iter().any(|effect| matches!(
        effect,
        EngineEffect::AutoBoneAvailability {
            availability: AutoBoneAvailability::Unavailable,
            ..
        }
    )));
}

#[test]
fn rssi_only_telemetry_preserves_battery_and_temperature() {
    let mut core = engine();
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(16, 4);
    let tracker = channel(1, 0);
    admit(&mut ring, 0, open(tracker, TransportOrigin::HidLegacy));
    admit(
        &mut ring,
        0,
        registered(
            tracker,
            HardwareTrackerId::HidRadio {
                wireless_addr: [1; 6],
            },
            None,
        ),
    );
    admit(
        &mut ring,
        0,
        WorldInput::Ingress(IngressEvent::Telemetry {
            channel: tracker,
            captured_at: CaptureTime(ms(0)),
            battery_pct: Some(0.8),
            volts: Some(3.75),
            temp_c: Some(31.5),
            rssi_dbm: Some(-30),
        }),
    );
    core.advance(ring.seal(ms(0)), &mut out);
    let initial_revision = core.project_overview().trackers[0].row_revision;

    for at in [1, 2] {
        admit(
            &mut ring,
            at,
            WorldInput::Ingress(IngressEvent::Telemetry {
                channel: tracker,
                captured_at: CaptureTime(ms(at)),
                battery_pct: None,
                volts: None,
                temp_c: None,
                rssi_dbm: Some(-20),
            }),
        );
        core.advance(ring.seal(ms(at)), &mut out);
        let overview = core.project_overview();
        let row = &overview.trackers[0];
        assert_eq!(row.battery_pct, Some(0.8));
        assert_eq!(row.battery_volts, Some(3.75));
        assert_eq!(row.temp_c, Some(31.5));
        assert_eq!(row.rssi_dbm, Some(-20));
        assert_eq!(row.row_revision.0, initial_revision.0 + 1);
    }
}

#[test]
fn dongle_attachment_and_packet_loss_are_projected_per_tracker() {
    let mut core = engine();
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(16, 4);
    let first = channel(1, 0);
    let second = channel(1, 1);
    let attach = |id: &str| {
        WorldInput::Ingress(IngressEvent::DongleAttached {
            session: first.session,
            dongle: DongleId(id.into()),
            meta: Default::default(),
        })
    };
    let register = |channel, tail| {
        registered(
            channel,
            HardwareTrackerId::HidRadio {
                wireless_addr: [tail; 6],
            },
            None,
        )
    };
    admit(&mut ring, 0, open(first, TransportOrigin::HidLegacy));
    admit(&mut ring, 0, register(first, 1));
    core.advance(ring.seal(ms(0)), &mut out);
    let before = core.project_overview();
    assert_eq!(before.trackers[0].dongle_id, None);

    admit(&mut ring, 1, attach("receiver-1"));
    admit(&mut ring, 1, register(second, 2));
    admit(
        &mut ring,
        1,
        WorldInput::Ingress(IngressEvent::PacketLoss {
            channel: second,
            captured_at: CaptureTime(ms(1)),
            received: 7,
            lost: 1,
        }),
    );
    core.advance(ring.seal(ms(1)), &mut out);
    let after = core.project_overview();
    let receiver = DongleId("receiver-1".into());
    assert_eq!(after.trackers[0].dongle_id.as_ref(), Some(&receiver));
    assert_eq!(after.trackers[1].dongle_id.as_ref(), Some(&receiver));
    assert!(after.trackers[0].row_revision > before.trackers[0].row_revision);
    assert_eq!(after.trackers[0].packet_loss_pct, None);
    assert_eq!(after.trackers[1].packet_loss_pct, Some(0.125));

    admit(&mut ring, 2, attach("receiver-2"));
    admit(&mut ring, 2, close(first));
    core.advance(ring.seal(ms(2)), &mut out);
    for row in core.project_overview().trackers.iter() {
        assert_eq!(
            row.dongle_id.as_ref().map(|id| id.0.as_ref()),
            Some("receiver-2")
        );
        assert_eq!(row.status, TrackerStatus::Disconnected);
        assert_eq!(row.packet_loss_pct, None);
    }
}

#[test]
fn sample_updates_axis_telemetry_rate_and_stay_aligned_lock() {
    let mut core = engine();
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(16, 4);
    let tracker = channel(1, 0);
    let mut settings = SettingsProfile::default();
    settings.set_stay_aligned_enabled(true);
    core.register_settings_profile("locked".into(), settings);
    admit(
        &mut ring,
        0,
        command(1, Command::SwitchSettingsProfile("locked".into())),
    );
    admit(&mut ring, 0, open(tracker, TransportOrigin::HidV3));
    admit(
        &mut ring,
        0,
        registered(
            tracker,
            HardwareTrackerId::HidRadioV3 {
                hardware_id: [1; 8],
            },
            None,
        ),
    );
    admit(&mut ring, 0, sample(tracker, 0, 0.0));
    core.advance(ring.seal(ms(0)), &mut out);
    let initial = core.project_overview();
    assert_eq!(initial.trackers[0].rotation_deg, Some([0.0; 3]));
    assert!(!initial.trackers[0].stay_aligned_locked);

    let pose = |at, rotation, acceleration| {
        WorldInput::Ingress(IngressEvent::Sample {
            channel: tracker,
            sample: RawSample {
                captured_at: CaptureTime(ms(at)),
                pose_time: PoseTime(ms(at)),
                rotation,
                position: None,
                accel_mps2: acceleration,
                mag_ut: None,
            },
        })
    };
    let rotation = |pitch: f32, yaw: f32, roll: f32| {
        let orientation = Rotation::<WorldSpace, WorldSpace>::from_euler_yxz(
            pitch.to_radians(),
            yaw.to_radians(),
            roll.to_radians(),
        );
        RawRotation::from_wire_xyzw(orientation.xyzw())
    };
    admit(
        &mut ring,
        1001,
        pose(1001, Some(rotation(0.5, -0.25, 1.0)), Some(Vector::X)),
    );
    core.advance(ring.seal(ms(1001)), &mut out);
    let resting = core.project_overview();
    let row = &resting.trackers[0];
    assert!(row.row_revision > initial.trackers[0].row_revision);
    assert_eq!(row.rotation_deg, Some([0.5, -0.25, 1.0]));
    assert_eq!(row.accel_mps2, Some([1.0, 0.0, 0.0]));
    assert!(row.stay_aligned_locked);
    assert_eq!(row.tps, 2);

    admit(&mut ring, 1002, pose(1002, None, Some(Vector::Y)));
    core.advance(ring.seal(ms(1002)), &mut out);
    let updated = core.project_overview();
    assert!(updated.trackers[0].row_revision > row.row_revision);
    assert_eq!(updated.trackers[0].rotation_deg, row.rotation_deg);
    assert_eq!(updated.trackers[0].accel_mps2, Some([0.0, 1.0, 0.0]));

    admit(
        &mut ring,
        1003,
        pose(1003, Some(rotation(10.0, -20.0, 30.0)), None),
    );
    core.advance(ring.seal(ms(1003)), &mut out);
    let moving = core.project_overview();
    assert_eq!(moving.trackers[0].rotation_deg, Some([10.0, -20.0, 30.0]));
    assert_eq!(
        moving.trackers[0].accel_mps2,
        updated.trackers[0].accel_mps2
    );
    assert!(!moving.trackers[0].stay_aligned_locked);
}

#[test]
fn device_preferences_apply_to_live_hardware_without_an_existing_config() {
    let mut core = engine();
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(16, 4);
    let channel = channel(1, 0);
    let id = HardwareTrackerId::HidRadio {
        wireless_addr: [1; 6],
    };
    let dongle = DongleId("serial-1".into());
    admit(&mut ring, 0, open(channel, TransportOrigin::HidLegacy));
    admit(
        &mut ring,
        0,
        WorldInput::Ingress(IngressEvent::DongleAttached {
            session: channel.session,
            dongle: dongle.clone(),
            meta: Default::default(),
        }),
    );
    admit(&mut ring, 0, registered(channel, id.clone(), None));
    let rename = Command::RenameDongle {
        id: dongle.0.clone(),
        name: Some("waist".into()),
    };
    let mag = Command::SetTrackerMagnetometer {
        id: id.to_string().into(),
        enabled: false,
    };
    for (i, cmd) in [rename.clone(), mag.clone(), rename, mag]
        .into_iter()
        .enumerate()
    {
        admit(&mut ring, 0, command(i as u64 + 1, cmd));
    }
    core.advance(ring.seal(ms(0)), &mut out);
    let saves: Vec<_> = out
        .effects
        .iter()
        .filter_map(|effect| match effect {
            EngineEffect::ScheduleSave { snapshot, .. } => Some(snapshot),
            _ => None,
        })
        .collect();
    assert_eq!(saves.len(), 2);
    assert_eq!(
        saves[1]
            .devices()
            .dongle(&dongle)
            .unwrap()
            .custom_name
            .as_deref(),
        Some("waist")
    );
    assert_eq!(
        saves[1].devices().tracker(&id).unwrap().mag_enabled,
        Some(false)
    );
}

#[test]
fn assignment_and_mounting_persist_without_accepting_stale_profile_epoch() {
    let mut core = engine();
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(16, 4);
    let channel = channel(1, 0);
    let id = HardwareTrackerId::HidRadio {
        wireless_addr: [1, 2, 3, 4, 5, 6],
    };
    admit(&mut ring, 0, open(channel, TransportOrigin::HidV3));
    admit(&mut ring, 0, registered(channel, id.clone(), None));
    core.advance(ring.seal(ms(0)), &mut out);
    let tracker = core.project_overview().trackers[0].key;
    admit(
        &mut ring,
        1,
        command(
            1,
            Command::AssignTracker {
                tracker,
                epoch: ProfileEpoch(0),
                bone: Some(Bone::Hip),
            },
        ),
    );
    let mounting = Rotation::from_euler_yxz(0.0, 0.8, 0.0);
    admit(
        &mut ring,
        1,
        command(2, Command::ManualMounting { tracker, mounting }),
    );
    admit(
        &mut ring,
        1,
        command(
            3,
            Command::AssignTracker {
                tracker,
                epoch: ProfileEpoch(1),
                bone: None,
            },
        ),
    );
    admit(
        &mut ring,
        1,
        command(
            4,
            Command::ManualMountingAtEpoch {
                tracker,
                epoch: ProfileEpoch(1),
                mounting: Rotation::IDENTITY,
            },
        ),
    );
    core.advance(ring.seal(ms(1)), &mut out);
    assert_eq!(
        core.project_overview().trackers[0].assigned_bone,
        Some(Bone::Hip)
    );
    let latest_save = out
        .effects
        .iter()
        .rev()
        .find_map(|effect| match effect {
            EngineEffect::ScheduleSave { snapshot, .. } => Some(snapshot),
            _ => None,
        })
        .unwrap();
    let saved = latest_save.devices().tracker(&id).unwrap();
    assert_eq!(saved.body_part, Some(Bone::Hip));
    assert_eq!(saved.mounting_orientation, mounting.xyzw());
    assert!(out.effects.iter().any(|effect| matches!(
        effect,
        EngineEffect::CommandReply { ticket_id, result: Err(CommandError::StaleEpoch) } if ticket_id.get() == 3
    )));
    assert!(out.effects.iter().any(|effect| matches!(
        effect,
        EngineEffect::CommandReply { ticket_id, result: Err(CommandError::StaleEpoch) } if ticket_id.get() == 4
    )));
}

#[test]
fn relaxed_pose_recordings_keep_their_terminal_result_until_the_next_start() {
    use crate::StayAlignedRecordingPhase::{Cancelled, Completed, Failed, Running};
    use slimevr_domain::StayAlignedPreset::{SittingChair, Standing};

    let mut core = engine();
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(32, 4);
    let bones = [
        Bone::Hip,
        Bone::LeftUpperLeg,
        Bone::RightUpperLeg,
        Bone::LeftLowerLeg,
        Bone::RightLowerLeg,
    ];
    admit(&mut ring, 0, open(channel(1, 0), TransportOrigin::Driver));
    for (index, bone) in bones.into_iter().enumerate() {
        let ch = channel(1, index as u16);
        let id = HardwareTrackerId::Driver {
            hardware_id: format!("{bone:?}").into(),
        };
        admit(&mut ring, 0, registered(ch, id, Some(bone)));
        admit(&mut ring, 0, sample(ch, 0, 0.0));
    }
    admit(&mut ring, 0, command(1, Command::Reset(ResetKind::Full)));
    core.advance(ring.seal(ms(0)), &mut out);
    for row in &core.project_overview().trackers {
        admit(
            &mut ring,
            1,
            command(
                2,
                Command::ManualMounting {
                    tracker: row.key,
                    mounting: Rotation::from_euler_yxz(0.0, 0.1, 0.0),
                },
            ),
        );
    }
    for at in [1, 1003] {
        for index in 0..bones.len() {
            let yaw = if index == 1 { 0.12 } else { 0.0 };
            admit(
                &mut ring,
                at,
                sample(
                    channel(1, index as u16),
                    at,
                    yaw + 0.001 * at as f32 / 1003.0,
                ),
            );
        }
        core.advance(ring.seal(ms(at)), &mut out);
    }
    let start = |pose| Command::StayAlignedRecordPose { pose };
    let status = |core: &TrackingCore| core.calibration_status().stay_aligned_recording.unwrap();
    let mut run = |core: &mut TrackingCore, at, cmd| {
        admit(&mut ring, at, command(at, cmd));
        core.advance(ring.seal(ms(at)), &mut out);
    };
    run(&mut core, 1004, start(Standing));
    let first = status(&core);
    assert_eq!(first.phase, Running);
    run(&mut core, 1005, Command::CancelStayAlignedPoseRecording);
    assert_eq!(
        status(&core),
        crate::StayAlignedRecordingState {
            phase: Cancelled,
            ..first
        }
    );
    run(&mut core, 1006, start(Standing));
    for index in 0..bones.len() {
        let yaw = if index == 1 { 0.12 } else { 0.0 };
        admit(
            &mut ring,
            3500,
            sample(channel(1, index as u16), 3500, yaw + 0.001),
        );
    }
    core.advance(ring.seal(ms(3500)), &mut out);
    // Advancing to the countdown deadline records the settled standing pose.
    core.advance(ring.seal(ms(4006)), &mut out);
    let second = status(&core);
    assert_eq!(
        (second.id, second.pose, second.phase),
        (first.id + 1, Standing, Completed)
    );
    assert!(out.effects.iter().any(|effect| matches!(
        effect, EngineEffect::ScheduleSave { snapshot, .. }
            if snapshot.user().stay_aligned_poses.get("STANDING").is_some_and(|pose|
                pose.recorded && pose.enabled && pose.upper_leg_angle_in_deg.abs() > 1.0)
    )));
    admit(&mut ring, 4007, command(5, start(SittingChair)));
    core.advance(ring.seal(ms(17007)), &mut out);
    let third = status(&core);
    assert_eq!((third.id, third.pose), (first.id + 2, SittingChair));
    assert!(matches!(third.phase, Failed(Some(_))));
}

#[test]
fn relaxed_pose_recording_clamps_excessive_inward_leg_angles() {
    use crate::StayAlignedRecordingPhase::Completed;
    use slimevr_domain::StayAlignedPreset::Standing;

    let mut core = engine();
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(32, 4);
    let bones = [
        Bone::Hip,
        Bone::LeftUpperLeg,
        Bone::RightUpperLeg,
        Bone::LeftLowerLeg,
        Bone::RightLowerLeg,
    ];
    admit(&mut ring, 0, open(channel(1, 0), TransportOrigin::Driver));
    for (index, bone) in bones.into_iter().enumerate() {
        let ch = channel(1, index as u16);
        let id = HardwareTrackerId::Driver {
            hardware_id: format!("clamp-{bone:?}").into(),
        };
        admit(&mut ring, 0, registered(ch, id, Some(bone)));
        admit(&mut ring, 0, sample(ch, 0, 0.0));
    }
    admit(&mut ring, 0, command(1, Command::Reset(ResetKind::Full)));
    core.advance(ring.seal(ms(0)), &mut out);
    // Pigeon-toed / crossed inward: Left -25 deg, Right +25 deg -> raw -25 deg, clamped to -5 deg.
    let yaws = [
        0.0_f32,
        (-25.0_f32).to_radians(),
        25.0_f32.to_radians(),
        (-20.0_f32).to_radians(),
        20.0_f32.to_radians(),
    ];
    for (at, eps) in [(1_u64, 0.0_f32), (1500, 0.001), (3500, 0.0015)] {
        for (index, yaw) in yaws.into_iter().enumerate() {
            admit(
                &mut ring,
                at,
                sample(channel(1, index as u16), at, yaw + eps),
            );
        }
        core.advance(ring.seal(ms(at)), &mut out);
    }
    admit(
        &mut ring,
        3501,
        command(2, Command::StayAlignedRecordPose { pose: Standing }),
    );
    core.advance(ring.seal(ms(3501)), &mut out);
    for (index, yaw) in yaws.into_iter().enumerate() {
        admit(
            &mut ring,
            5500,
            sample(channel(1, index as u16), 5500, yaw + 0.002),
        );
    }
    core.advance(ring.seal(ms(5500)), &mut out);
    core.advance(ring.seal(ms(6501)), &mut out);
    assert_eq!(
        core.calibration_status()
            .stay_aligned_recording
            .unwrap()
            .phase,
        Completed
    );
    let saved = out
        .effects
        .iter()
        .find_map(|effect| match effect {
            EngineEffect::ScheduleSave { snapshot, .. } => {
                snapshot.user().stay_aligned_poses.get("STANDING")
            }
            _ => None,
        })
        .expect("saved STANDING pose");
    assert!((saved.upper_leg_angle_in_deg - (-5.0)).abs() < 1e-2);
    assert!((saved.lower_leg_angle_in_deg - (-5.0)).abs() < 1e-2);
}

#[test]
fn relaxed_pose_recording_ignores_positional_hmd_and_controllers() {
    use crate::StayAlignedRecordingPhase::Running;
    use slimevr_domain::StayAlignedPreset::Standing;

    let mut core = engine();
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(32, 4);
    let imu_bones = [
        Bone::Hip,
        Bone::LeftUpperLeg,
        Bone::RightUpperLeg,
        Bone::LeftLowerLeg,
        Bone::RightLowerLeg,
    ];
    admit(&mut ring, 0, open(channel(1, 0), TransportOrigin::Driver));
    // Register positional HMD and controller (they keep needs_mounting_reset = true).
    for (idx, bone) in [(0_u16, Bone::Head), (1_u16, Bone::LeftHand)] {
        let ch = channel(1, idx);
        let id = HardwareTrackerId::Driver {
            hardware_id: format!("pos-{bone:?}").into(),
        };
        admit(&mut ring, 0, registered(ch, id, Some(bone)));
        admit(
            &mut ring,
            0,
            WorldInput::Ingress(IngressEvent::Sample {
                channel: ch,
                sample: RawSample {
                    captured_at: CaptureTime(ms(0)),
                    pose_time: PoseTime(ms(0)),
                    rotation: Some(RawRotation::from_wire_xyzw([0.0, 0.0, 0.0, 1.0])),
                    position: Some(slimevr_domain::Point::new(0.0, 1.6, 0.0)),
                    accel_mps2: None,
                    mag_ut: None,
                },
            }),
        );
    }
    // Register and calibrate the 5 IMU torso/leg trackers.
    for (offset, bone) in imu_bones.into_iter().enumerate() {
        let ch = channel(1, (offset + 2) as u16);
        let id = HardwareTrackerId::Driver {
            hardware_id: format!("imu-{bone:?}").into(),
        };
        admit(&mut ring, 0, registered(ch, id, Some(bone)));
        admit(&mut ring, 0, sample(ch, 0, 0.0));
    }
    admit(&mut ring, 0, command(1, Command::Reset(ResetKind::Full)));
    core.advance(ring.seal(ms(0)), &mut out);
    for row in &core.project_overview().trackers {
        if matches!(row.assigned_bone, Some(Bone::Head | Bone::LeftHand)) {
            continue;
        }
        admit(
            &mut ring,
            1,
            command(
                2,
                Command::ManualMounting {
                    tracker: row.key,
                    mounting: Rotation::from_euler_yxz(0.0, 0.1, 0.0),
                },
            ),
        );
    }
    admit(
        &mut ring,
        2,
        command(3, Command::StayAlignedRecordPose { pose: Standing }),
    );
    core.advance(ring.seal(ms(2)), &mut out);
    let state = core.calibration_status().stay_aligned_recording.unwrap();
    assert_eq!(state.pose, Standing);
    assert_eq!(state.phase, Running);
}

#[test]
fn sample_deadband_suppresses_stationary_noise_while_publishing_real_motion() {
    let mut core = engine();
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(16, 4);
    let tracker = channel(1, 0);
    admit(&mut ring, 0, open(tracker, TransportOrigin::HidV3));
    admit(
        &mut ring,
        0,
        registered(
            tracker,
            HardwareTrackerId::HidRadioV3 {
                hardware_id: [9; 8],
            },
            None,
        ),
    );
    let push_sample = |ring: &mut AdmissionRing, at: u64, deg: f32, acc: f32| {
        let rot = Rotation::<WorldSpace, WorldSpace>::from_euler_yxz(0.0, deg.to_radians(), 0.0);
        admit(
            ring,
            at,
            WorldInput::Ingress(IngressEvent::Sample {
                channel: tracker,
                sample: RawSample {
                    captured_at: CaptureTime(ms(at)),
                    pose_time: PoseTime(ms(at)),
                    rotation: Some(RawRotation::from_wire_xyzw(rot.xyzw())),
                    position: Some(slimevr_domain::Point::new(0.0, 1.0, 0.0)),
                    accel_mps2: Some(Vector::new(acc, 0.0, 0.0)),
                    mag_ut: Some(Vector::new(25.0, 0.0, 0.0)),
                },
            }),
        );
    };
    push_sample(&mut ring, 10, 0.0, 0.0);
    core.advance(ring.seal(ms(10)), &mut out);
    let baseline_overview_rev = core.overview_revision();
    let baseline_row_rev = core.project_overview().trackers[0].row_revision;

    // Stationary sub-deadband noise within the same 1-second TPS window must not dirty overview.
    push_sample(&mut ring, 20, 0.01, 0.005);
    push_sample(&mut ring, 30, -0.02, -0.01);
    core.advance(ring.seal(ms(30)), &mut out);
    assert_eq!(core.overview_revision(), baseline_overview_rev);
    assert_eq!(
        core.project_overview().trackers[0].row_revision,
        baseline_row_rev
    );

    // Real motion above the display deadband immediately advances both revisions.
    push_sample(&mut ring, 40, 0.25, 0.05);
    core.advance(ring.seal(ms(40)), &mut out);
    assert!(core.overview_revision() > baseline_overview_rev);
    assert!(core.project_overview().trackers[0].row_revision > baseline_row_rev);
}

#[test]
fn host_checklist_facts_and_hand_driver_routing_drive_checklist_snapshot() {
    use crate::{
        AsyncOutcome, CHECKLIST_STANDABLE_INSTALLED_BIT, CHECKLIST_STEAMVR_DISCONNECTED_BIT,
        HostChecklistFacts,
    };
    use slimevr_domain::RoutingOutput;
    use slimevr_state::ChecklistStep;

    let mut core = engine();
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(32, 8);

    // Enable VRChat OSC so VRCHAT_OSC_TRACKING_DISABLED becomes eligible.
    admit(
        &mut ring,
        1,
        command(
            1,
            Command::SetEngineSetting {
                key: "vrcEnabled".into(),
                json: "true".into(),
            },
        ),
    );
    admit(
        &mut ring,
        2,
        command(
            2,
            Command::SetEngineSetting {
                key: "automaticRouting".into(),
                json: "false".into(),
            },
        ),
    );
    core.advance(ring.seal(ms(2)), &mut out);
    let epoch = core.project_overview().profile_epoch;

    let facts = HostChecklistFacts {
        public_networks: Some(Box::new([Some("Airport Wi-Fi".into()), None])),
        vrchat_settings_valid: Some(false),
        osc_tracking_disabled_in_vrchat: true,
        desktop_steamvr_supported: true,
        steamvr_driver_installed: true,
        steamvr_driver_blocked: true,
        steamvr_driver_enabled_in_steamvr: false,
        standable_installed: true,
    };
    admit(
        &mut ring,
        3,
        WorldInput::AsyncCompleted(AsyncOutcome::HostChecklistUpdated(facts.clone())),
    );
    core.advance(ring.seal(ms(3)), &mut out);

    let (overview, checklist) = core.project_overview_and_checklist();
    assert_eq!(overview.checklist_bits, checklist.pending_bits);
    assert_ne!(
        checklist.pending_bits & ChecklistStep::NetworkProfilePublic.bit(),
        0
    );
    assert_ne!(
        checklist.pending_bits & ChecklistStep::VrChatSettings.bit(),
        0
    );
    assert_ne!(
        checklist.pending_bits & ChecklistStep::VrChatOscTrackingDisabled.bit(),
        0
    );
    assert_ne!(
        checklist.pending_bits & CHECKLIST_STEAMVR_DISCONNECTED_BIT,
        0
    );
    assert_ne!(
        checklist.pending_bits & CHECKLIST_STANDABLE_INSTALLED_BIT,
        0
    );
    assert!(checklist.steamvr_driver_blocked);
    assert!(checklist.standable_installed);
    assert_eq!(
        checklist.public_adapters.as_ref(),
        &[Box::<str>::from("Airport Wi-Fi"), "[no name]".into()]
    );

    // Duplicate HostChecklistUpdated must be a no-op on overview_revision.
    let rev_before = core.overview_revision();
    admit(
        &mut ring,
        4,
        WorldInput::AsyncCompleted(AsyncOutcome::HostChecklistUpdated(facts)),
    );
    core.advance(ring.seal(ms(4)), &mut out);
    assert_eq!(core.overview_revision(), rev_before);

    // Connect SteamVR driver + controller on RightHand + route LeftHand to Driver -> STEAMVR_HANDS_ENABLED pending.
    let drv = channel(2, 0);
    admit(&mut ring, 5, open(drv, TransportOrigin::Driver));
    admit(
        &mut ring,
        5,
        registered(
            drv,
            HardwareTrackerId::Driver {
                hardware_id: "controller-r".into(),
            },
            None,
        ),
    );
    core.advance(ring.seal(ms(5)), &mut out);
    let drv_key = core.project_overview().trackers[0].key;
    admit(
        &mut ring,
        6,
        command(
            3,
            Command::AssignTracker {
                tracker: drv_key,
                epoch,
                bone: Some(Bone::RightHand),
            },
        ),
    );
    admit(
        &mut ring,
        6,
        command(
            4,
            Command::SetBoneRouting {
                bones: Box::new([Bone::LeftHand]),
                output: RoutingOutput::Driver,
                enabled: true,
                epoch,
            },
        ),
    );
    core.advance(ring.seal(ms(6)), &mut out);
    let (_, after_driver) = core.project_overview_and_checklist();
    assert_eq!(
        after_driver.pending_bits & CHECKLIST_STEAMVR_DISCONNECTED_BIT,
        0
    );
    assert_ne!(
        after_driver.pending_bits & ChecklistStep::SteamVrHandsEnabled.bit(),
        0
    );
}

#[test]
fn stay_aligned_overview_reports_zero_deg_and_rest_lock_across_driver_and_disabled_states() {
    let mut core = engine();
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(16, 4);
    let imu = channel(1, 0);
    let hmd = channel(2, 0);

    // Stay Aligned defaults to disabled; both unassigned IMU trackers and VR Driver devices
    // must still expose `0.0°` and live resting lock state matching upstream DataFeed.
    admit(&mut ring, 0, open(imu, TransportOrigin::HidV3));
    admit(
        &mut ring,
        0,
        registered(
            imu,
            HardwareTrackerId::HidRadioV3 {
                hardware_id: [9; 8],
            },
            None,
        ),
    );
    admit(&mut ring, 0, open(hmd, TransportOrigin::Driver));
    admit(
        &mut ring,
        0,
        WorldInput::Ingress(IngressEvent::TrackerRegistered {
            channel: hmd,
            identity: TrackerIdentity::Persistent(HardwareTrackerId::Driver {
                hardware_id: "hmd-serial".into(),
            }),
            meta: TrackerHardwareMeta {
                intended_role: Some(Bone::Head),
                reliable_reference: true,
                ..TrackerHardwareMeta::default()
            },
        }),
    );
    admit(&mut ring, 0, sample(imu, 0, 0.0));
    admit(&mut ring, 0, sample(hmd, 0, 0.0));
    core.advance(ring.seal(ms(0)), &mut out);

    let initial = core.project_overview();
    assert_eq!(initial.trackers.len(), 2);
    for row in initial.trackers.iter() {
        assert_eq!(row.stay_aligned_yaw_deg, Some(0.0));
        assert!(!row.stay_aligned_locked);
    }

    // After >1s within 2° of anchor, both unassigned IMU and Head lock at 0.0°.
    let tiny = RawRotation::from_wire_xyzw(
        Rotation::<WorldSpace, WorldSpace>::from_euler_yxz(0.005, -0.004, 0.003).xyzw(),
    );
    for ch in [imu, hmd] {
        admit(
            &mut ring,
            1_050,
            WorldInput::Ingress(IngressEvent::Sample {
                channel: ch,
                sample: RawSample {
                    captured_at: CaptureTime(ms(1_050)),
                    pose_time: PoseTime(ms(1_050)),
                    rotation: Some(tiny),
                    position: (ch == hmd).then_some(slimevr_domain::Point::new(0.0, 1.65, 0.0)),
                    accel_mps2: None,
                    mag_ut: None,
                },
            }),
        );
    }
    core.advance(ring.seal(ms(1_050)), &mut out);
    let resting = core.project_overview();
    for row in resting.trackers.iter() {
        assert_eq!(row.stay_aligned_yaw_deg, Some(0.0));
        assert!(row.stay_aligned_locked);
    }

    // Full reset unlocks resting state while keeping `0.0°` on connected trackers.
    admit(
        &mut ring,
        1_100,
        command(1, Command::Reset(ResetKind::Full)),
    );
    core.advance(ring.seal(ms(1_100)), &mut out);
    let after_reset = core.project_overview();
    let hmd_row = after_reset
        .trackers
        .iter()
        .find(|r| r.assigned_bone == Some(Bone::Head))
        .unwrap();
    assert_eq!(hmd_row.stay_aligned_yaw_deg, Some(0.0));
    assert!(!hmd_row.stay_aligned_locked);

    // Closing the session clears disconnected trackers back to `None` / `false`.
    admit(&mut ring, 1_200, close(hmd));
    core.advance(ring.seal(ms(1_200)), &mut out);
    let after_close = core.project_overview();
    let hmd_closed = after_close
        .trackers
        .iter()
        .find(|r| r.assigned_bone == Some(Bone::Head))
        .unwrap();
    assert_eq!(hmd_closed.status, TrackerStatus::Disconnected);
    assert_eq!(hmd_closed.stay_aligned_yaw_deg, None);
    assert!(!hmd_closed.stay_aligned_locked);
}

#[test]
fn driver_hmd_applies_rotated_intended_bone_offset_and_persists_edits() {
    let mut ring = AdmissionRing::new(16, 4);
    let mut core = engine();
    let mut out = Collect::default();

    let ch = channel(11, 0);
    let hardware_id = HardwareTrackerId::Driver {
        hardware_id: "hmd-offset-test".into(),
    };
    let identity = TrackerIdentity::Persistent(hardware_id.clone());
    admit(&mut ring, 0, open(ch, TransportOrigin::Driver));
    admit(
        &mut ring,
        0,
        WorldInput::Ingress(IngressEvent::TrackerRegistered {
            channel: ch,
            identity: identity.clone(),
            meta: TrackerHardwareMeta {
                intended_role: Some(Bone::Head),
                intended_bone_offset: Some([0.0, 0.0, 0.1]),
                reliable_reference: true,
                ..TrackerHardwareMeta::default()
            },
        }),
    );
    // 180 deg rotation about Y maps local +Z (0, 0, 0.1) -> world (0, 0, -0.1).
    admit(
        &mut ring,
        10,
        WorldInput::Ingress(IngressEvent::Sample {
            channel: ch,
            sample: RawSample {
                captured_at: CaptureTime(ms(10)),
                pose_time: PoseTime(ms(10)),
                rotation: Some(RawRotation::from_wire_xyzw([0.0, 1.0, 0.0, 0.0])),
                position: Some(slimevr_domain::Point::new(0.0, 1.65, 0.0)),
                accel_mps2: None,
                mag_ut: None,
            },
        }),
    );
    core.advance(ring.seal(ms(10)), &mut out);

    let overview = core.project_overview();
    let hmd_row = overview
        .trackers
        .iter()
        .find(|r| r.identity == identity)
        .expect("registered HMD");
    let pos = hmd_row.position_m.expect("adjusted HMD position");
    assert!(
        (pos[0] - 0.0).abs() < 1e-4 && (pos[1] - 1.65).abs() < 1e-4 && (pos[2] + 0.1).abs() < 1e-4
    );

    let head = out
        .poses
        .last()
        .expect("solved frame")
        .head_position
        .expect("solved head position")
        .0;
    assert!(
        (head[0] - 0.0).abs() < 1e-4
            && (head[1] - 1.65).abs() < 1e-4
            && (head[2] + 0.1).abs() < 1e-4
    );

    // Edit the head bone offset live and verify updated pose + durable DevicesConfig persistence.
    admit(
        &mut ring,
        20,
        command(
            1,
            Command::SetTrackerBoneOffset {
                tracker: hmd_row.key,
                epoch: overview.profile_epoch,
                bone: Bone::Head,
                offset: [0.0, 0.02, 0.15],
            },
        ),
    );
    core.advance(ring.seal(ms(20)), &mut out);
    assert!(out.effects.iter().any(|e| matches!(
        e,
        EngineEffect::CommandReply {
            result: Ok(CommandReceipt::Applied { .. }),
            ..
        }
    )));
    let updated_head = out
        .poses
        .last()
        .expect("updated frame")
        .head_position
        .expect("updated head position")
        .0;
    assert!(
        (updated_head[0] - 0.0).abs() < 1e-4
            && (updated_head[1] - 1.67).abs() < 1e-4
            && (updated_head[2] + 0.15).abs() < 1e-4,
        "unexpected updated head position: {updated_head:?}"
    );
    let saved_snapshot = out
        .effects
        .iter()
        .rev()
        .find_map(|effect| match effect {
            EngineEffect::ScheduleSave { snapshot, .. } => Some(snapshot),
            _ => None,
        })
        .expect("scheduled save snapshot");
    let saved = saved_snapshot
        .devices()
        .tracker(&hardware_id)
        .and_then(|c| c.bone_offsets.get(&Bone::Head).copied());
    assert_eq!(saved, Some([0.0, 0.02, 0.15]));
}

fn assert_frame_bits(left: &PoseFrame, right: &PoseFrame) {
    assert_eq!(left.sequence, right.sequence);
    assert_eq!(left.solved_at, right.solved_at);
    assert_eq!(left.profile_epoch, right.profile_epoch);
    assert_eq!(left.topology_revision, right.topology_revision);
    assert_eq!(
        left.head_position.map(|p| p.0.map(f32::to_bits)),
        right.head_position.map(|p| p.0.map(f32::to_bits))
    );
    for (left, right) in left.bones.iter().zip(right.bones.iter()) {
        assert_eq!(
            left.head.0.map(f32::to_bits),
            right.head.0.map(f32::to_bits)
        );
        assert_eq!(
            left.tail.0.map(f32::to_bits),
            right.tail.0.map(f32::to_bits)
        );
        assert_eq!(left.length.0.to_bits(), right.length.0.to_bits());
        assert_eq!(
            left.rotation.xyzw().map(f32::to_bits),
            right.rotation.xyzw().map(f32::to_bits)
        );
        assert_eq!(
            left.geometric_orientation.xyzw().map(f32::to_bits),
            right.geometric_orientation.xyzw().map(f32::to_bits)
        );
        assert_eq!(
            left.output_orientation.xyzw().map(f32::to_bits),
            right.output_orientation.xyzw().map(f32::to_bits)
        );
        assert_eq!(
            left.linear_velocity.0.map(f32::to_bits),
            right.linear_velocity.0.map(f32::to_bits)
        );
        assert_eq!(
            left.angular_velocity.0.map(f32::to_bits),
            right.angular_velocity.0.map(f32::to_bits)
        );
    }
}

fn registered_with_mag(
    channel: LiveChannel,
    id: HardwareTrackerId,
    bone: Option<Bone>,
    imu_type: u16,
    has_mag: bool,
    mag_enabled: bool,
) -> WorldInput {
    WorldInput::Ingress(IngressEvent::TrackerRegistered {
        channel,
        identity: TrackerIdentity::Persistent(id),
        meta: TrackerHardwareMeta {
            imu_type,
            board_type: 0,
            mcu_type: 0,
            firmware: "test".into(),
            intended_role: bone,
            reliable_reference: false,
            has_mag,
            mag_enabled,
            ..TrackerHardwareMeta::default()
        },
    })
}

fn yaw_sample(channel: LiveChannel, at: u64, yaw_deg: f32) -> WorldInput {
    let orientation =
        Rotation::<WorldSpace, WorldSpace>::from_euler_yxz(0.0, yaw_deg.to_radians(), 0.0);
    WorldInput::Ingress(IngressEvent::Sample {
        channel,
        sample: RawSample {
            captured_at: CaptureTime(ms(at)),
            pose_time: PoseTime(ms(at)),
            rotation: Some(RawRotation::from_wire_xyzw(orientation.xyzw())),
            position: None,
            accel_mps2: None,
            mag_ut: None,
        },
    })
}

#[test]
fn stay_aligned_runs_when_mag_is_supported_but_disabled_and_skips_when_enabled() {
    let mut core = engine();
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(32, 4);
    let mut settings = SettingsProfile::default();
    settings.set_stay_aligned_enabled(true);
    core.register_settings_profile("sa".into(), settings);
    admit(
        &mut ring,
        0,
        command(1, Command::SwitchSettingsProfile("sa".into())),
    );

    let disabled_ch = channel(1, 0);
    let enabled_ch = channel(1, 1);
    let disabled_id = HardwareTrackerId::HidRadioV3 {
        hardware_id: [2; 8],
    };
    let enabled_id = HardwareTrackerId::HidRadioV3 {
        hardware_id: [3; 8],
    };
    admit(&mut ring, 0, open(disabled_ch, TransportOrigin::HidV3));
    admit(
        &mut ring,
        0,
        registered_with_mag(
            disabled_ch,
            disabled_id.clone(),
            Some(Bone::Hip),
            16,
            true,
            false,
        ),
    );
    admit(
        &mut ring,
        0,
        registered_with_mag(
            enabled_ch,
            enabled_id.clone(),
            Some(Bone::LeftUpperLeg),
            16,
            true,
            true,
        ),
    );
    for ch in [disabled_ch, enabled_ch] {
        admit(&mut ring, 0, yaw_sample(ch, 0, 0.0));
    }
    core.advance(ring.seal(ms(0)), &mut out);

    // After >1s within 2°, both trackers enter Resting at yaw 0°.
    for ch in [disabled_ch, enabled_ch] {
        admit(&mut ring, 1_100, yaw_sample(ch, 1_100, 0.01));
    }
    core.advance(ring.seal(ms(1_100)), &mut out);

    // Drift 1° while still resting, across several alternating samples so Stay Aligned advances.
    for (t, deg) in [(1_500, 1.0), (2_500, 1.01), (3_500, 1.02)] {
        for ch in [disabled_ch, enabled_ch] {
            admit(&mut ring, t, yaw_sample(ch, t, deg));
        }
    }
    core.advance(ring.seal(ms(3_500)), &mut out);

    let overview = core.project_overview();
    let disabled_row = overview
        .trackers
        .iter()
        .find(|r| r.identity == TrackerIdentity::Persistent(disabled_id.clone()))
        .unwrap();
    let enabled_row = overview
        .trackers
        .iter()
        .find(|r| r.identity == TrackerIdentity::Persistent(enabled_id.clone()))
        .unwrap();
    assert!(disabled_row.stay_aligned_locked);
    assert!(
        disabled_row
            .stay_aligned_yaw_deg
            .is_some_and(|yaw| yaw < -0.1),
        "expected negative yaw correction when mag_enabled=false, got {:?}",
        disabled_row.stay_aligned_yaw_deg
    );
    assert!(enabled_row.stay_aligned_locked);
    assert_eq!(enabled_row.stay_aligned_yaw_deg, Some(0.0));
}

#[test]
fn stay_aligned_reregistering_updates_yaw_rate_and_facts_imu_type() {
    let mut core = engine();
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(32, 4);
    let mut settings = SettingsProfile::default();
    settings.set_stay_aligned_enabled(true);
    core.register_settings_profile("sa".into(), settings);
    admit(
        &mut ring,
        0,
        command(1, Command::SwitchSettingsProfile("sa".into())),
    );

    let ch = channel(1, 0);
    let id = HardwareTrackerId::HidRadioV3 {
        hardware_id: [4; 8],
    };
    admit(&mut ring, 0, open(ch, TransportOrigin::HidV3));
    admit(
        &mut ring,
        0,
        registered_with_mag(ch, id.clone(), Some(Bone::UpperChest), 18, true, true),
    );
    admit(&mut ring, 0, yaw_sample(ch, 0, 0.0));
    admit(&mut ring, 1_100, yaw_sample(ch, 1_100, 0.01));
    admit(&mut ring, 1_500, yaw_sample(ch, 1_500, 1.0));
    admit(&mut ring, 2_500, yaw_sample(ch, 2_500, 1.01));
    core.advance(ring.seal(ms(2_500)), &mut out);

    let key = core.project_overview().trackers[0].key;
    assert_eq!(core.tracker_facts(key).and_then(|f| f.imu_type), Some(18));
    assert_eq!(
        core.project_overview().trackers[0].stay_aligned_yaw_deg,
        Some(0.0)
    );

    // Re-register the same channel/identity with mag disabled and IMU 16 (ICM45686).
    admit(
        &mut ring,
        2_600,
        registered_with_mag(ch, id.clone(), Some(Bone::UpperChest), 16, true, false),
    );
    admit(&mut ring, 3_000, yaw_sample(ch, 3_000, 1.02));
    admit(&mut ring, 4_000, yaw_sample(ch, 4_000, 1.03));
    admit(&mut ring, 5_000, yaw_sample(ch, 5_000, 1.04));
    core.advance(ring.seal(ms(5_000)), &mut out);

    assert_eq!(core.tracker_facts(key).and_then(|f| f.imu_type), Some(16));
    let yaw = core.project_overview().trackers[0].stay_aligned_yaw_deg;
    assert!(
        yaw.is_some_and(|v| v < -0.1),
        "expected Stay Aligned to activate after metadata update, got {yaw:?}"
    );

    // Re-register with mag enabled again: accumulation resets to 0.0° immediately.
    admit(
        &mut ring,
        5_100,
        registered_with_mag(ch, id, Some(Bone::UpperChest), 16, true, true),
    );
    core.advance(ring.seal(ms(5_100)), &mut out);
    assert_eq!(
        core.project_overview().trackers[0].stay_aligned_yaw_deg,
        Some(0.0)
    );
}

#[test]
fn continuity_gap_does_not_unlock_resting_trackers_in_session() {
    let mut core = engine();
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(16, 4);
    let mut settings = SettingsProfile::default();
    settings.set_stay_aligned_enabled(true);
    core.register_settings_profile("sa".into(), settings);
    admit(
        &mut ring,
        0,
        command(1, Command::SwitchSettingsProfile("sa".into())),
    );

    let ch0 = channel(1, 0);
    let ch1 = channel(1, 1);
    admit(&mut ring, 0, open(ch0, TransportOrigin::HidV3));
    admit(
        &mut ring,
        0,
        registered_with_mag(
            ch0,
            HardwareTrackerId::HidRadioV3 {
                hardware_id: [5; 8],
            },
            Some(Bone::UpperChest),
            16,
            false,
            false,
        ),
    );
    admit(
        &mut ring,
        0,
        registered_with_mag(
            ch1,
            HardwareTrackerId::HidRadioV3 {
                hardware_id: [6; 8],
            },
            Some(Bone::Hip),
            16,
            false,
            false,
        ),
    );
    admit(&mut ring, 0, yaw_sample(ch0, 0, 0.0));
    admit(&mut ring, 0, yaw_sample(ch1, 0, 0.0));
    admit(&mut ring, 1_100, yaw_sample(ch0, 1_100, 0.01));
    admit(&mut ring, 1_100, yaw_sample(ch1, 1_100, 0.01));
    core.advance(ring.seal(ms(1_100)), &mut out);

    assert!(
        core.project_overview()
            .trackers
            .iter()
            .all(|r| r.stay_aligned_locked)
    );

    admit(
        &mut ring,
        1_200,
        WorldInput::Ingress(IngressEvent::ContinuityGap {
            session: ch0.session,
            channel: Some(ch0),
            dropped_packets: std::num::NonZeroU16::new(2).unwrap(),
        }),
    );
    core.advance(ring.seal(ms(1_200)), &mut out);

    assert!(
        core.project_overview()
            .trackers
            .iter()
            .all(|r| r.stay_aligned_locked)
    );
}

#[test]
fn assigning_tracker_sets_upstream_default_manual_mounting_orientation() {
    use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI};

    let mut core = engine();
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(32, 4);
    let ch = channel(1, 0);
    let id = HardwareTrackerId::HidRadioV3 {
        hardware_id: [11; 8],
    };
    admit(&mut ring, 0, open(ch, TransportOrigin::HidV3));
    admit(&mut ring, 0, registered(ch, id.clone(), None));
    core.advance(ring.seal(ms(0)), &mut out);
    let tracker = core.project_overview().trackers[0].key;

    let cases: [(
        Bone,
        Rotation<slimevr_domain::SensorSpace, slimevr_domain::BoneSpace>,
    ); 7] = [
        (Bone::Hip, Rotation::IDENTITY),
        (Bone::LowerChest, Rotation::IDENTITY),
        (
            Bone::LeftLowerArm,
            Rotation::from_axis_angle(Vector::Y, FRAC_PI_2),
        ),
        (
            Bone::RightHand,
            Rotation::from_axis_angle(Vector::Y, -FRAC_PI_2),
        ),
        (
            Bone::LeftUpperArm,
            Rotation::from_axis_angle(Vector::Y, 3.0 * FRAC_PI_4),
        ),
        (
            Bone::RightLowerLeg,
            Rotation::from_axis_angle(Vector::Y, -3.0 * FRAC_PI_4),
        ),
        (Bone::Head, Rotation::from_axis_angle(Vector::Y, PI)),
    ];

    for (idx, (bone, expected)) in cases.into_iter().enumerate() {
        let step = (idx + 1) as u64;
        admit(
            &mut ring,
            step,
            command(
                step,
                Command::AssignTracker {
                    tracker,
                    epoch: ProfileEpoch(0),
                    bone: Some(bone),
                },
            ),
        );
        core.advance(ring.seal(ms(step)), &mut out);
        let latest_save = out
            .effects
            .iter()
            .rev()
            .find_map(|effect| match effect {
                EngineEffect::ScheduleSave { snapshot, .. } => Some(snapshot),
                _ => None,
            })
            .unwrap();
        let saved = latest_save.devices().tracker(&id).unwrap();
        let actual = saved.mounting_orientation;
        let expected_xyzw = expected.xyzw();
        for axis in 0..4 {
            assert!(
                (actual[axis] - expected_xyzw[axis]).abs() < 1e-5,
                "bone {bone:?}: expected {expected_xyzw:?}, got {actual:?}"
            );
        }
    }
}

#[test]
fn reset_settings_restores_default_profiles_and_values() {
    let mut core = engine();
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(16, 4);
    let mut custom = SettingsProfile::default();
    custom.set_stay_aligned_enabled(true);
    core.register_settings_profile("custom".into(), custom);
    admit(
        &mut ring,
        0,
        command(1, Command::SwitchSettingsProfile("custom".into())),
    );
    admit(
        &mut ring,
        0,
        command(
            2,
            Command::SetEngineSetting {
                key: "magnetometer".into(),
                json: "true".into(),
            },
        ),
    );
    admit(&mut ring, 1, command(3, Command::ResetSettings));
    core.advance(ring.seal(ms(1)), &mut out);

    let overview = core.project_overview();
    assert_eq!(overview.active_settings_profile.as_ref(), "default");
    assert_eq!(overview.active_user_profile.as_ref(), "default");
    let latest_save = out
        .effects
        .iter()
        .rev()
        .find_map(|effect| match effect {
            EngineEffect::ScheduleSave { snapshot, .. } => Some(snapshot),
            _ => None,
        })
        .unwrap();
    assert!(!latest_save.settings().global_mag_enabled());
    assert!(!latest_save.settings().stay_aligned_enabled());
}

#[test]
fn raw_rotation_deg_keeps_raw_attitude_under_mounting_and_full_reset() {
    let mut core = engine();
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(16, 4);
    let ch = channel(1, 0);
    let id = HardwareTrackerId::HidRadioV3 {
        hardware_id: [9; 8],
    };
    admit(&mut ring, 0, open(ch, TransportOrigin::HidV3));
    admit(&mut ring, 0, registered(ch, id, None));
    let sample_yxz = |at: u64, pitch_deg: f32, yaw_deg: f32, roll_deg: f32| {
        let orientation = Rotation::<WorldSpace, WorldSpace>::from_euler_yxz(
            pitch_deg.to_radians(),
            yaw_deg.to_radians(),
            roll_deg.to_radians(),
        );
        WorldInput::Ingress(IngressEvent::Sample {
            channel: ch,
            sample: RawSample {
                captured_at: CaptureTime(ms(at)),
                pose_time: PoseTime(ms(at)),
                rotation: Some(RawRotation::from_wire_xyzw(orientation.xyzw())),
                position: None,
                accel_mps2: None,
                mag_ut: None,
            },
        })
    };
    admit(&mut ring, 0, sample_yxz(0, 15.0, 30.0, -10.0));
    core.advance(ring.seal(ms(0)), &mut out);

    let unassigned = &core.project_overview().trackers[0];
    assert_eq!(unassigned.raw_rotation_deg, Some([15.0, 30.0, -10.0]));
    assert_eq!(unassigned.rotation_deg, Some([15.0, 30.0, -10.0]));

    let tracker = unassigned.key;
    admit(
        &mut ring,
        10,
        command(
            1,
            Command::AssignTracker {
                tracker,
                epoch: ProfileEpoch(0),
                bone: Some(Bone::Hip),
            },
        ),
    );
    admit(
        &mut ring,
        10,
        command(
            2,
            Command::ManualMounting {
                tracker,
                mounting: Rotation::from_euler_yxz(0.0, 45.0_f32.to_radians(), 0.0),
            },
        ),
    );
    admit(&mut ring, 20, sample_yxz(20, 0.0, 30.0, 0.0));
    admit(&mut ring, 20, command(3, Command::Reset(ResetKind::Full)));
    admit(&mut ring, 30, sample_yxz(30, 0.0, 30.0, 0.0));
    core.advance(ring.seal(ms(30)), &mut out);

    let reset_row = &core.project_overview().trackers[0];
    assert_eq!(reset_row.raw_rotation_deg, Some([0.0, 30.0, 0.0]));
    let calibrated = reset_row.rotation_deg.expect("calibrated rotation");
    assert!(
        calibrated.iter().all(|angle| angle.abs() < 0.05),
        "expected calibrated orientation near zero after full reset, got {calibrated:?}"
    );

    admit(&mut ring, 40, sample_yxz(40, 10.0, 50.0, -5.0));
    core.advance(ring.seal(ms(40)), &mut out);

    let moved_row = &core.project_overview().trackers[0];
    assert_eq!(moved_row.raw_rotation_deg, Some([10.0, 50.0, -5.0]));
    assert_ne!(moved_row.rotation_deg, moved_row.raw_rotation_deg);
}

#[test]
fn set_error_reporting_consent_updates_global_snapshot_and_receipts() {
    let mut core = engine();
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(16, 4);

    let reply_for = |effects: &[EngineEffect], ticket: u64| {
        effects
            .iter()
            .rev()
            .find_map(|effect| match effect {
                EngineEffect::CommandReply { ticket_id, result } if ticket_id.get() == ticket => {
                    Some(*result)
                }
                _ => None,
            })
            .expect("missing command reply")
    };
    let save_count = |effects: &[EngineEffect]| {
        effects
            .iter()
            .filter(|effect| matches!(effect, EngineEffect::ScheduleSave { .. }))
            .count()
    };
    let latest_save = |effects: &[EngineEffect]| {
        effects
            .iter()
            .rev()
            .find_map(|effect| match effect {
                EngineEffect::ScheduleSave { snapshot, .. } => Some(snapshot.clone()),
                _ => None,
            })
            .expect("missing scheduled save")
    };

    admit(
        &mut ring,
        0,
        command(1, Command::SetErrorReportingConsent { allowed: true }),
    );
    core.advance(ring.seal(ms(0)), &mut out);
    let rev1 = match reply_for(&out.effects, 1).unwrap() {
        CommandReceipt::Applied { accepted_rev } => accepted_rev,
        other => panic!("expected Applied receipt, got {other:?}"),
    };
    assert_eq!(save_count(&out.effects), 1);
    let snap1 = latest_save(&out.effects);
    assert_eq!(snap1.global().error_reporting.consent, "ALLOWED");
    assert!(snap1.global().error_reporting.consent_version >= 1);

    admit(
        &mut ring,
        1,
        command(2, Command::SetErrorReportingConsent { allowed: true }),
    );
    core.advance(ring.seal(ms(1)), &mut out);
    assert_eq!(
        reply_for(&out.effects, 2).unwrap(),
        CommandReceipt::Unchanged { current_rev: rev1 }
    );
    assert_eq!(save_count(&out.effects), 1);

    admit(
        &mut ring,
        2,
        command(3, Command::SetErrorReportingConsent { allowed: false }),
    );
    core.advance(ring.seal(ms(2)), &mut out);
    let rev2 = match reply_for(&out.effects, 3).unwrap() {
        CommandReceipt::Applied { accepted_rev } => accepted_rev,
        other => panic!("expected Applied receipt, got {other:?}"),
    };
    assert!(rev2 > rev1);
    assert_eq!(save_count(&out.effects), 2);
    let snap2 = latest_save(&out.effects);
    assert_eq!(snap2.global().error_reporting.consent, "DENIED");
    assert!(snap2.global().error_reporting.consent_version >= 1);

    admit(
        &mut ring,
        3,
        command(4, Command::SetErrorReportingConsent { allowed: false }),
    );
    core.advance(ring.seal(ms(3)), &mut out);
    assert_eq!(
        reply_for(&out.effects, 4).unwrap(),
        CommandReceipt::Unchanged { current_rev: rev2 }
    );
    assert_eq!(save_count(&out.effects), 2);
}

#[test]
fn packet_loss_accumulates_over_five_second_rolling_window() {
    let mut core = engine();
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(16, 4);
    let ch = channel(1, 0);
    admit(&mut ring, 0, open(ch, TransportOrigin::HidV3));
    admit(
        &mut ring,
        0,
        registered(
            ch,
            HardwareTrackerId::HidRadioV3 {
                hardware_id: [1; 8],
            },
            None,
        ),
    );
    core.advance(ring.seal(ms(0)), &mut out);

    for sec in 1..=5 {
        admit(
            &mut ring,
            sec,
            WorldInput::Ingress(IngressEvent::PacketLoss {
                channel: ch,
                captured_at: CaptureTime(ms(sec * 1000)),
                received: 200,
                lost: 1,
            }),
        );
        core.advance(ring.seal(ms(sec * 1000)), &mut out);
    }

    let five_sec = core.project_overview();
    assert_eq!(five_sec.trackers[0].packets_received, Some(1000));
    assert_eq!(five_sec.trackers[0].packets_lost, Some(5));
    assert_eq!(five_sec.trackers[0].total_packets_received, Some(1000));
    assert_eq!(five_sec.trackers[0].total_packets_lost, Some(5));
    let expected = 5.0f32 / 1005.0f32;
    assert!((five_sec.trackers[0].packet_loss_pct.unwrap() - expected).abs() < 1e-6);

    admit(
        &mut ring,
        6,
        WorldInput::Ingress(IngressEvent::PacketLoss {
            channel: ch,
            captured_at: CaptureTime(ms(6000)),
            received: 200,
            lost: 0,
        }),
    );
    core.advance(ring.seal(ms(6000)), &mut out);
    let six_sec = core.project_overview();
    assert_eq!(six_sec.trackers[0].packets_received, Some(1000));
    assert_eq!(six_sec.trackers[0].packets_lost, Some(4));
    assert_eq!(six_sec.trackers[0].total_packets_received, Some(1200));
    assert_eq!(six_sec.trackers[0].total_packets_lost, Some(5));
    let expected_six = 4.0f32 / 1004.0f32;
    assert!((six_sec.trackers[0].packet_loss_pct.unwrap() - expected_six).abs() < 1e-6);

    admit(
        &mut ring,
        7,
        WorldInput::Ingress(IngressEvent::PacketLoss {
            channel: ch,
            captured_at: CaptureTime(ms(7000)),
            received: 0,
            lost: 0,
        }),
    );
    core.advance(ring.seal(ms(7000)), &mut out);
    let seven_sec = core.project_overview();
    assert_eq!(seven_sec.trackers[0].packets_received, Some(800));
    assert_eq!(seven_sec.trackers[0].packets_lost, Some(3));
    assert_eq!(seven_sec.trackers[0].total_packets_received, Some(1200));
    assert_eq!(seven_sec.trackers[0].total_packets_lost, Some(5));
}

#[test]
fn yaw_reset_smooth_time_steps_quadratic_ease_and_completes() {
    let mut core = engine();
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(32, 4);

    let smooth =
        SettingsProfile::from_json(r#"{"resetsConfig": {"yawResetSmoothTime": 0.4}}"#).unwrap();
    core.register_settings_profile("smooth".into(), smooth);
    admit(
        &mut ring,
        0,
        command(1, Command::SwitchSettingsProfile("smooth".into())),
    );

    let ref_ch = channel(1, 0);
    let hip_ch = channel(2, 0);
    admit(&mut ring, 0, open(ref_ch, TransportOrigin::Driver));
    admit(
        &mut ring,
        0,
        WorldInput::Ingress(IngressEvent::TrackerRegistered {
            channel: ref_ch,
            identity: TrackerIdentity::Persistent(HardwareTrackerId::Driver {
                hardware_id: "hmd".into(),
            }),
            meta: TrackerHardwareMeta {
                intended_role: Some(Bone::Head),
                reliable_reference: true,
                ..TrackerHardwareMeta::default()
            },
        }),
    );
    admit(&mut ring, 0, open(hip_ch, TransportOrigin::HidV3));
    let hip_id = HardwareTrackerId::HidRadioV3 {
        hardware_id: [7; 8],
    };
    admit(&mut ring, 0, registered(hip_ch, hip_id.clone(), None));
    core.advance(ring.seal(ms(0)), &mut out);
    let hip_key = core
        .project_overview()
        .trackers
        .iter()
        .find(|r| r.identity == TrackerIdentity::Persistent(hip_id.clone()))
        .unwrap()
        .key;
    admit(
        &mut ring,
        2,
        command(
            2,
            Command::AssignTracker {
                tracker: hip_key,
                epoch: core.project_overview().profile_epoch,
                bone: Some(Bone::Hip),
            },
        ),
    );
    let hip_sample = |at: u64, yaw_deg: f32| yaw_sample(hip_ch, at, yaw_deg);
    let hmd_sample = |at: u64| {
        WorldInput::Ingress(IngressEvent::Sample {
            channel: ref_ch,
            sample: RawSample {
                captured_at: CaptureTime(ms(at)),
                pose_time: PoseTime(ms(at)),
                rotation: Some(RawRotation::from_wire_xyzw([0.0, 0.0, 0.0, 1.0])),
                position: Some(slimevr_domain::Point::new(0.0, 1.65, 0.0)),
                accel_mps2: None,
                mag_ut: None,
            },
        })
    };

    admit(&mut ring, 4, hmd_sample(4));
    admit(&mut ring, 4, hip_sample(4, 0.0));
    core.advance(ring.seal(ms(4)), &mut out);

    // Full reset, then first Yaw reset (heading_correction transitions from IDENTITY -> non-identity).
    admit(&mut ring, 10, command(3, Command::Reset(ResetKind::Full)));
    admit(&mut ring, 20, hip_sample(20, 40.0));
    admit(&mut ring, 20, command(4, Command::Reset(ResetKind::Yaw)));
    core.advance(ring.seal(ms(20)), &mut out);

    // Second Yaw reset from non-identity (40 deg rotated -> 90 deg rotated) starts smoothing at t=100ms.
    admit(&mut ring, 100, hip_sample(100, 130.0));
    admit(&mut ring, 100, command(5, Command::Reset(ResetKind::Yaw)));
    core.advance(ring.seal(ms(100)), &mut out);

    let at_start = core
        .project_overview()
        .trackers
        .iter()
        .find(|r| r.key == hip_key)
        .unwrap()
        .clone();
    // At t = 0, calibrated yaw is still ~90° (40° offset from 130°).
    let start_yaw = at_start.rotation_deg.unwrap()[1];
    assert!(
        (start_yaw - 90.0).abs() < 0.5,
        "expected yaw near 90 deg at smoothing start, got {start_yaw}"
    );

    // At t = 0.5 (300ms = 100ms + 200ms), t^2 = 0.25 -> 25% of the way from 90° to 0° (~67.5°).
    core.advance(
        SealedAdvance {
            horizon: ms(300),
            events: &[],
        },
        &mut out,
    );
    let at_mid = core
        .project_overview()
        .trackers
        .iter()
        .find(|r| r.key == hip_key)
        .unwrap()
        .clone();
    assert!(at_mid.row_revision > at_start.row_revision);
    let mid_yaw = at_mid.rotation_deg.unwrap()[1];
    assert!(
        (mid_yaw - 67.5).abs() < 1.0,
        "expected quadratic ease midpoint near 67.5 deg (t^2 = 0.25), got {mid_yaw}"
    );

    // At t >= 1.0 (500ms = 100ms + 400ms), smoothing completes to 0°.
    core.advance(
        SealedAdvance {
            horizon: ms(500),
            events: &[],
        },
        &mut out,
    );
    let at_end = core
        .project_overview()
        .trackers
        .iter()
        .find(|r| r.key == hip_key)
        .unwrap()
        .clone();
    assert!(at_end.row_revision > at_mid.row_revision);
    let end_yaw = at_end.rotation_deg.unwrap()[1];
    assert!(
        end_yaw.abs() < 0.5,
        "expected yaw near 0 deg at smoothing completion, got {end_yaw}"
    );
}

#[test]
fn stay_aligned_invalidated_on_manual_and_assignment_mounting() {
    let mut core = engine();
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(32, 4);
    let mut settings = SettingsProfile::default();
    settings.set_stay_aligned_enabled(true);
    core.register_settings_profile("sa".into(), settings);
    admit(
        &mut ring,
        0,
        command(1, Command::SwitchSettingsProfile("sa".into())),
    );

    let ch0 = channel(1, 0);
    let ch1 = channel(1, 1);
    admit(&mut ring, 0, open(ch0, TransportOrigin::HidV3));
    admit(
        &mut ring,
        0,
        registered_with_mag(
            ch0,
            HardwareTrackerId::HidRadioV3 {
                hardware_id: [10; 8],
            },
            Some(Bone::Hip),
            16,
            false,
            false,
        ),
    );
    admit(
        &mut ring,
        0,
        registered_with_mag(
            ch1,
            HardwareTrackerId::HidRadioV3 {
                hardware_id: [11; 8],
            },
            Some(Bone::UpperChest),
            16,
            false,
            false,
        ),
    );
    for ch in [ch0, ch1] {
        admit(&mut ring, 0, yaw_sample(ch, 0, 0.0));
    }
    core.advance(ring.seal(ms(0)), &mut out);

    // Lock both trackers at rest and drift slightly so Stay Aligned accumulates yaw.
    for ch in [ch0, ch1] {
        admit(&mut ring, 1_100, yaw_sample(ch, 1_100, 0.01));
    }
    for (t, deg) in [(1_500, 1.0), (2_500, 1.01), (3_500, 1.02)] {
        for ch in [ch0, ch1] {
            admit(&mut ring, t, yaw_sample(ch, t, deg));
        }
    }
    core.advance(ring.seal(ms(3_500)), &mut out);

    let before = core.project_overview();
    let k0 = before.trackers[0].key;
    let k1 = before.trackers[1].key;
    assert!(before.trackers[0].stay_aligned_locked);
    assert!(before.trackers[0].stay_aligned_yaw_deg.unwrap().abs() > 0.05);
    assert!(before.trackers[1].stay_aligned_locked);

    // Manual mounting invalidates Stay Aligned on k0.
    admit(
        &mut ring,
        3_600,
        command(
            2,
            Command::ManualMounting {
                tracker: k0,
                mounting: Rotation::from_axis_angle(Vector::Y, std::f32::consts::FRAC_PI_2),
            },
        ),
    );
    core.advance(ring.seal(ms(3_600)), &mut out);
    let after_manual = core.project_overview();
    let row0 = after_manual.trackers.iter().find(|r| r.key == k0).unwrap();
    assert!(!row0.stay_aligned_locked);
    assert_eq!(row0.stay_aligned_yaw_deg, Some(0.0));

    // Assigning k1 to another bone (applying default_manual_mounting) invalidates Stay Aligned on k1.
    admit(
        &mut ring,
        3_700,
        command(
            3,
            Command::AssignTracker {
                tracker: k1,
                epoch: after_manual.profile_epoch,
                bone: Some(Bone::LeftLowerLeg),
            },
        ),
    );
    core.advance(ring.seal(ms(3_700)), &mut out);
    let after_assign = core.project_overview();
    let row1 = after_assign.trackers.iter().find(|r| r.key == k1).unwrap();
    assert!(!row1.stay_aligned_locked);
    assert_eq!(row1.stay_aligned_yaw_deg, Some(0.0));
}

#[test]
fn tracking_paused_propagates_to_overview_and_coalescer() {
    use crate::{OverviewCadence, OverviewCoalescer};

    let mut core = engine();
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(16, 4);
    let mut ui = OverviewCoalescer::new(OverviewCadence::Normal);

    assert!(!core.project_overview().tracking_paused);
    let baseline = ui
        .poll(ms(0), core.overview_revision(), || core.project_overview())
        .unwrap();
    assert!(!baseline.header.unwrap().tracking_paused);

    admit(&mut ring, 100, command(1, Command::SetPauseTracking(true)));
    core.advance(ring.seal(ms(100)), &mut out);
    assert!(core.project_overview().tracking_paused);
    let delta = ui
        .poll(ms(100), core.overview_revision(), || {
            core.project_overview()
        })
        .unwrap();
    assert!(delta.header.unwrap().tracking_paused);

    admit(&mut ring, 200, command(2, Command::SetPauseTracking(false)));
    core.advance(ring.seal(ms(200)), &mut out);
    assert!(!core.project_overview().tracking_paused);
    let resumed = ui
        .poll(ms(200), core.overview_revision(), || {
            core.project_overview()
        })
        .unwrap();
    assert!(!resumed.header.unwrap().tracking_paused);
}

#[test]
fn tracker_status_updated_sets_error_without_unpairing_and_updates_rest_calibration() {
    let mut core = engine();
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(16, 4);
    let ch = channel(1, 0);
    let id = HardwareTrackerId::Udp {
        device_mac_or_host: "AA:BB:CC:DD:EE:01".into(),
        sensor_index: 0,
    };
    admit(&mut ring, 0, open(ch, TransportOrigin::Udp));
    admit(&mut ring, 0, registered(ch, id, None));
    core.advance(ring.seal(ms(0)), &mut out);

    let key = core.project_overview().trackers[0].key;
    admit(
        &mut ring,
        2,
        command(
            1,
            Command::AssignTracker {
                tracker: key,
                epoch: core.project_overview().profile_epoch,
                bone: Some(Bone::Hip),
            },
        ),
    );
    admit(&mut ring, 2, sample(ch, 2, 0.2));
    core.advance(ring.seal(ms(2)), &mut out);
    assert_eq!(
        core.calibration_status().tracked_physical_bones,
        1 << Bone::Hip.index()
    );
    assert_eq!(
        core.tracker_facts(key).unwrap().completed_rest_calibration,
        None
    );

    admit(
        &mut ring,
        100,
        WorldInput::Ingress(IngressEvent::TrackerStatusUpdated {
            channel: ch,
            status: TrackerStatus::Error,
            completed_rest_calibration: Some(false),
        }),
    );
    core.advance(ring.seal(ms(100)), &mut out);

    let error_overview = core.project_overview();
    assert_eq!(error_overview.trackers.len(), 1);
    assert_eq!(error_overview.trackers[0].key, key);
    assert_eq!(error_overview.trackers[0].status, TrackerStatus::Error);
    assert_eq!(
        core.tracker_facts(key).unwrap().completed_rest_calibration,
        Some(false)
    );
    assert_eq!(core.calibration_status().tracked_physical_bones, 0);

    admit(
        &mut ring,
        200,
        WorldInput::Ingress(IngressEvent::TrackerStatusUpdated {
            channel: ch,
            status: TrackerStatus::Active(ActiveStatus::Ok),
            completed_rest_calibration: Some(true),
        }),
    );
    core.advance(ring.seal(ms(200)), &mut out);

    let ok_overview = core.project_overview();
    assert_eq!(
        ok_overview.trackers[0].status,
        TrackerStatus::Active(ActiveStatus::Ok)
    );
    assert_eq!(
        core.tracker_facts(key).unwrap().completed_rest_calibration,
        Some(true)
    );
    assert_eq!(
        core.calibration_status().tracked_physical_bones,
        1 << Bone::Hip.index()
    );
}

#[test]
fn udp_timeout_delay_adds_to_udp_timeout() {
    let mut core = engine();
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(16, 4);

    let settings =
        SettingsProfile::from_json(r#"{"trackersConfig": {"timeoutDelay": 10.0}}"#).unwrap();
    core.register_settings_profile("udp".into(), settings);
    admit(
        &mut ring,
        0,
        command(1, Command::SwitchSettingsProfile("udp".into())),
    );

    let ch = channel(1, 0);
    admit(&mut ring, 0, open(ch, TransportOrigin::Udp));
    admit(
        &mut ring,
        0,
        registered(
            ch,
            HardwareTrackerId::Udp {
                device_mac_or_host: "11:22:33:44:55:66".into(),
                sensor_index: 0,
            },
            Some(Bone::Hip),
        ),
    );
    admit(&mut ring, 0, sample(ch, 0, 0.0));
    core.advance(ring.seal(ms(0)), &mut out);

    // At 5_000 ms (UDP_TIMEOUT), tracker transitions to TimedOut.
    core.advance(
        SealedAdvance {
            horizon: ms(5_000),
            events: &[],
        },
        &mut out,
    );
    assert_eq!(
        core.project_overview().trackers[0].status,
        TrackerStatus::Active(ActiveStatus::TimedOut)
    );

    // At 14_999 ms (< UDP_TIMEOUT + 10s), tracker is still TimedOut (not Disconnected).
    core.advance(
        SealedAdvance {
            horizon: ms(14_999),
            events: &[],
        },
        &mut out,
    );
    assert_eq!(
        core.project_overview().trackers[0].status,
        TrackerStatus::Active(ActiveStatus::TimedOut)
    );

    // At 15_000 ms (UDP_TIMEOUT + 10s), tracker disconnects.
    core.advance(
        SealedAdvance {
            horizon: ms(15_000),
            events: &[],
        },
        &mut out,
    );
    assert_eq!(
        core.project_overview().trackers[0].status,
        TrackerStatus::Disconnected
    );
}

#[test]
fn profile_catalog_returns_sorted_deduplicated_active_and_inactive_profiles() {
    use crate::ProfileCatalog;
    use slimevr_state::UserProfile;

    let mut core = engine();
    assert_eq!(
        core.profile_catalog(),
        ProfileCatalog {
            settings: vec!["default".to_owned()],
            user: vec!["default".to_owned()],
        }
    );

    core.register_settings_profile("zebra".to_owned(), SettingsProfile::default());
    core.register_settings_profile("alpha".to_owned(), SettingsProfile::default());
    core.register_settings_profile("default".to_owned(), SettingsProfile::default());
    core.register_user_profile("tall".to_owned(), UserProfile::default());
    core.register_user_profile("short".to_owned(), UserProfile::default());

    assert_eq!(
        core.profile_catalog(),
        ProfileCatalog {
            settings: vec!["alpha".to_owned(), "default".to_owned(), "zebra".to_owned()],
            user: vec!["default".to_owned(), "short".to_owned(), "tall".to_owned()],
        }
    );

    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(16, 4);
    admit(
        &mut ring,
        0,
        command(1, Command::SwitchSettingsProfile("zebra".into())),
    );
    core.advance(ring.seal(ms(0)), &mut out);
    assert_eq!(
        core.profile_catalog().settings,
        vec!["alpha".to_owned(), "default".to_owned(), "zebra".to_owned()]
    );
}

fn sample_pose(
    channel: LiveChannel,
    at: u64,
    rotation: Option<Rotation<WorldSpace, WorldSpace>>,
    position: Option<slimevr_domain::Point<WorldSpace>>,
) -> WorldInput {
    WorldInput::Ingress(IngressEvent::Sample {
        channel,
        sample: RawSample {
            captured_at: CaptureTime(ms(at)),
            pose_time: PoseTime(ms(at)),
            rotation: rotation.map(|r| RawRotation::from_wire_xyzw(r.xyzw())),
            position,
            accel_mps2: None,
            mag_ut: None,
        },
    })
}

#[test]
fn occluded_input_holds_last_valid_pose_until_disconnected() {
    let mut core = engine();
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(32, 4);
    let ch = channel(1, 0);
    let head_ch = channel(2, 0);
    let id = HardwareTrackerId::Driver {
        hardware_id: "vr-hip".into(),
    };
    admit(&mut ring, 0, open(head_ch, TransportOrigin::Driver));
    admit(
        &mut ring,
        0,
        registered(
            head_ch,
            HardwareTrackerId::Driver {
                hardware_id: "vr-head".into(),
            },
            Some(Bone::Head),
        ),
    );
    admit(&mut ring, 0, open(ch, TransportOrigin::Driver));
    admit(&mut ring, 0, registered(ch, id, Some(Bone::Hip)));
    let turned = Rotation::<WorldSpace, WorldSpace>::from_euler_yxz(0.0, 0.6, 0.0);
    admit(
        &mut ring,
        2,
        sample_pose(head_ch, 2, Some(Rotation::IDENTITY), None),
    );
    admit(&mut ring, 2, sample_pose(ch, 2, Some(turned), None));
    core.advance(ring.seal(ms(2)), &mut out);
    let before = out.poses.last().unwrap().bones[Bone::Hip.index()].geometric_orientation;
    assert!(before.angle_between(Rotation::IDENTITY) > 0.3);

    admit(
        &mut ring,
        4,
        WorldInput::Ingress(IngressEvent::OcclusionChanged {
            channel: ch,
            occluded: true,
        }),
    );
    core.advance(ring.seal(ms(4)), &mut out);
    let occluded_pose = out.poses.last().unwrap().bones[Bone::Hip.index()].geometric_orientation;
    assert!(
        occluded_pose.angle_between(before) < 1e-4,
        "occluded tracker should hold last valid pose"
    );

    admit(&mut ring, 6, close(ch));
    core.advance(ring.seal(ms(6)), &mut out);
    let cleared = out.poses.last().unwrap().bones[Bone::Hip.index()].geometric_orientation;
    assert!(
        cleared.angle_between(before) > 0.3,
        "disconnected tracker should clear bone input"
    );
}

#[test]
fn reassigning_reliable_reference_drops_reliable_reference_privileges() {
    let mut core = engine();
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(32, 4);
    let ch = channel(1, 0);
    let id = HardwareTrackerId::Driver {
        hardware_id: "hmd-ref".into(),
    };
    admit(&mut ring, 0, open(ch, TransportOrigin::Driver));
    admit(
        &mut ring,
        0,
        WorldInput::Ingress(IngressEvent::TrackerRegistered {
            channel: ch,
            identity: TrackerIdentity::Persistent(id),
            meta: TrackerHardwareMeta {
                intended_role: Some(Bone::Head),
                reliable_reference: true,
                ..TrackerHardwareMeta::default()
            },
        }),
    );
    let tilted = Rotation::<WorldSpace, WorldSpace>::from_euler_yxz(0.5, 0.0, 0.0);
    admit(
        &mut ring,
        2,
        sample_pose(
            ch,
            2,
            Some(tilted),
            Some(slimevr_domain::Point::new(0.0, 1.6, 0.0)),
        ),
    );
    core.advance(ring.seal(ms(2)), &mut out);

    // While assigned to intended role (Head), full reset preserves raw attitude.
    admit(&mut ring, 4, command(1, Command::Reset(ResetKind::Full)));
    core.advance(ring.seal(ms(4)), &mut out);
    let key = core.project_overview().trackers[0].key;
    let head_rot = out.poses.last().unwrap().bones[Bone::Head.index()].geometric_orientation;
    assert!(head_rot.angle_between(tilted.into_space()) < 1e-3);

    // Reassign to UpperChest: reliable-reference privileges must be dropped so full reset aligns attitude.
    admit(
        &mut ring,
        6,
        command(
            2,
            Command::AssignTracker {
                tracker: key,
                bone: Some(Bone::UpperChest),
                epoch: ProfileEpoch(0),
            },
        ),
    );
    admit(
        &mut ring,
        8,
        sample_pose(
            ch,
            8,
            Some(tilted),
            Some(slimevr_domain::Point::new(0.0, 1.6, 0.0)),
        ),
    );
    admit(&mut ring, 10, command(3, Command::Reset(ResetKind::Full)));
    core.advance(ring.seal(ms(10)), &mut out);
    core.advance(ring.seal(ms(3100)), &mut out);
    let chest_rot = out.poses.last().unwrap().bones[Bone::UpperChest.index()].geometric_orientation;
    let chest_up = chest_rot.rotate_vector(slimevr_domain::Vector::Y);
    assert!(
        chest_up.0[1] > 0.99,
        "reassigned reference tracker should have attitude calibrated by full reset, got up={chest_up:?}"
    );
}

#[test]
fn repeated_identical_poses_do_not_restart_interpolation() {
    let mut core = engine();
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(32, 4);
    let ch = channel(1, 0);
    let id = HardwareTrackerId::Udp {
        device_mac_or_host: "AA:BB:CC:DD:EE:09".into(),
        sensor_index: 0,
    };
    admit(&mut ring, 0, open(ch, TransportOrigin::Udp));
    admit(&mut ring, 0, registered(ch, id, Some(Bone::Hip)));
    let start = Rotation::<WorldSpace, WorldSpace>::IDENTITY;
    let target = Rotation::<WorldSpace, WorldSpace>::from_euler_yxz(0.0, 0.8, 0.0);
    admit(&mut ring, 0, sample_pose(ch, 0, Some(start), None));
    core.advance(ring.seal(ms(0)), &mut out);

    admit(&mut ring, 10, sample_pose(ch, 10, Some(target), None));
    core.advance(ring.seal(ms(10)), &mut out);
    let mid = out.poses.last().unwrap().bones[Bone::Hip.index()].geometric_orientation;

    // Compare advancing to ms(14) with vs without a duplicate identical pose at ms(12):
    // the duplicate must not restart interpolation, so both produce identical orientation.
    let mut baseline = engine();
    let mut base_out = Collect::default();
    let mut base_ring = AdmissionRing::new(32, 4);
    admit(&mut base_ring, 0, open(ch, TransportOrigin::Udp));
    admit(
        &mut base_ring,
        0,
        registered(
            ch,
            HardwareTrackerId::Udp {
                device_mac_or_host: "AA:BB:CC:DD:EE:09".into(),
                sensor_index: 0,
            },
            Some(Bone::Hip),
        ),
    );
    admit(&mut base_ring, 0, sample_pose(ch, 0, Some(start), None));
    baseline.advance(base_ring.seal(ms(0)), &mut base_out);
    admit(&mut base_ring, 10, sample_pose(ch, 10, Some(target), None));
    baseline.advance(base_ring.seal(ms(10)), &mut base_out);
    baseline.advance(base_ring.seal(ms(12)), &mut base_out);
    let expected = base_out.poses.last().unwrap().bones[Bone::Hip.index()].geometric_orientation;

    admit(&mut ring, 12, sample_pose(ch, 12, Some(target), None));
    core.advance(ring.seal(ms(12)), &mut out);
    let after = out.poses.last().unwrap().bones[Bone::Hip.index()].geometric_orientation;
    assert!(
        after.angle_between(expected) < 1e-6,
        "identical pose must not restart interpolation (mid={mid:?}, after={after:?}, expected={expected:?})"
    );
}

#[test]
fn height_calibration_uses_lowest_positional_hand_across_both_controllers() {
    let mut core = engine();
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(64, 4);
    let head_ch = channel(1, 0);
    let left_ch = channel(1, 1);
    let right_ch = channel(1, 2);
    admit(&mut ring, 0, open(head_ch, TransportOrigin::Driver));
    admit(
        &mut ring,
        0,
        registered(
            head_ch,
            HardwareTrackerId::Driver {
                hardware_id: "hmd".into(),
            },
            Some(Bone::Head),
        ),
    );
    admit(
        &mut ring,
        0,
        registered(
            left_ch,
            HardwareTrackerId::Driver {
                hardware_id: "left".into(),
            },
            Some(Bone::LeftHand),
        ),
    );
    admit(
        &mut ring,
        0,
        registered(
            right_ch,
            HardwareTrackerId::Driver {
                hardware_id: "right".into(),
            },
            Some(Bone::RightHand),
        ),
    );
    admit(&mut ring, 0, command(1, Command::StartHeightCalibration));
    core.advance(ring.seal(ms(0)), &mut out);

    let down =
        Rotation::<WorldSpace, WorldSpace>::from_euler_yxz(-std::f32::consts::FRAC_PI_2, 0.0, 0.0);
    for t in (16..=400).step_by(16) {
        // Left hand is held high (y = 1.1), right hand is on the floor (y = 0.02, pointing down).
        admit(
            &mut ring,
            t,
            sample_pose(
                left_ch,
                t,
                Some(Rotation::IDENTITY),
                Some(slimevr_domain::Point::new(-0.3, 1.1, 0.0)),
            ),
        );
        admit(
            &mut ring,
            t,
            sample_pose(
                right_ch,
                t,
                Some(down),
                Some(slimevr_domain::Point::new(0.3, 0.02, 0.0)),
            ),
        );
        core.advance(ring.seal(ms(t)), &mut out);
    }
    assert_eq!(
        core.calibration_status().height_status,
        slimevr_solver::HeightCalibrationStatus::WaitingForRise
    );
}

#[test]
fn tracker_imu_diagnostics_emit_distinct_raw_and_adjusted_streams_at_source_timestamps() {
    let mut core = engine();
    let mut ring = AdmissionRing::new(32, 8);
    let mut out = Collect::default();
    let ch = channel(1, 0);

    let id = HardwareTrackerId::HidRadioV3 {
        hardware_id: [19; 8],
    };
    admit(&mut ring, 0, open(ch, TransportOrigin::HidV3));
    admit(&mut ring, 0, registered(ch, id, None));
    core.advance(ring.seal(ms(0)), &mut out);

    let overview = core.project_overview();
    let key = overview.trackers[0].key;
    let epoch = overview.profile_epoch;
    admit(
        &mut ring,
        10,
        command(
            1,
            Command::AssignTracker {
                tracker: key,
                epoch,
                bone: Some(Bone::Hip),
            },
        ),
    );
    let base_rot =
        Rotation::<slimevr_domain::SensorSpace, slimevr_domain::WorldSpace>::from_euler_yxz(
            0.0,
            30.0_f32.to_radians(),
            0.0,
        );
    admit(
        &mut ring,
        20,
        WorldInput::Ingress(IngressEvent::Sample {
            channel: ch,
            sample: RawSample {
                captured_at: CaptureTime(ms(18)),
                pose_time: PoseTime(ms(18)),
                rotation: Some(RawRotation::from_wire_xyzw(base_rot.xyzw())),
                position: None,
                accel_mps2: Some(Vector::new(1.0, 0.0, 0.0)),
                mag_ut: None,
            },
        }),
    );
    admit(&mut ring, 30, command(2, Command::Reset(ResetKind::Full)));
    core.advance(ring.seal(ms(30)), &mut out);

    let moved_rot =
        Rotation::<slimevr_domain::SensorSpace, slimevr_domain::WorldSpace>::from_euler_yxz(
            10.0_f32.to_radians(),
            75.0_f32.to_radians(),
            -5.0_f32.to_radians(),
        );
    let source_capture = CaptureTime(ms(42));
    admit(
        &mut ring,
        50,
        WorldInput::Ingress(IngressEvent::Sample {
            channel: ch,
            sample: RawSample {
                captured_at: source_capture,
                pose_time: PoseTime(ms(42)),
                rotation: Some(RawRotation::from_wire_xyzw(moved_rot.xyzw())),
                position: None,
                accel_mps2: Some(Vector::new(2.0, 0.0, 0.0)),
                mag_ut: None,
            },
        }),
    );
    core.advance(ring.seal(ms(50)), &mut out);

    let diag = out
        .imu_samples
        .iter()
        .rev()
        .find(|sample| sample.captured_at == source_capture)
        .expect("diagnostic IMU sample at source CaptureTime");
    assert_eq!(diag.key, key);
    assert_eq!(diag.captured_at, source_capture);
    let raw_rot = diag.raw_rotation_deg.expect("raw rotation");
    let adj_rot = diag.adjusted_rotation_deg.expect("adjusted rotation");
    assert_ne!(raw_rot, adj_rot);
    let raw_acc = diag.raw_accel_mps2.expect("raw acceleration");
    let lin_acc = diag.linear_accel_mps2.expect("linear acceleration");
    assert_eq!(raw_acc, [2.0, 0.0, 0.0]);
    assert_ne!(raw_acc, lin_acc);
}

#[test]
fn reset_tracker_assignments_restores_intended_roles_and_prefers_present_trackers() {
    let mut core = engine();
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(32, 4);

    let driver_ch = channel(1, 0);
    let hid_ch1 = channel(2, 0);
    let hid_ch2 = channel(2, 1);
    admit(&mut ring, 0, open(driver_ch, TransportOrigin::Driver));
    admit(&mut ring, 0, open(hid_ch1, TransportOrigin::HidV3));
    admit(
        &mut ring,
        0,
        registered(
            driver_ch,
            HardwareTrackerId::Driver {
                hardware_id: "hmd".into(),
            },
            Some(Bone::Head),
        ),
    );
    let id1 = HardwareTrackerId::HidRadio {
        wireless_addr: [0xAA, 0xBB, 0xCC, 0xDD, 0xEE, 0x01],
    };
    let id2 = HardwareTrackerId::HidRadio {
        wireless_addr: [0xAA, 0xBB, 0xCC, 0xDD, 0xEE, 0x02],
    };
    admit(&mut ring, 0, registered(hid_ch1, id1.clone(), None));
    admit(
        &mut ring,
        0,
        registered(hid_ch2, id2.clone(), Some(Bone::Hip)),
    );
    core.advance(ring.seal(ms(0)), &mut out);

    let overview = core.project_overview();
    let epoch = overview.profile_epoch;
    let hmd = overview
        .trackers
        .iter()
        .find(|row| row.assigned_bone == Some(Bone::Head))
        .unwrap()
        .key;
    let plain = overview
        .trackers
        .iter()
        .find(|row| row.identity == TrackerIdentity::Persistent(id1.clone()))
        .unwrap()
        .key;
    let hip_intended = overview
        .trackers
        .iter()
        .find(|row| row.identity == TrackerIdentity::Persistent(id2.clone()))
        .unwrap()
        .key;

    // Move HMD off Head, assign plain tracker to UpperChest, and move hip_intended to LeftFoot.
    admit(
        &mut ring,
        10,
        command(
            1,
            Command::AssignTracker {
                tracker: hmd,
                epoch,
                bone: Some(Bone::Neck),
            },
        ),
    );
    admit(
        &mut ring,
        10,
        command(
            2,
            Command::AssignTracker {
                tracker: plain,
                epoch,
                bone: Some(Bone::UpperChest),
            },
        ),
    );
    admit(
        &mut ring,
        10,
        command(
            3,
            Command::AssignTracker {
                tracker: hip_intended,
                epoch,
                bone: Some(Bone::LeftFoot),
            },
        ),
    );
    core.advance(ring.seal(ms(10)), &mut out);

    // Resetting assignments clears plain tracker and restores HMD -> Head and hip_intended -> Hip.
    admit(
        &mut ring,
        20,
        command(4, Command::ResetTrackerAssignments { epoch }),
    );
    core.advance(ring.seal(ms(20)), &mut out);

    let after = core.project_overview();
    let bone_of = |key| {
        after
            .trackers
            .iter()
            .find(|row| row.key == key)
            .and_then(|row| row.assigned_bone)
    };
    assert_eq!(bone_of(hmd), Some(Bone::Head));
    assert_eq!(bone_of(plain), None);
    assert_eq!(bone_of(hip_intended), Some(Bone::Hip));
}

#[test]
fn stay_aligned_recording_respects_mounting_method_and_retains_specific_failure_reasons() {
    use crate::StayAlignedRecordingFailure::{NotCalibrated, WrongPose};
    use crate::StayAlignedRecordingPhase::{Failed, Running};
    use slimevr_domain::StayAlignedPreset::{SittingChair, Standing};

    let mut pose_settings = SettingsProfile::default();
    pose_settings.set_mounting_method(slimevr_state::MountingMethod::Pose);
    let pose_snapshot = slimevr_state::PersistentSnapshot::from_profiles(
        slimevr_domain::Revision(0),
        slimevr_state::GlobalConfig::default(),
        pose_settings,
        slimevr_state::UserProfile::default(),
        slimevr_state::DevicesConfig::default(),
    );
    let mut pose_solver = SkeletonSolver::new([BoneState::DEFAULT; BONE_COUNT]);
    pose_solver.options.smoothing_strength = 0.0;
    pose_solver.options.prediction_strength = 0.0;
    let mut core = TrackingCore::with_snapshot(pose_solver, &pose_snapshot);
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(32, 4);
    let bones = [
        Bone::Hip,
        Bone::LeftUpperLeg,
        Bone::RightUpperLeg,
        Bone::LeftLowerLeg,
        Bone::RightLowerLeg,
        Bone::LeftFoot,
    ];
    admit(&mut ring, 0, open(channel(1, 0), TransportOrigin::Driver));
    for (index, bone) in bones.into_iter().enumerate() {
        let ch = channel(1, index as u16);
        let id = HardwareTrackerId::Driver {
            hardware_id: format!("sa-{bone:?}").into(),
        };
        admit(&mut ring, 0, registered(ch, id, Some(bone)));
        admit(&mut ring, 0, sample(ch, 0, 0.0));
    }
    admit(&mut ring, 0, command(1, Command::Reset(ResetKind::Full)));
    core.advance(ring.seal(ms(0)), &mut out);

    // Default mounting method is Pose (reset_mounting_feet = false): unmounted trackers fail with NotCalibrated.
    admit(
        &mut ring,
        1,
        command(2, Command::StayAlignedRecordPose { pose: Standing }),
    );
    core.advance(ring.seal(ms(1)), &mut out);
    let failed_pose = core.calibration_status().stay_aligned_recording.unwrap();
    assert_eq!(failed_pose.failure, Some(NotCalibrated));
    assert!(matches!(failed_pose.phase, Failed(Some(_))));

    // Switching to Manual mounting allows recording after full reset without mounting reset.
    let mut manual_settings = SettingsProfile::default();
    manual_settings.set_mounting_method(slimevr_state::MountingMethod::Manual);
    let manual_snapshot = slimevr_state::PersistentSnapshot::from_profiles(
        slimevr_domain::Revision(0),
        slimevr_state::GlobalConfig::default(),
        manual_settings,
        slimevr_state::UserProfile::default(),
        slimevr_state::DevicesConfig::default(),
    );
    let mut manual_solver = SkeletonSolver::new([BoneState::DEFAULT; BONE_COUNT]);
    manual_solver.options.smoothing_strength = 0.0;
    manual_solver.options.prediction_strength = 0.0;
    let mut manual_core = TrackingCore::with_snapshot(manual_solver, &manual_snapshot);
    let mut ring = AdmissionRing::new(32, 4);
    admit(&mut ring, 0, open(channel(1, 0), TransportOrigin::Driver));
    for (index, bone) in bones.into_iter().enumerate() {
        let ch = channel(1, index as u16);
        let id = HardwareTrackerId::Driver {
            hardware_id: format!("sa-manual-{bone:?}").into(),
        };
        admit(&mut ring, 0, registered(ch, id, Some(bone)));
        admit(&mut ring, 0, sample(ch, 0, 0.0));
    }
    admit(&mut ring, 0, command(1, Command::Reset(ResetKind::Full)));
    manual_core.advance(ring.seal(ms(0)), &mut out);
    admit(
        &mut ring,
        2,
        command(2, Command::StayAlignedRecordPose { pose: Standing }),
    );
    manual_core.advance(ring.seal(ms(2)), &mut out);
    let running_manual = manual_core
        .calibration_status()
        .stay_aligned_recording
        .unwrap();
    assert_eq!(running_manual.phase, Running);
    assert_eq!(running_manual.failure, None);

    // Settle trackers in Standing pose, then request SittingChair and let it time out -> WrongPose.
    for at in [10, 1020] {
        for index in 0..bones.len() {
            admit(
                &mut ring,
                at,
                sample(channel(1, index as u16), at, 0.001 * at as f32 / 1020.0),
            );
        }
        manual_core.advance(ring.seal(ms(at)), &mut out);
    }
    admit(
        &mut ring,
        1030,
        command(5, Command::StayAlignedRecordPose { pose: SittingChair }),
    );
    manual_core.advance(ring.seal(ms(1030)), &mut out);
    for at in [5000, 9000, 13000] {
        for index in 0..bones.len() {
            admit(&mut ring, at, sample(channel(1, index as u16), at, 0.001));
        }
        manual_core.advance(ring.seal(ms(at)), &mut out);
    }
    manual_core.advance(ring.seal(ms(14030)), &mut out);
    let wrong_pose = manual_core
        .calibration_status()
        .stay_aligned_recording
        .unwrap();
    assert_eq!(wrong_pose.failure, Some(WrongPose));
    assert_eq!(
        wrong_pose.phase,
        Failed(Some(WrongPose.message().to_owned()))
    );
}

#[test]
fn full_reset_while_seated_preserves_prior_floor_level() {
    let mut core = engine();
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(16, 4);
    let head = channel(1, 0);
    let standing_eye_height = slimevr_domain::SkeletonProportions::DEFAULT.eye_height().0;

    admit(&mut ring, 0, open(head, TransportOrigin::Driver));
    admit(
        &mut ring,
        0,
        registered(
            head,
            HardwareTrackerId::Driver {
                hardware_id: "hmd-floor-guard".into(),
            },
            Some(Bone::Head),
        ),
    );
    // Standing Full Reset sets floor near +0.10 m.
    admit(
        &mut ring,
        0,
        WorldInput::Ingress(IngressEvent::Sample {
            channel: head,
            sample: RawSample {
                captured_at: CaptureTime(ms(0)),
                pose_time: PoseTime(ms(0)),
                rotation: Some(RawRotation::from_wire_xyzw([0.0, 0.0, 0.0, 1.0])),
                accel_mps2: None,
                mag_ut: None,
                position: Some(slimevr_domain::Point::new(
                    0.0,
                    standing_eye_height + 0.10,
                    0.0,
                )),
            },
        }),
    );
    admit(&mut ring, 0, command(1, Command::Reset(ResetKind::Full)));
    core.advance(ring.seal(ms(0)), &mut out);
    let calibrated_floor = core.floor_level().0;
    assert!((calibrated_floor - 0.10).abs() < 1e-4);

    // Seated Full Reset (45 cm lower) must preserve the +0.10 m floor rather than dragging it to -0.35 m.
    admit(
        &mut ring,
        10,
        WorldInput::Ingress(IngressEvent::Sample {
            channel: head,
            sample: RawSample {
                captured_at: CaptureTime(ms(10)),
                pose_time: PoseTime(ms(10)),
                rotation: Some(RawRotation::from_wire_xyzw([0.0, 0.0, 0.0, 1.0])),
                accel_mps2: None,
                mag_ut: None,
                position: Some(slimevr_domain::Point::new(
                    0.0,
                    standing_eye_height - 0.35,
                    0.0,
                )),
            },
        }),
    );
    admit(&mut ring, 10, command(2, Command::Reset(ResetKind::Full)));
    core.advance(ring.seal(ms(10)), &mut out);
    assert!((core.floor_level().0 - calibrated_floor).abs() < 1e-6);

    // Lying/tilted head full reset near standing height: pre-reset physical tilt must preserve floor
    // even when ResetKind::Full levels virtual attitude.
    let lying = slimevr_domain::Rotation::<slimevr_domain::BoneSpace, slimevr_domain::WorldSpace>::from_axis_angle(
        slimevr_domain::Vector::Z,
        90.0_f32.to_radians(),
    );
    admit(
        &mut ring,
        20,
        WorldInput::Ingress(IngressEvent::Sample {
            channel: head,
            sample: RawSample {
                captured_at: CaptureTime(ms(20)),
                pose_time: PoseTime(ms(20)),
                rotation: Some(RawRotation::from_wire_xyzw(lying.xyzw())),
                accel_mps2: None,
                mag_ut: None,
                position: Some(slimevr_domain::Point::new(
                    0.0,
                    standing_eye_height + 0.45,
                    0.0,
                )),
            },
        }),
    );
    admit(&mut ring, 20, command(3, Command::Reset(ResetKind::Full)));
    core.advance(ring.seal(ms(20)), &mut out);
    assert!((core.floor_level().0 - calibrated_floor).abs() < 1e-6);
}

#[test]
fn stay_aligned_recording_rejects_sideways_foot_without_zeroing_saved_angle_and_requires_fresh_rotations()
 {
    use crate::StayAlignedRecordingFailure::WrongPose;
    use crate::StayAlignedRecordingPhase::{Completed, Failed, Running};
    use slimevr_domain::StayAlignedPreset::Standing;

    let mut settings = SettingsProfile::default();
    settings.set_mounting_method(slimevr_state::MountingMethod::Manual);
    let mut user = slimevr_state::UserProfile::default();
    user.stay_aligned_poses.insert(
        "STANDING".into(),
        slimevr_state::StayAlignedPoseConfig {
            recorded: true,
            enabled: true,
            upper_leg_angle_in_deg: 2.0,
            lower_leg_angle_in_deg: 3.0,
            foot_angle_in_deg: 14.5,
        },
    );
    let snapshot = slimevr_state::PersistentSnapshot::from_profiles(
        slimevr_domain::Revision(0),
        slimevr_state::GlobalConfig::default(),
        settings,
        user,
        slimevr_state::DevicesConfig::default(),
    );
    let mut solver = SkeletonSolver::new([BoneState::DEFAULT; BONE_COUNT]);
    solver.options.smoothing_strength = 0.0;
    solver.options.prediction_strength = 0.0;
    let mut core = TrackingCore::with_snapshot(solver, &snapshot);
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(32, 4);
    let bones = [
        Bone::Hip,
        Bone::LeftUpperLeg,
        Bone::RightUpperLeg,
        Bone::LeftLowerLeg,
        Bone::RightLowerLeg,
        Bone::LeftFoot,
        Bone::RightFoot,
    ];
    admit(&mut ring, 0, open(channel(1, 0), TransportOrigin::Driver));
    for (index, bone) in bones.into_iter().enumerate() {
        let ch = channel(1, index as u16);
        let id = HardwareTrackerId::Driver {
            hardware_id: format!("sa-foot-{bone:?}").into(),
        };
        admit(&mut ring, 0, registered(ch, id, Some(bone)));
        admit(&mut ring, 0, sample(ch, 0, 0.0));
    }
    admit(&mut ring, 0, command(1, Command::Reset(ResetKind::Full)));
    core.advance(ring.seal(ms(0)), &mut out);

    let rolled_sideways =
        Rotation::<WorldSpace, WorldSpace>::from_axis_angle(Vector::Z, 90.0_f32.to_radians());
    let feed_all =
        |ring: &mut AdmissionRing, at: u64, roll_right_foot: bool, include_right_shin: bool| {
            for (index, bone) in bones.into_iter().enumerate() {
                if !include_right_shin && bone == Bone::RightLowerLeg {
                    continue;
                }
                let base = if roll_right_foot && bone == Bone::RightFoot {
                    rolled_sideways
                } else {
                    Rotation::IDENTITY
                };
                let jitter = Rotation::<WorldSpace, WorldSpace>::from_euler_yxz(
                    0.0,
                    0.0002 * ((at % 7) as f32 + 1.0),
                    0.0,
                );
                let rot = jitter * base;
                admit(
                    ring,
                    at,
                    WorldInput::Ingress(IngressEvent::Sample {
                        channel: channel(1, index as u16),
                        sample: RawSample {
                            captured_at: CaptureTime(ms(at)),
                            pose_time: PoseTime(ms(at)),
                            rotation: Some(RawRotation::from_wire_xyzw(rot.xyzw())),
                            position: None,
                            accel_mps2: None,
                            mag_ut: None,
                        },
                    }),
                );
            }
        };

    // Settle resting state with RightFoot rolled sideways (invalid yaw).
    for at in [10, 1020] {
        feed_all(&mut ring, at, true, true);
        core.advance(ring.seal(ms(at)), &mut out);
    }
    admit(
        &mut ring,
        1030,
        command(2, Command::StayAlignedRecordPose { pose: Standing }),
    );
    core.advance(ring.seal(ms(1030)), &mut out);
    for at in [3500, 7500, 11500, 13800] {
        feed_all(&mut ring, at, true, true);
        core.advance(ring.seal(ms(at)), &mut out);
    }
    core.advance(ring.seal(ms(14030)), &mut out);
    let rec = core.calibration_status().stay_aligned_recording.unwrap();
    assert_eq!(rec.failure, Some(WrongPose));
    assert!(matches!(rec.phase, Failed(Some(_))));
    assert!(
        !out.effects.iter().any(|effect| matches!(
            effect,
            EngineEffect::ScheduleSave { snapshot, .. }
                if snapshot.user().stay_aligned_poses.get("STANDING").is_some_and(|p| p.foot_angle_in_deg == 0.0)
        )),
        "sideways foot recording overwrote existing non-zero foot_angle_in_deg with 0"
    );

    // Next, test stale rotation rejection on a 5-point-equivalent stall: hold RightFoot normal,
    // settle Resting at 20_000..21_020, start recording, and stop RightLowerLeg updates past 2 s.
    out.effects.clear();
    for at in [20_000, 21_020] {
        feed_all(&mut ring, at, false, true);
        core.advance(ring.seal(ms(at)), &mut out);
    }
    admit(
        &mut ring,
        21_030,
        command(3, Command::StayAlignedRecordPose { pose: Standing }),
    );
    core.advance(ring.seal(ms(21_030)), &mut out);
    feed_all(&mut ring, 24_030, false, false);
    core.advance(ring.seal(ms(24_030)), &mut out);
    assert_eq!(
        core.calibration_status()
            .stay_aligned_recording
            .unwrap()
            .phase,
        Running,
        "stale RightLowerLeg must keep recording waiting instead of saving stale pose"
    );

    // Resuming fresh RightLowerLeg samples (and settling Resting) completes recording cleanly.
    feed_all(&mut ring, 24_500, false, true);
    core.advance(ring.seal(ms(24_500)), &mut out);
    feed_all(&mut ring, 25_600, false, true);
    core.advance(ring.seal(ms(25_600)), &mut out);
    assert_eq!(
        core.calibration_status()
            .stay_aligned_recording
            .unwrap()
            .phase,
        Completed
    );
}

#[test]
fn stay_aligned_treats_slightly_ahead_cross_stream_neighbor_timestamps_as_fresh() {
    let mut settings = SettingsProfile::default();
    settings.set_mounting_method(slimevr_state::MountingMethod::Manual);
    settings.set_stay_aligned_enabled(true);
    let mut user = slimevr_state::UserProfile::default();
    user.stay_aligned_poses.insert(
        "STANDING".into(),
        slimevr_state::StayAlignedPoseConfig {
            recorded: true,
            enabled: true,
            upper_leg_angle_in_deg: 0.0,
            lower_leg_angle_in_deg: 0.0,
            foot_angle_in_deg: 0.0,
        },
    );
    let snapshot = slimevr_state::PersistentSnapshot::from_profiles(
        slimevr_domain::Revision(0),
        slimevr_state::GlobalConfig::default(),
        settings,
        user,
        slimevr_state::DevicesConfig::default(),
    );
    let mut solver = SkeletonSolver::new([BoneState::DEFAULT; BONE_COUNT]);
    solver.options.smoothing_strength = 0.0;
    solver.options.prediction_strength = 0.0;
    let mut core = TrackingCore::with_snapshot(solver, &snapshot);
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(32, 4);
    let bones = [
        Bone::Hip,
        Bone::LeftUpperLeg,
        Bone::RightUpperLeg,
        Bone::LeftLowerLeg,
        Bone::RightLowerLeg,
    ];
    admit(&mut ring, 0, open(channel(1, 0), TransportOrigin::Driver));
    for (index, bone) in bones.into_iter().enumerate() {
        let ch = channel(1, index as u16);
        let id = HardwareTrackerId::Driver {
            hardware_id: format!("sa-cross-{bone:?}").into(),
        };
        admit(&mut ring, 0, registered(ch, id, Some(bone)));
        admit(&mut ring, 0, sample(ch, 0, 0.0));
    }
    admit(&mut ring, 0, command(1, Command::Reset(ResetKind::Full)));
    core.advance(ring.seal(ms(0)), &mut out);

    // Establish baseline and keep LeftUpperLeg rotating (+0.30 rad yaw error relative to body).
    // Feed neighbors at t=101 ms first, then LeftUpperLeg at t=100 ms (1 ms earlier timestamp).
    for (step, neighbor_at, leg_at) in [(0_usize, 20, 20), (1, 101, 100)] {
        let leg_yaw = if step == 0 { 0.30 } else { 0.35 };
        for (index, _) in bones.into_iter().enumerate() {
            if index == 1 {
                continue;
            }
            admit(
                &mut ring,
                neighbor_at,
                sample(channel(1, index as u16), neighbor_at, 0.0),
            );
        }
        admit(
            &mut ring,
            neighbor_at,
            sample(channel(1, 1), leg_at, leg_yaw),
        );
        core.advance(ring.seal(ms(neighbor_at)), &mut out);
    }

    let left_thigh_yaw = core
        .project_overview()
        .trackers
        .into_iter()
        .find(|row| row.assigned_bone == Some(Bone::LeftUpperLeg))
        .and_then(|row| row.stay_aligned_yaw_deg)
        .unwrap_or(0.0);
    assert!(
        left_thigh_yaw < -0.001,
        "expected Stay Aligned moving correction to pull +yaw LeftUpperLeg toward 0 despite 1 ms ahead neighbors, got yaw_deg={left_thigh_yaw}"
    );
}

#[test]
fn occluded_hand_controller_clears_solver_position_target_until_active_again() {
    let mut core = engine();
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(16, 4);
    let hand = channel(1, 0);
    admit(&mut ring, 0, open(hand, TransportOrigin::Driver));
    admit(
        &mut ring,
        0,
        registered(
            hand,
            HardwareTrackerId::Driver {
                hardware_id: "left-hand-occ".into(),
            },
            Some(Bone::LeftHand),
        ),
    );
    let forward_target = slimevr_domain::Point::new(-0.20, 1.35, -0.45);
    admit(
        &mut ring,
        0,
        WorldInput::Ingress(IngressEvent::Sample {
            channel: hand,
            sample: RawSample {
                captured_at: CaptureTime(ms(0)),
                pose_time: PoseTime(ms(0)),
                rotation: None,
                accel_mps2: None,
                mag_ut: None,
                position: Some(forward_target),
            },
        }),
    );
    core.advance(ring.seal(ms(10)), &mut out);
    let reached_wrist = out.poses.last().unwrap().bones[Bone::LeftLowerArm.index()].tail;
    assert!(
        reached_wrist.distance(forward_target) < 0.02,
        "expected active controller to pull wrist near target, got dist={}",
        reached_wrist.distance(forward_target)
    );

    // Transitioning LeftHand to Occluded via real driver OcclusionChanged must clear its
    // positional IK target so the arm relaxes back to rest.
    admit(
        &mut ring,
        20,
        WorldInput::Ingress(IngressEvent::OcclusionChanged {
            channel: hand,
            occluded: true,
        }),
    );
    core.advance(ring.seal(ms(250)), &mut out);
    let relaxed_wrist = out.poses.last().unwrap().bones[Bone::LeftLowerArm.index()].tail;
    assert!(
        relaxed_wrist.distance(forward_target) > 0.25,
        "expected occluded hand target to clear so arm relaxes from forward target, got z={}",
        relaxed_wrist.0[2]
    );

    // Recovering several seconds later at a DIFFERENT point B must snap cleanly to B on the first frame
    // rather than interpolating slowly from the old pre-occlusion point A.
    let target_b = slimevr_domain::Point::new(-0.35, 1.50, -0.35);
    admit(
        &mut ring,
        3250,
        WorldInput::Ingress(IngressEvent::OcclusionChanged {
            channel: hand,
            occluded: false,
        }),
    );
    admit(
        &mut ring,
        3250,
        WorldInput::Ingress(IngressEvent::Sample {
            channel: hand,
            sample: RawSample {
                captured_at: CaptureTime(ms(3250)),
                pose_time: PoseTime(ms(3250)),
                rotation: None,
                accel_mps2: None,
                mag_ut: None,
                position: Some(target_b),
            },
        }),
    );
    core.advance(ring.seal(ms(3250)), &mut out);
    let restored_wrist = out.poses.last().unwrap().bones[Bone::LeftLowerArm.index()].tail;
    assert!(
        restored_wrist.distance(target_b) < 0.02,
        "expected active recovery at new point B to reach target_b on first frame without dragging from point A, got dist={}",
        restored_wrist.distance(target_b)
    );
}

#[test]
fn stay_aligned_recording_succeeds_across_hid_wom_sleep_and_ignores_lone_stale_foot() {
    use crate::StayAlignedRecordingPhase::Completed;
    use slimevr_domain::StayAlignedPreset::Standing;

    let mut settings = SettingsProfile::default();
    settings.set_mounting_method(slimevr_state::MountingMethod::Manual);
    let snapshot = slimevr_state::PersistentSnapshot::from_profiles(
        slimevr_domain::Revision(0),
        slimevr_state::GlobalConfig::default(),
        settings,
        slimevr_state::UserProfile::default(),
        slimevr_state::DevicesConfig::default(),
    );
    let mut solver = SkeletonSolver::new([BoneState::DEFAULT; BONE_COUNT]);
    solver.options.smoothing_strength = 0.0;
    solver.options.prediction_strength = 0.0;
    let mut core = TrackingCore::with_snapshot(solver, &snapshot);
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(64, 4);

    // 5-point HID setup + one lone LeftFoot (which should not block 5-point recording if it goes stale).
    let bones = [
        Bone::Hip,
        Bone::LeftUpperLeg,
        Bone::RightUpperLeg,
        Bone::LeftLowerLeg,
        Bone::RightLowerLeg,
        Bone::LeftFoot,
    ];
    admit(&mut ring, 0, open(channel(1, 0), TransportOrigin::HidV3));
    admit(&mut ring, 0, open(channel(2, 0), TransportOrigin::Driver));
    for (index, bone) in bones.into_iter().enumerate() {
        let ch = if index < 5 {
            channel(1, index as u16)
        } else {
            channel(2, 0)
        };
        let id = if index < 5 {
            HardwareTrackerId::HidRadio {
                wireless_addr: [0, 0, 0, 0, 0, (index + 1) as u8],
            }
        } else {
            HardwareTrackerId::Driver {
                hardware_id: "lone-foot".into(),
            }
        };
        admit(&mut ring, 0, registered(ch, id, Some(bone)));
        admit(&mut ring, 0, sample(ch, 0, 0.0));
    }
    core.advance(ring.seal(ms(0)), &mut out);
    let epoch = core.project_overview().profile_epoch;
    for row in core.project_overview().trackers {
        if let TrackerIdentity::Persistent(HardwareTrackerId::HidRadio { wireless_addr }) =
            row.identity
        {
            let bone = bones[usize::from(wireless_addr[5] - 1)];
            admit(
                &mut ring,
                1,
                command(
                    10 + u64::from(wireless_addr[5]),
                    Command::AssignTracker {
                        tracker: row.key,
                        epoch,
                        bone: Some(bone),
                    },
                ),
            );
        }
    }
    admit(&mut ring, 1, command(1, Command::Reset(ResetKind::Full)));
    core.advance(ring.seal(ms(1)), &mut out);

    // Settle resting on all trackers, then put RightLowerLeg (HID) into WOM sleep window during countdown.
    for at in [10, 1020] {
        for index in 0..bones.len() {
            let ch = if index < 5 {
                channel(1, index as u16)
            } else {
                channel(2, 0)
            };
            admit(
                &mut ring,
                at,
                sample(ch, at, 0.0002 * ((at % 7) as f32 + 1.0)),
            );
        }
        core.advance(ring.seal(ms(at)), &mut out);
    }
    let sleeping_ch = channel(1, 4);
    admit(
        &mut ring,
        1020,
        WorldInput::Ingress(IngressEvent::WakeOnMotion {
            channel: sleeping_ch,
            captured_at: CaptureTime(ms(1020)),
            deadline: Some(ms(3520)),
        }),
    );
    admit(
        &mut ring,
        1030,
        command(2, Command::StayAlignedRecordPose { pose: Standing }),
    );
    core.advance(ring.seal(ms(1030)), &mut out);

    // Keep the other 4 core HID trackers fresh while RightLowerLeg enters WOM sleep (past 2s HID timeout)
    // and the lone LeftFoot stops updating completely (stale past 2s).
    for at in [2800, 3500] {
        for index in 0..4 {
            admit(
                &mut ring,
                at,
                sample(
                    channel(1, index as u16),
                    at,
                    0.0002 * ((at % 7) as f32 + 1.0),
                ),
            );
        }
        core.advance(ring.seal(ms(at)), &mut out);
    }
    core.advance(ring.seal(ms(4030)), &mut out);

    let overview = core.project_overview();
    let sleeping_row = overview
        .trackers
        .iter()
        .find(|row| row.assigned_bone == Some(Bone::RightLowerLeg))
        .unwrap();
    assert_eq!(
        sleeping_row.status,
        TrackerStatus::Active(ActiveStatus::Sleeping)
    );
    assert!(sleeping_row.stay_aligned_locked);
    assert_eq!(
        core.calibration_status()
            .stay_aligned_recording
            .unwrap()
            .phase,
        Completed,
        "HID WOM sleep or lone stale foot blocked 5-point recording: {:?}",
        core.calibration_status().stay_aligned_recording.unwrap()
    );
}

#[test]
fn stay_aligned_dual_foot_recording_rejects_disconnect_downgrade_and_live_roll_drift() {
    use crate::StayAlignedRecordingFailure::WrongPose;
    use crate::StayAlignedRecordingPhase::{Failed, Running};
    use slimevr_domain::StayAlignedPreset::Standing;

    let mut settings = SettingsProfile::default();
    settings.set_mounting_method(slimevr_state::MountingMethod::Manual);
    let mut user = slimevr_state::UserProfile::default();
    user.stay_aligned_poses.insert(
        "STANDING".into(),
        slimevr_state::StayAlignedPoseConfig {
            recorded: true,
            enabled: true,
            upper_leg_angle_in_deg: 2.0,
            lower_leg_angle_in_deg: 3.0,
            foot_angle_in_deg: 14.5,
        },
    );
    let snapshot = slimevr_state::PersistentSnapshot::from_profiles(
        slimevr_domain::Revision(0),
        slimevr_state::GlobalConfig::default(),
        settings,
        user,
        slimevr_state::DevicesConfig::default(),
    );
    let mut solver = SkeletonSolver::new([BoneState::DEFAULT; BONE_COUNT]);
    solver.options.smoothing_strength = 0.0;
    solver.options.prediction_strength = 0.0;
    let mut core = TrackingCore::with_snapshot(solver, &snapshot);
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(64, 4);
    let bones = [
        Bone::Hip,
        Bone::LeftUpperLeg,
        Bone::RightUpperLeg,
        Bone::LeftLowerLeg,
        Bone::RightLowerLeg,
        Bone::LeftFoot,
        Bone::RightFoot,
    ];
    admit(&mut ring, 0, open(channel(1, 0), TransportOrigin::Driver));
    admit(&mut ring, 0, open(channel(2, 0), TransportOrigin::Driver));
    for (index, bone) in bones.into_iter().enumerate() {
        let ch = if index < 6 {
            channel(1, index as u16)
        } else {
            channel(2, 0)
        };
        let id = HardwareTrackerId::Driver {
            hardware_id: format!("sa-df-{bone:?}").into(),
        };
        admit(&mut ring, 0, registered(ch, id, Some(bone)));
        admit(&mut ring, 0, sample(ch, 0, 0.0));
    }
    admit(&mut ring, 0, command(1, Command::Reset(ResetKind::Full)));
    core.advance(ring.seal(ms(0)), &mut out);

    let send_pose = |ring: &mut AdmissionRing, at: u64, roll_deg: f32| {
        for (index, bone) in bones.into_iter().enumerate() {
            let ch = if index < 6 {
                channel(1, index as u16)
            } else {
                channel(2, 0)
            };
            let base = if bone == Bone::RightFoot {
                Rotation::<WorldSpace, WorldSpace>::from_axis_angle(
                    Vector::Z,
                    roll_deg.to_radians(),
                )
            } else {
                Rotation::IDENTITY
            };
            let jitter = Rotation::<WorldSpace, WorldSpace>::from_euler_yxz(
                0.0,
                0.0002 * ((at % 7) as f32 + 1.0),
                0.0,
            );
            let rot = jitter * base;
            admit(
                ring,
                at,
                WorldInput::Ingress(IngressEvent::Sample {
                    channel: ch,
                    sample: RawSample {
                        captured_at: CaptureTime(ms(at)),
                        pose_time: PoseTime(ms(at)),
                        rotation: Some(RawRotation::from_wire_xyzw(rot.xyzw())),
                        position: None,
                        accel_mps2: None,
                        mag_ut: None,
                    },
                }),
            );
        }
    };

    // Case 1: settle Resting at 59.5 deg roll (still has_yaw), then drift slightly to 60.5 deg (< 2 deg
    // motion threshold so Resting stays locked on 59.5 deg, while live calibrated orientation is 60.5 deg -> !has_yaw).
    for at in [10, 1020] {
        send_pose(&mut ring, at, 59.5);
        core.advance(ring.seal(ms(at)), &mut out);
    }
    admit(
        &mut ring,
        1030,
        command(2, Command::StayAlignedRecordPose { pose: Standing }),
    );
    core.advance(ring.seal(ms(1030)), &mut out);
    for at in [3500, 7500, 11500, 13800] {
        send_pose(&mut ring, at, 60.5);
        core.advance(ring.seal(ms(at)), &mut out);
    }
    core.advance(ring.seal(ms(14030)), &mut out);
    let drift_rec = core.calibration_status().stay_aligned_recording.unwrap();
    assert_eq!(drift_rec.failure, Some(WrongPose));
    assert!(matches!(drift_rec.phase, Failed(Some(_))));

    // Case 2: start recording in valid dual-foot resting pose, then disconnect RightFoot mid-countdown.
    // Must stay waiting / NOT downgrade and overwrite existing foot_angle_in_deg with 0.0.
    out.effects.clear();
    for at in [20_000, 21_020] {
        send_pose(&mut ring, at, 0.0);
        core.advance(ring.seal(ms(at)), &mut out);
    }
    admit(
        &mut ring,
        21_030,
        command(3, Command::StayAlignedRecordPose { pose: Standing }),
    );
    core.advance(ring.seal(ms(21_030)), &mut out);
    admit(&mut ring, 22_000, close(channel(2, 0)));
    core.advance(ring.seal(ms(24_030)), &mut out);
    assert_eq!(
        core.calibration_status()
            .stay_aligned_recording
            .unwrap()
            .phase,
        Running,
        "mid-countdown foot disconnect must not downgrade dual-foot recording to 0.0"
    );
    assert!(!out.effects.iter().any(|effect| matches!(
        effect,
        EngineEffect::ScheduleSave { snapshot, .. }
            if snapshot.user().stay_aligned_poses.get("STANDING").is_some_and(|p| p.foot_angle_in_deg == 0.0)
    )));
}

#[test]
fn occluded_hmd_full_reset_does_not_overwrite_floor_with_cached_head_position() {
    let mut core = engine();
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(16, 4);
    let head = channel(1, 0);
    let chest = channel(1, 1);
    let standing_eye_height = slimevr_domain::SkeletonProportions::DEFAULT.eye_height().0;

    admit(&mut ring, 0, open(head, TransportOrigin::Driver));
    admit(
        &mut ring,
        0,
        registered(
            head,
            HardwareTrackerId::Driver {
                hardware_id: "hmd-occ-floor".into(),
            },
            Some(Bone::Head),
        ),
    );
    admit(
        &mut ring,
        0,
        registered(
            chest,
            HardwareTrackerId::Driver {
                hardware_id: "chest-occ-floor".into(),
            },
            Some(Bone::UpperChest),
        ),
    );
    admit(
        &mut ring,
        0,
        WorldInput::Ingress(IngressEvent::Sample {
            channel: head,
            sample: RawSample {
                captured_at: CaptureTime(ms(0)),
                pose_time: PoseTime(ms(0)),
                rotation: Some(RawRotation::from_wire_xyzw([0.0, 0.0, 0.0, 1.0])),
                accel_mps2: None,
                mag_ut: None,
                position: Some(slimevr_domain::Point::new(
                    0.0,
                    standing_eye_height + 0.10,
                    0.0,
                )),
            },
        }),
    );
    admit(&mut ring, 0, sample(chest, 0, 0.0));
    admit(&mut ring, 0, command(1, Command::Reset(ResetKind::Full)));
    core.advance(ring.seal(ms(0)), &mut out);
    assert!((core.floor_level().0 - 0.10).abs() < 1e-4);

    // Move HMD to +0.60 m before occluding it; full reset while Occluded must NOT promote
    // cached +0.60 head position into the floor level.
    admit(
        &mut ring,
        10,
        WorldInput::Ingress(IngressEvent::Sample {
            channel: head,
            sample: RawSample {
                captured_at: CaptureTime(ms(10)),
                pose_time: PoseTime(ms(10)),
                rotation: Some(RawRotation::from_wire_xyzw([0.0, 0.0, 0.0, 1.0])),
                accel_mps2: None,
                mag_ut: None,
                position: Some(slimevr_domain::Point::new(
                    0.0,
                    standing_eye_height + 0.60,
                    0.0,
                )),
            },
        }),
    );
    admit(
        &mut ring,
        10,
        WorldInput::Ingress(IngressEvent::OcclusionChanged {
            channel: head,
            occluded: true,
        }),
    );
    admit(&mut ring, 10, command(2, Command::Reset(ResetKind::Full)));
    core.advance(ring.seal(ms(10)), &mut out);
    assert!(
        (core.floor_level().0 - 0.10).abs() < 1e-4,
        "occluded HMD reset mutated floor from 0.10 to {}",
        core.floor_level().0
    );
}

#[test]
fn height_calibration_ignores_stalled_lower_controller_on_other_hand_updates() {
    use slimevr_solver::HeightCalibrationStatus;

    let mut core = engine();
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(64, 4);
    let left = channel(1, 0);
    let right = channel(1, 1);

    admit(&mut ring, 0, open(left, TransportOrigin::Driver));
    admit(
        &mut ring,
        0,
        registered(
            left,
            HardwareTrackerId::Driver {
                hardware_id: "height-left".into(),
            },
            Some(Bone::LeftHand),
        ),
    );
    admit(
        &mut ring,
        0,
        registered(
            right,
            HardwareTrackerId::Driver {
                hardware_id: "height-right".into(),
            },
            Some(Bone::RightHand),
        ),
    );
    admit(&mut ring, 0, command(1, Command::StartHeightCalibration));
    core.advance(ring.seal(ms(0)), &mut out);

    let down_rot =
        Rotation::<WorldSpace, WorldSpace>::from_euler_yxz(-std::f32::consts::FRAC_PI_2, 0.0, 0.0);
    // One stalled downward sample on LeftHand at y = -0.15 m.
    admit(
        &mut ring,
        16,
        WorldInput::Ingress(IngressEvent::Sample {
            channel: left,
            sample: RawSample {
                captured_at: CaptureTime(ms(16)),
                pose_time: PoseTime(ms(16)),
                rotation: Some(RawRotation::from_wire_xyzw(down_rot.xyzw())),
                accel_mps2: None,
                mag_ut: None,
                position: Some(slimevr_domain::Point::new(0.0, -0.15, 0.0)),
            },
        }),
    );
    core.advance(ring.seal(ms(16)), &mut out);

    // Subsequent RightHand updates must not clock LeftHand's single stale sample through 300 ms stability.
    for at in (32..=400).step_by(16) {
        admit(
            &mut ring,
            at,
            WorldInput::Ingress(IngressEvent::Sample {
                channel: right,
                sample: RawSample {
                    captured_at: CaptureTime(ms(at)),
                    pose_time: PoseTime(ms(at)),
                    rotation: Some(RawRotation::from_wire_xyzw(down_rot.xyzw())),
                    accel_mps2: None,
                    mag_ut: None,
                    position: Some(slimevr_domain::Point::new(0.0, 0.50, 0.0)),
                },
            }),
        );
        core.advance(ring.seal(ms(at)), &mut out);
    }

    assert_ne!(
        core.calibration_status().height_status,
        HeightCalibrationStatus::WaitingForRise,
        "stalled LeftHand sample was falsely stabilized using RightHand timestamps"
    );
}

fn autobone_tracker_reg(
    channel: LiveChannel,
    id: u64,
    origin: TransportOrigin,
    bone: Bone,
) -> Vec<WorldInput> {
    let identity = match origin {
        TransportOrigin::Driver | TransportOrigin::VrChatOsc => {
            TrackerIdentity::Persistent(HardwareTrackerId::Driver {
                hardware_id: format!("ab-{id}").into(),
            })
        }
        TransportOrigin::Vmc => TrackerIdentity::Ephemeral {
            origin: slimevr_domain::EphemeralOrigin::Vmc,
            name: format!("vmc-{id}").into(),
        },
        _ => TrackerIdentity::Persistent(HardwareTrackerId::Udp {
            device_mac_or_host: format!("aa:bb:cc:dd:ee:{:02x}", id & 0xff).into(),
            sensor_index: (id & 0x7f) as u8,
        }),
    };
    vec![
        open(channel, origin),
        WorldInput::Ingress(IngressEvent::TrackerRegistered {
            channel,
            identity,
            meta: TrackerHardwareMeta {
                imu_type: 3,
                board_type: 0,
                mcu_type: 0,
                firmware: "test".into(),
                intended_role: Some(bone),
                reliable_reference: false,
                has_mag: false,
                ..TrackerHardwareMeta::default()
            },
        }),
        WorldInput::Ingress(IngressEvent::TrackerStatusUpdated {
            channel,
            status: TrackerStatus::Active(ActiveStatus::Ok),
            completed_rest_calibration: None,
        }),
    ]
}

fn setup_autobone_rig(
    origin_head: TransportOrigin,
    origin_body: TransportOrigin,
) -> (TrackingCore, AdmissionRing, Collect, [LiveChannel; 6]) {
    let mut core = engine();
    let mut ring = AdmissionRing::new(256, 32);
    let mut out = Collect::default();
    let channels = [
        channel(10, 0),
        channel(11, 0),
        channel(12, 0),
        channel(13, 0),
        channel(14, 0),
        channel(15, 0),
    ];
    let bones = [
        Bone::Head,
        Bone::Hip,
        Bone::LeftUpperLeg,
        Bone::LeftLowerLeg,
        Bone::RightUpperLeg,
        Bone::RightLowerLeg,
    ];
    for (idx, (&ch, &bone)) in channels.iter().zip(bones.iter()).enumerate() {
        let origin = if idx == 0 { origin_head } else { origin_body };
        for ev in autobone_tracker_reg(ch, idx as u64 + 1, origin, bone) {
            admit(&mut ring, 0, ev);
        }
    }
    core.advance(ring.seal(ms(0)), &mut out);
    let assign_epoch = core.project_overview().profile_epoch;
    let trackers = core.project_overview().trackers;
    for (idx, row) in trackers.iter().enumerate() {
        admit(
            &mut ring,
            5,
            command(
                900 + idx as u64,
                Command::AssignTracker {
                    tracker: row.key,
                    epoch: assign_epoch,
                    bone: Some(bones[idx]),
                },
            ),
        );
    }
    let rot = RawRotation::from_wire_xyzw([0.0, 0.0, 0.0, 1.0]);
    for t in [10, 250] {
        for (idx, &ch) in channels.iter().enumerate() {
            admit(
                &mut ring,
                t,
                WorldInput::Ingress(IngressEvent::Sample {
                    channel: ch,
                    sample: RawSample {
                        captured_at: CaptureTime(ms(t)),
                        pose_time: PoseTime(ms(t)),
                        rotation: Some(rot),
                        position: (idx == 0).then_some(slimevr_domain::Point::new(0.0, 1.65, 0.0)),
                        accel_mps2: None,
                        mag_ut: None,
                    },
                }),
            );
        }
    }
    // Past 250 ms idle readiness poll interval so readiness cache refreshes.
    core.advance(ring.seal(ms(260)), &mut out);
    (core, ring, out, channels)
}

fn feed_autobone_motion_step(
    ring: &mut AdmissionRing,
    t_ms: u64,
    channels: &[LiveChannel; 6],
    emit_imu: bool,
) {
    let t_sec = (t_ms as f32 - 300.0) / 1000.0;
    let squat = if (2.5..18.0).contains(&t_sec) {
        ((t_sec - 2.5) * 1.4).sin().max(0.0)
    } else {
        0.0
    };
    let head_y = 1.65 - 0.25 * squat;
    let head_rot = RawRotation::from_wire_xyzw([0.0, 0.0, 0.0, 1.0]);
    admit(
        ring,
        t_ms,
        WorldInput::Ingress(IngressEvent::Sample {
            channel: channels[0],
            sample: RawSample {
                captured_at: CaptureTime(ms(t_ms)),
                pose_time: PoseTime(ms(t_ms)),
                rotation: Some(head_rot),
                position: Some(slimevr_domain::Point::new(0.0, head_y, 0.0)),
                accel_mps2: None,
                mag_ut: None,
            },
        }),
    );
    if emit_imu {
        let thigh = Rotation::<WorldSpace, WorldSpace>::from_euler_yxz(0.60 * squat, 0.0, 0.0);
        let shin = Rotation::<WorldSpace, WorldSpace>::from_euler_yxz(-0.70 * squat, 0.0, 0.0);
        let rots = [
            head_rot,
            head_rot,
            RawRotation::from_wire_xyzw(thigh.xyzw()),
            RawRotation::from_wire_xyzw(shin.xyzw()),
            RawRotation::from_wire_xyzw(thigh.xyzw()),
            RawRotation::from_wire_xyzw(shin.xyzw()),
        ];
        for (idx, &ch) in channels.iter().enumerate().skip(1) {
            admit(
                ring,
                t_ms,
                WorldInput::Ingress(IngressEvent::Sample {
                    channel: ch,
                    sample: RawSample {
                        captured_at: CaptureTime(ms(t_ms)),
                        pose_time: PoseTime(ms(t_ms)),
                        rotation: Some(rots[idx]),
                        position: None,
                        accel_mps2: Some(Vector::new(0.0, 9.81, 0.0)),
                        mag_ut: None,
                    },
                }),
            );
        }
    }
}

fn synthetic_autobone_result(
    base: slimevr_domain::SkeletonProportions,
) -> slimevr_solver::AutoBoneResult {
    let applied = slimevr_solver::AutoBoneAppliedValues {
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
    let proposed = applied.apply_to(base);
    let make_est =
        |bone_key, previous_metres, estimated_metres| slimevr_solver::AutoBoneBoneEstimate {
            bone_key,
            previous_metres,
            estimated_metres,
            support: slimevr_solver::BoneSupport::DataDriven,
        };
    slimevr_solver::AutoBoneResult {
        initial_proportions: base,
        proposed_proportions: proposed,
        applied_values: applied,
        updated_eye_height: None,
        height_estimation_fallback: false,
        estimates: [
            make_est("NECK", base.neck, applied.neck),
            make_est("UPPER_CHEST", base.upper_chest, applied.upper_chest),
            make_est("LOWER_CHEST", base.lower_chest, applied.lower_chest),
            make_est("UPPER_WAIST", base.upper_waist, applied.upper_waist),
            make_est("LOWER_WAIST", base.lower_waist, applied.lower_waist),
            make_est("HIP", base.hip, applied.hip),
            make_est("HIPS_WIDTH", base.hips_width, applied.hips_width),
            make_est("UPPER_LEG", base.upper_leg, applied.upper_leg),
            make_est("LOWER_LEG", base.lower_leg, applied.lower_leg),
        ],
        ankle_slide_rms_before_m: 0.042,
        ankle_slide_rms_after_m: 0.011,
        ankle_slide_p90_after_m: 0.018,
        fk_slide_rms_before_m: 0.044,
        fk_slide_rms_after_m: 0.012,
        inlier_ratio_left: 0.96,
        inlier_ratio_right: 0.95,
        usable_frames: 650,
        total_frames: 700,
        spine_band_count: 3,
    }
}

#[test]
fn autobone_rejects_vmc_sources_for_readiness_and_recording() {
    let (mut core, mut ring, mut out, _) =
        setup_autobone_rig(TransportOrigin::Vmc, TransportOrigin::Vmc);
    let readiness = core.calibration_status().autobone.readiness;
    assert!(!readiness.has_head_position);
    assert!(!readiness.has_head_rotation);
    assert!(!readiness.has_torso);
    assert!(!readiness.has_legs);
    assert!(!readiness.is_ready());

    let epoch = core.project_overview().profile_epoch;
    admit(
        &mut ring,
        270,
        command(
            1,
            Command::AutoBone(AutoBoneCommand::StartRecording {
                preserve_user_height: true,
                epoch,
            }),
        ),
    );
    out.effects.clear();
    core.advance(ring.seal(ms(270)), &mut out);
    assert!(out.effects.iter().any(|e| matches!(
        e,
        EngineEffect::CommandReply {
            result: Err(CommandError::Precondition(_)),
            ..
        }
    )));
}

#[test]
fn autobone_records_500hz_hmd_and_50hz_imus_continuously_after_lag() {
    let (mut core, mut ring, mut out, channels) =
        setup_autobone_rig(TransportOrigin::Driver, TransportOrigin::Udp);
    assert!(core.calibration_status().autobone.readiness.is_ready());

    let epoch = core.project_overview().profile_epoch;
    admit(
        &mut ring,
        300,
        command(
            1,
            Command::AutoBone(AutoBoneCommand::StartRecording {
                preserve_user_height: true,
                epoch,
            }),
        ),
    );
    out.effects.clear();
    core.advance(ring.seal(ms(300)), &mut out);
    assert_eq!(
        core.calibration_status().autobone.phase,
        crate::AutoBonePhase::Recording
    );

    let mut started_rec = None;
    for t in (302..=21_000).step_by(2) {
        feed_autobone_motion_step(&mut ring, t, &channels, t % 20 == 0);
        if t % 20 == 0 {
            out.effects.clear();
            core.advance(ring.seal(ms(t)), &mut out);
            for eff in out.effects.drain(..) {
                if let EngineEffect::StartAutoBoneJob { recording, .. } = eff {
                    started_rec = Some(recording);
                }
            }
            if started_rec.is_some() {
                break;
            }
        }
    }
    let rec = started_rec.expect("20s recording should drain and emit StartAutoBoneJob");
    assert_eq!(rec.dropped_unsynced_slots, 0);
    assert!(
        rec.frames.len() >= 950,
        "expected ~1000 aligned frames, got {}",
        rec.frames.len()
    );
    // Warmup lag means first recorded PoseTime equals start timestamp (300 ms).
    assert_eq!(rec.frames[0].pose_time, PoseTime(ms(300)));
}

#[test]
fn autobone_ab_interleaving_ignores_late_a_completion() {
    let (mut core, mut ring, mut out, channels) =
        setup_autobone_rig(TransportOrigin::Driver, TransportOrigin::Udp);
    let epoch = core.project_overview().profile_epoch;

    // Start job A and drive through 8s (past early-finish threshold) -> FinishRecording -> StartAutoBoneJob(A)
    admit(
        &mut ring,
        300,
        command(
            1,
            Command::AutoBone(AutoBoneCommand::StartRecording {
                preserve_user_height: true,
                epoch,
            }),
        ),
    );
    core.advance(ring.seal(ms(300)), &mut out);
    let job_a = core.calibration_status().autobone.job_id.unwrap();
    for t in (302..=7_000).step_by(2) {
        feed_autobone_motion_step(&mut ring, t, &channels, t % 20 == 0);
        if t % 20 == 0 {
            core.advance(ring.seal(ms(t)), &mut out);
        }
    }
    assert!(
        core.calibration_status()
            .autobone
            .recording
            .as_ref()
            .is_some_and(|r| r.can_finish_early)
    );
    admit(
        &mut ring,
        7_020,
        command(
            2,
            Command::AutoBone(AutoBoneCommand::FinishRecording { job: job_a }),
        ),
    );
    let mut job_a_started = false;
    for t in (7_022..=9_000).step_by(2) {
        feed_autobone_motion_step(&mut ring, t, &channels, t % 20 == 0);
        if t % 20 == 0 {
            out.effects.clear();
            core.advance(ring.seal(ms(t)), &mut out);
            if out
                .effects
                .iter()
                .any(|e| matches!(e, EngineEffect::StartAutoBoneJob { job, .. } if *job == job_a))
            {
                job_a_started = true;
                break;
            }
        }
    }
    assert!(job_a_started);

    // Cancel job A while Processing -> Idle
    out.effects.clear();
    admit(
        &mut ring,
        9_020,
        command(3, Command::AutoBone(AutoBoneCommand::Cancel { job: job_a })),
    );
    core.advance(ring.seal(ms(9_020)), &mut out);
    assert!(out.effects.iter().any(|e| matches!(
        e,
        EngineEffect::CancelAutoBoneJob { job } if *job == job_a
    )));
    assert_eq!(
        core.calibration_status().autobone.phase,
        crate::AutoBonePhase::Idle
    );

    // Refresh samples and start job B cleanly
    for t in (9_022..=9_200).step_by(2) {
        feed_autobone_motion_step(&mut ring, t, &channels, t % 20 == 0);
        if t % 20 == 0 {
            core.advance(ring.seal(ms(t)), &mut out);
        }
    }
    admit(
        &mut ring,
        9_220,
        command(
            4,
            Command::AutoBone(AutoBoneCommand::StartRecording {
                preserve_user_height: true,
                epoch,
            }),
        ),
    );
    core.advance(ring.seal(ms(9_220)), &mut out);
    let job_b = core.calibration_status().autobone.job_id.unwrap();
    assert_ne!(job_a, job_b);

    // Drive job B to Processing (let 20s end at 29.22s)
    let mut job_b_started = false;
    for t in (9_222..=30_000).step_by(2) {
        feed_autobone_motion_step(&mut ring, t, &channels, t % 20 == 0);
        if t % 20 == 0 {
            out.effects.clear();
            core.advance(ring.seal(ms(t)), &mut out);
            if out
                .effects
                .iter()
                .any(|e| matches!(e, EngineEffect::StartAutoBoneJob { job, .. } if *job == job_b))
            {
                job_b_started = true;
                break;
            }
        }
    }
    assert!(job_b_started);

    let res_a = synthetic_autobone_result(core.skeleton_proportions());
    admit(
        &mut ring,
        30_020,
        WorldInput::AsyncCompleted(crate::AsyncOutcome::AutoBoneFinished {
            job: job_a,
            epoch,
            result: Ok(Box::new(res_a.clone())),
        }),
    );
    core.advance(ring.seal(ms(30_020)), &mut out);
    assert_eq!(
        core.calibration_status().autobone.phase,
        crate::AutoBonePhase::Processing
    );
    assert_eq!(core.calibration_status().autobone.job_id, Some(job_b));

    admit(
        &mut ring,
        30_040,
        WorldInput::AsyncCompleted(crate::AsyncOutcome::AutoBoneFinished {
            job: job_b,
            epoch,
            result: Ok(Box::new(res_a)),
        }),
    );
    core.advance(ring.seal(ms(30_040)), &mut out);
    assert_eq!(
        core.calibration_status().autobone.phase,
        crate::AutoBonePhase::Ready
    );
    assert_eq!(core.calibration_status().autobone.job_id, Some(job_b));
}

#[test]
fn autobone_invalidations_and_apply_preserve_non_autobone_proportions() {
    let (mut core, mut ring, mut out, channels) =
        setup_autobone_rig(TransportOrigin::Driver, TransportOrigin::Udp);
    let epoch = core.project_overview().profile_epoch;

    // Set distinctive non-AutoBone proportions on the active user profile.
    admit(
        &mut ring,
        300,
        command(
            1,
            Command::SetBoneProportions {
                updates: Box::new([
                    ("SHOULDERS_DISTANCE".into(), 0.07),
                    ("SHOULDERS_WIDTH".into(), 0.39),
                    ("UPPER_ARM".into(), 0.29),
                    ("LOWER_ARM".into(), 0.25),
                    ("HAND".into(), 0.09),
                    ("FOOT_LENGTH".into(), 0.26),
                    ("FOOT_SHIFT".into(), -0.03),
                ]),
                reset_to_defaults: false,
                epoch,
            },
        ),
    );
    core.advance(ring.seal(ms(300)), &mut out);
    let base = core.skeleton_proportions();

    let drive_to_ready = |core: &mut TrackingCore,
                          ring: &mut AdmissionRing,
                          out: &mut Collect,
                          t_start: u64,
                          ticket_base: u64|
     -> (slimevr_domain::JobId, u64) {
        let ep = core.project_overview().profile_epoch;
        admit(
            ring,
            t_start,
            command(
                ticket_base,
                Command::AutoBone(AutoBoneCommand::StartRecording {
                    preserve_user_height: true,
                    epoch: ep,
                }),
            ),
        );
        core.advance(ring.seal(ms(t_start)), out);
        let job = core.calibration_status().autobone.job_id.unwrap();
        let mut t_end = t_start + 21_000;
        for t in ((t_start + 2)..=(t_start + 21_000)).step_by(2) {
            feed_autobone_motion_step(ring, t, &channels, t % 20 == 0);
            if t % 20 == 0 {
                out.effects.clear();
                core.advance(ring.seal(ms(t)), out);
                if out.effects.iter().any(
                    |e| matches!(e, EngineEffect::StartAutoBoneJob { job: j, .. } if *j == job),
                ) {
                    t_end = t;
                    break;
                }
            }
        }
        let res = synthetic_autobone_result(core.skeleton_proportions());
        admit(
            ring,
            t_end + 20,
            WorldInput::AsyncCompleted(crate::AsyncOutcome::AutoBoneFinished {
                job,
                epoch: ep,
                result: Ok(Box::new(res)),
            }),
        );
        core.advance(ring.seal(ms(t_end + 20)), out);
        assert_eq!(
            core.calibration_status().autobone.phase,
            crate::AutoBonePhase::Ready
        );
        (job, t_end + 40)
    };

    // Manual edit while Ready invalidates Ready -> Idle.
    let (_job1, t2) = drive_to_ready(&mut core, &mut ring, &mut out, 320, 10);
    let ep1 = core.project_overview().profile_epoch;
    admit(
        &mut ring,
        t2,
        command(
            11,
            Command::SetBoneProportions {
                updates: Box::new([("NECK".into(), 0.095)]),
                reset_to_defaults: false,
                epoch: ep1,
            },
        ),
    );
    core.advance(ring.seal(ms(t2)), &mut out);
    assert_eq!(
        core.calibration_status().autobone.phase,
        crate::AutoBonePhase::Idle
    );

    // Refresh samples then drive to Ready again -> Apply -> preserves non-AutoBone bones + rejects duplicate Apply.
    for t in ((t2 + 2)..=(t2 + 200)).step_by(2) {
        feed_autobone_motion_step(&mut ring, t, &channels, t % 20 == 0);
        if t % 20 == 0 {
            core.advance(ring.seal(ms(t)), &mut out);
        }
    }
    let (job2, t3) = drive_to_ready(&mut core, &mut ring, &mut out, t2 + 220, 20);
    let ep2 = core.project_overview().profile_epoch;
    admit(
        &mut ring,
        t3,
        command(
            21,
            Command::AutoBone(AutoBoneCommand::Apply {
                job: job2,
                epoch: ep2,
            }),
        ),
    );
    out.effects.clear();
    core.advance(ring.seal(ms(t3)), &mut out);
    assert!(
        out.effects
            .iter()
            .any(|e| matches!(e, EngineEffect::CommandReply { result: Ok(_), .. }))
    );
    let after = core.skeleton_proportions();
    assert!((after.neck - 0.11).abs() < 1e-6);
    assert!((after.lower_leg - 0.41).abs() < 1e-6);
    assert!((after.shoulders_distance - base.shoulders_distance).abs() < 1e-6);
    assert!((after.shoulders_width - base.shoulders_width).abs() < 1e-6);
    assert!((after.upper_arm - base.upper_arm).abs() < 1e-6);
    assert!((after.lower_arm - base.lower_arm).abs() < 1e-6);
    assert!((after.hand - base.hand).abs() < 1e-6);
    assert!((after.foot_length - base.foot_length).abs() < 1e-6);
    assert!((after.foot_shift - base.foot_shift).abs() < 1e-6);

    // Duplicate Apply rejected.
    let ep3 = core.project_overview().profile_epoch;
    admit(
        &mut ring,
        t3 + 20,
        command(
            22,
            Command::AutoBone(AutoBoneCommand::Apply {
                job: job2,
                epoch: ep3,
            }),
        ),
    );
    out.effects.clear();
    core.advance(ring.seal(ms(t3 + 20)), &mut out);
    assert!(out.effects.iter().any(|e| matches!(
        e,
        EngineEffect::CommandReply {
            result: Err(CommandError::Precondition(_)),
            ..
        }
    )));

    // Reset & Pause during Recording abort cleanly.
    for t in ((t3 + 22)..=(t3 + 200)).step_by(2) {
        feed_autobone_motion_step(&mut ring, t, &channels, t % 20 == 0);
        if t % 20 == 0 {
            core.advance(ring.seal(ms(t)), &mut out);
        }
    }
    let t_rec = t3 + 220;
    admit(
        &mut ring,
        t_rec,
        command(
            30,
            Command::AutoBone(AutoBoneCommand::StartRecording {
                preserve_user_height: true,
                epoch: ep3,
            }),
        ),
    );
    core.advance(ring.seal(ms(t_rec)), &mut out);
    assert_eq!(
        core.calibration_status().autobone.phase,
        crate::AutoBonePhase::Recording
    );
    admit(
        &mut ring,
        t_rec + 20,
        command(31, Command::Reset(ResetKind::Full)),
    );
    core.advance(ring.seal(ms(t_rec + 20)), &mut out);
    assert_eq!(
        core.calibration_status().autobone.phase,
        crate::AutoBonePhase::Failed
    );
    assert_eq!(
        core.calibration_status().autobone.failure,
        Some(slimevr_solver::AutoBoneFailure::InterruptedByReset)
    );

    // Config reset invalidates Failed / Ready -> Idle.
    admit(&mut ring, t_rec + 40, command(32, Command::ResetSettings));
    core.advance(ring.seal(ms(t_rec + 40)), &mut out);
    assert_eq!(
        core.calibration_status().autobone.phase,
        crate::AutoBonePhase::Idle
    );

    // Pause during Recording aborts to InterruptedByPause.
    for t in ((t_rec + 42)..=(t_rec + 240)).step_by(2) {
        feed_autobone_motion_step(&mut ring, t, &channels, t % 20 == 0);
        if t % 20 == 0 {
            core.advance(ring.seal(ms(t)), &mut out);
        }
    }
    let ep4 = core.project_overview().profile_epoch;
    let t_rec2 = t_rec + 260;
    admit(
        &mut ring,
        t_rec2,
        command(
            33,
            Command::AutoBone(AutoBoneCommand::StartRecording {
                preserve_user_height: true,
                epoch: ep4,
            }),
        ),
    );
    core.advance(ring.seal(ms(t_rec2)), &mut out);
    admit(
        &mut ring,
        t_rec2 + 20,
        command(34, Command::SetPauseTracking(true)),
    );
    core.advance(ring.seal(ms(t_rec2 + 20)), &mut out);
    assert_eq!(
        core.calibration_status().autobone.phase,
        crate::AutoBonePhase::Failed
    );
    assert_eq!(
        core.calibration_status().autobone.failure,
        Some(slimevr_solver::AutoBoneFailure::InterruptedByPause)
    );
}

#[test]
fn autobone_readiness_stays_stable_for_1hz_stationary_trackers() {
    let (mut core, mut ring, mut out, channels) =
        setup_autobone_rig(TransportOrigin::Driver, TransportOrigin::HidV3);
    assert!(core.calibration_status().autobone.readiness.is_ready());

    let rot = RawRotation::from_wire_xyzw([0.0, 0.0, 0.0, 1.0]);
    for t in (270..=4_200).step_by(20) {
        // HMD keeps streaming at 50 Hz; stationary body IMUs heartbeat once per second (1 Hz).
        admit(
            &mut ring,
            t,
            WorldInput::Ingress(IngressEvent::Sample {
                channel: channels[0],
                sample: RawSample {
                    captured_at: CaptureTime(ms(t)),
                    pose_time: PoseTime(ms(t)),
                    rotation: Some(rot),
                    position: Some(slimevr_domain::Point::new(0.0, 1.65, 0.0)),
                    accel_mps2: None,
                    mag_ut: None,
                },
            }),
        );
        if (t - 270).is_multiple_of(1_000) {
            for &ch in &channels[1..] {
                admit(
                    &mut ring,
                    t,
                    WorldInput::Ingress(IngressEvent::Sample {
                        channel: ch,
                        sample: RawSample {
                            captured_at: CaptureTime(ms(t)),
                            pose_time: PoseTime(ms(t)),
                            rotation: Some(rot),
                            position: None,
                            accel_mps2: Some(Vector::new(0.0, 9.81, 0.0)),
                            mag_ut: None,
                        },
                    }),
                );
            }
        }
        core.advance(ring.seal(ms(t)), &mut out);
        if t.is_multiple_of(250) {
            let r = core.calibration_status().autobone.readiness;
            assert!(r.has_torso, "torso flickered false at t={t}");
            assert!(r.has_legs, "legs flickered false at t={t}");
            assert!(r.is_ready(), "readiness flickered false at t={t}");
        }
    }

    // Once body packets stop for > 2000 ms (and tracker leaves fresh window), readiness clears.
    for t in (4_220..=6_300).step_by(20) {
        admit(
            &mut ring,
            t,
            WorldInput::Ingress(IngressEvent::Sample {
                channel: channels[0],
                sample: RawSample {
                    captured_at: CaptureTime(ms(t)),
                    pose_time: PoseTime(ms(t)),
                    rotation: Some(rot),
                    position: Some(slimevr_domain::Point::new(0.0, 1.65, 0.0)),
                    accel_mps2: None,
                    mag_ut: None,
                },
            }),
        );
        core.advance(ring.seal(ms(t)), &mut out);
    }
    let after = core.calibration_status().autobone.readiness;
    assert!(!after.has_torso);
    assert!(!after.has_legs);
    assert!(!after.is_ready());
}

#[test]
fn autobone_recording_handles_1hz_stationary_neutral_and_rejects_moving_drop() {
    let (mut core, mut ring, mut out, channels) =
        setup_autobone_rig(TransportOrigin::Driver, TransportOrigin::HidV3);
    let epoch = core.project_overview().profile_epoch;

    admit(
        &mut ring,
        300,
        command(
            1,
            Command::AutoBone(AutoBoneCommand::StartRecording {
                preserve_user_height: true,
                epoch,
            }),
        ),
    );
    core.advance(ring.seal(ms(300)), &mut out);
    assert_eq!(
        core.calibration_status().autobone.phase,
        crate::AutoBonePhase::Recording
    );

    let neutral_rot = RawRotation::from_wire_xyzw([0.0, 0.0, 0.0, 1.0]);
    let mut started_rec = None;
    for t in (302..=21_000).step_by(2) {
        let elapsed_ms = t - 300;
        let is_moving = (2_000..=18_500).contains(&elapsed_ms);
        if is_moving {
            // Keep clean 50 Hz IMU cadence when moving, with a single 500 ms drop on channel 2 at 5000..5500
            // Wait: test StartNeutral + Moving + EndNeutral completion cleanly here, and test moving drop below.
            feed_autobone_motion_step(&mut ring, t, &channels, t % 20 == 0);
        } else {
            // 500 Hz HMD + 1 Hz stationary body IMUs during StartNeutral and EndNeutral.
            admit(
                &mut ring,
                t,
                WorldInput::Ingress(IngressEvent::Sample {
                    channel: channels[0],
                    sample: RawSample {
                        captured_at: CaptureTime(ms(t)),
                        pose_time: PoseTime(ms(t)),
                        rotation: Some(neutral_rot),
                        position: Some(slimevr_domain::Point::new(0.0, 1.65, 0.0)),
                        accel_mps2: None,
                        mag_ut: None,
                    },
                }),
            );
            if elapsed_ms.is_multiple_of(1_000) {
                for &ch in &channels[1..] {
                    admit(
                        &mut ring,
                        t,
                        WorldInput::Ingress(IngressEvent::Sample {
                            channel: ch,
                            sample: RawSample {
                                captured_at: CaptureTime(ms(t)),
                                pose_time: PoseTime(ms(t)),
                                rotation: Some(neutral_rot),
                                position: None,
                                accel_mps2: Some(Vector::new(0.0, 9.81, 0.0)),
                                mag_ut: None,
                            },
                        }),
                    );
                }
            }
        }
        if t % 20 == 0 {
            out.effects.clear();
            core.advance(ring.seal(ms(t)), &mut out);
            for eff in out.effects.drain(..) {
                if let EngineEffect::StartAutoBoneJob { recording, .. } = eff {
                    started_rec = Some(recording);
                }
            }
            if started_rec.is_some() {
                break;
            }
        }
    }
    let rec = started_rec.expect("1 Hz stationary StartNeutral/EndNeutral should complete cleanly");
    assert_ne!(
        core.calibration_status().autobone.failure,
        Some(slimevr_solver::AutoBoneFailure::MissingTrackers)
    );
    let has_start_neutral = rec
        .frames
        .iter()
        .any(|f| f.sub_phase == slimevr_solver::AutoBoneRecordingSubPhase::StartNeutral);
    let has_end_neutral = rec
        .frames
        .iter()
        .any(|f| f.sub_phase == slimevr_solver::AutoBoneRecordingSubPhase::EndNeutral);
    assert!(has_start_neutral);
    assert!(has_end_neutral);

    // Separate check: a 500 ms gap across a large (25 deg) rotation jump drops slots instead of smearing.
    let (mut core2, mut ring2, mut out2, ch2) =
        setup_autobone_rig(TransportOrigin::Driver, TransportOrigin::HidV3);
    let ep2 = core2.project_overview().profile_epoch;
    admit(
        &mut ring2,
        300,
        command(
            2,
            Command::AutoBone(AutoBoneCommand::StartRecording {
                preserve_user_height: true,
                epoch: ep2,
            }),
        ),
    );
    core2.advance(ring2.seal(ms(300)), &mut out2);
    let r0 = RawRotation::from_wire_xyzw([0.0, 0.0, 0.0, 1.0]);
    let r25 = RawRotation::from_wire_xyzw(
        Rotation::<WorldSpace, WorldSpace>::from_euler_yxz(25_f32.to_radians(), 0.0, 0.0).xyzw(),
    );
    for t in (302..=900).step_by(2) {
        admit(
            &mut ring2,
            t,
            WorldInput::Ingress(IngressEvent::Sample {
                channel: ch2[0],
                sample: RawSample {
                    captured_at: CaptureTime(ms(t)),
                    pose_time: PoseTime(ms(t)),
                    rotation: Some(r0),
                    position: Some(slimevr_domain::Point::new(0.0, 1.65, 0.0)),
                    accel_mps2: None,
                    mag_ut: None,
                },
            }),
        );
        if t == 320 || t == 820 {
            for (idx, &ch) in ch2.iter().enumerate().skip(1) {
                let r = if idx == 2 && t == 820 { r25 } else { r0 };
                admit(
                    &mut ring2,
                    t,
                    WorldInput::Ingress(IngressEvent::Sample {
                        channel: ch,
                        sample: RawSample {
                            captured_at: CaptureTime(ms(t)),
                            pose_time: PoseTime(ms(t)),
                            rotation: Some(r),
                            position: None,
                            accel_mps2: Some(Vector::new(0.0, 9.81, 0.0)),
                            mag_ut: None,
                        },
                    }),
                );
            }
        }
        if t % 20 == 0 {
            core2.advance(ring2.seal(ms(t)), &mut out2);
        }
    }
    let rec2 = core2
        .calibration_status()
        .autobone
        .recording
        .expect("recording active");
    assert!(
        rec2.usable_frames <= 4,
        "500 ms + 25 deg gap must NOT be interpolated into moving frames, got {} usable",
        rec2.usable_frames
    );
}

#[test]
fn driver_hmd_disconnect_with_battery_stays_disconnected_and_clears_solver_head() {
    let mut core = engine();
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(32, 4);

    let driver_ch = channel(1, 1);
    admit(&mut ring, 0, open(driver_ch, TransportOrigin::Driver));
    admit(
        &mut ring,
        0,
        WorldInput::Ingress(IngressEvent::TrackerRegistered {
            channel: driver_ch,
            identity: TrackerIdentity::Persistent(HardwareTrackerId::Driver {
                hardware_id: "hmd-1".into(),
            }),
            meta: TrackerHardwareMeta {
                intended_role: Some(Bone::Head),
                reliable_reference: true,
                ..TrackerHardwareMeta::default()
            },
        }),
    );
    let head_rot = RawRotation::from_wire_xyzw(
        Rotation::<slimevr_domain::SensorSpace, WorldSpace>::from_axis_angle(Vector::Y, 0.4).xyzw(),
    );
    admit(
        &mut ring,
        20,
        WorldInput::Ingress(IngressEvent::Sample {
            channel: driver_ch,
            sample: RawSample {
                captured_at: CaptureTime(ms(20)),
                pose_time: PoseTime(ms(20)),
                rotation: Some(head_rot),
                position: Some(slimevr_domain::Point::new(0.0, 1.7, 0.0)),
                accel_mps2: None,
                mag_ut: None,
            },
        }),
    );
    core.advance(ring.seal(ms(20)), &mut out);
    assert_eq!(core.solver_input_active(Bone::Head), (true, true));

    // Occluded Head retains its last head position; Disconnected clears solver Head input completely.
    admit(
        &mut ring,
        40,
        WorldInput::Ingress(IngressEvent::TrackerStatusUpdated {
            channel: driver_ch,
            status: TrackerStatus::Occluded,
            completed_rest_calibration: None,
        }),
    );
    core.advance(ring.seal(ms(40)), &mut out);
    assert_eq!(core.solver_input_active(Bone::Head), (true, true));

    // Recovering directly from Occluded -> Ok must clear occlusion and apply updated Head positions.
    admit(
        &mut ring,
        50,
        WorldInput::Ingress(IngressEvent::TrackerStatusUpdated {
            channel: driver_ch,
            status: TrackerStatus::Active(ActiveStatus::Ok),
            completed_rest_calibration: None,
        }),
    );
    admit(
        &mut ring,
        50,
        WorldInput::Ingress(IngressEvent::Sample {
            channel: driver_ch,
            sample: RawSample {
                captured_at: CaptureTime(ms(50)),
                pose_time: PoseTime(ms(50)),
                rotation: Some(head_rot),
                position: Some(slimevr_domain::Point::new(0.25, 1.82, -0.1)),
                accel_mps2: None,
                mag_ut: None,
            },
        }),
    );
    core.advance(ring.seal(ms(50)), &mut out);
    // Advance one 2ms solver tick with another pose sample so the solver steps cleanly to t=52ms.
    admit(
        &mut ring,
        52,
        WorldInput::Ingress(IngressEvent::Sample {
            channel: driver_ch,
            sample: RawSample {
                captured_at: CaptureTime(ms(52)),
                pose_time: PoseTime(ms(52)),
                rotation: Some(head_rot),
                position: Some(slimevr_domain::Point::new(0.25, 1.82, -0.1)),
                accel_mps2: None,
                mag_ut: None,
            },
        }),
    );
    core.advance(ring.seal(ms(52)), &mut out);
    let head_pos = out.poses.last().unwrap().bones[Bone::Head.index()].head.0;
    assert!(
        head_pos[0] > 0.05 && head_pos[1] > 1.72 && (head_pos[2]) < -0.02,
        "Occluded -> Ok must deliver updated Head positions to solver (got {head_pos:?})"
    );
    assert_eq!(
        core.project_overview().trackers[0].status,
        TrackerStatus::Active(ActiveStatus::Ok)
    );

    admit(
        &mut ring,
        60,
        WorldInput::Ingress(IngressEvent::TrackerStatusUpdated {
            channel: driver_ch,
            status: TrackerStatus::Disconnected,
            completed_rest_calibration: None,
        }),
    );
    core.advance(ring.seal(ms(60)), &mut out);
    let after_disc = core.project_overview();
    assert_eq!(after_disc.trackers[0].status, TrackerStatus::Disconnected);
    assert_eq!(after_disc.trackers[0].assigned_bone, Some(Bone::Head));
    assert_eq!(core.solver_input_active(Bone::Head), (false, false));

    // Reconnect with identical pre-disconnect pose -> solver Head input resumes.
    admit(
        &mut ring,
        80,
        WorldInput::Ingress(IngressEvent::TrackerStatusUpdated {
            channel: driver_ch,
            status: TrackerStatus::Active(ActiveStatus::Ok),
            completed_rest_calibration: None,
        }),
    );
    admit(
        &mut ring,
        80,
        WorldInput::Ingress(IngressEvent::Sample {
            channel: driver_ch,
            sample: RawSample {
                captured_at: CaptureTime(ms(80)),
                pose_time: PoseTime(ms(80)),
                rotation: Some(head_rot),
                position: Some(slimevr_domain::Point::new(0.0, 1.7, 0.0)),
                accel_mps2: None,
                mag_ut: None,
            },
        }),
    );
    core.advance(ring.seal(ms(80)), &mut out);
    assert_eq!(core.solver_input_active(Bone::Head), (true, true));
}

#[test]
fn driver_hmd_reclaims_head_across_osc_takeover_and_release_without_fighting_manual_unassign() {
    let mut core = engine();
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(64, 4);

    let driver_ch = channel(1, 1);
    let osc_ch = channel(2, 1);
    admit(&mut ring, 0, open(driver_ch, TransportOrigin::Driver));
    admit(&mut ring, 0, open(osc_ch, TransportOrigin::VrChatOsc));
    admit(
        &mut ring,
        0,
        WorldInput::Ingress(IngressEvent::TrackerRegistered {
            channel: driver_ch,
            identity: TrackerIdentity::Persistent(HardwareTrackerId::Driver {
                hardware_id: "hmd-main".into(),
            }),
            meta: TrackerHardwareMeta {
                intended_role: Some(Bone::Head),
                reliable_reference: true,
                ..TrackerHardwareMeta::default()
            },
        }),
    );
    core.advance(ring.seal(ms(0)), &mut out);
    let hmd_key = core.project_overview().trackers[0].key;

    // 1) HMD goes Disconnected -> OSC Head claims Bone::Head -> OSC leaves -> HMD returns online.
    admit(
        &mut ring,
        20,
        WorldInput::Ingress(IngressEvent::TrackerStatusUpdated {
            channel: driver_ch,
            status: TrackerStatus::Disconnected,
            completed_rest_calibration: None,
        }),
    );
    admit(
        &mut ring,
        20,
        WorldInput::Ingress(IngressEvent::TrackerRegistered {
            channel: osc_ch,
            identity: TrackerIdentity::Ephemeral {
                origin: slimevr_domain::EphemeralOrigin::VrChatOsc,
                name: "osc-head".into(),
            },
            meta: TrackerHardwareMeta {
                intended_role: Some(Bone::Head),
                ..TrackerHardwareMeta::default()
            },
        }),
    );
    core.advance(ring.seal(ms(20)), &mut out);
    let osc_key = core
        .project_overview()
        .trackers
        .iter()
        .find(|r| r.key != hmd_key)
        .unwrap()
        .key;
    assert_eq!(
        core.project_overview()
            .trackers
            .iter()
            .find(|r| r.key == osc_key)
            .unwrap()
            .assigned_bone,
        Some(Bone::Head)
    );
    assert_eq!(
        core.project_overview()
            .trackers
            .iter()
            .find(|r| r.key == hmd_key)
            .unwrap()
            .assigned_bone,
        None
    );

    // OSC leaves while HMD is still offline, then HMD returns -> HMD reclaims Bone::Head.
    admit(
        &mut ring,
        40,
        WorldInput::Ingress(IngressEvent::TrackerUnpaired { channel: osc_ch }),
    );
    core.advance(ring.seal(ms(40)), &mut out);
    admit(
        &mut ring,
        60,
        WorldInput::Ingress(IngressEvent::TrackerStatusUpdated {
            channel: driver_ch,
            status: TrackerStatus::Active(ActiveStatus::Ok),
            completed_rest_calibration: None,
        }),
    );
    core.advance(ring.seal(ms(60)), &mut out);
    assert_eq!(
        core.project_overview()
            .trackers
            .iter()
            .find(|r| r.key == hmd_key)
            .unwrap()
            .assigned_bone,
        Some(Bone::Head)
    );

    // 2) HMD offline -> OSC takes Head -> HMD returns while OSC is still present (must NOT steal!)
    // -> OSC leaves -> HMD reclaims Head on occupant-leave edge.
    admit(
        &mut ring,
        80,
        WorldInput::Ingress(IngressEvent::TrackerStatusUpdated {
            channel: driver_ch,
            status: TrackerStatus::Disconnected,
            completed_rest_calibration: None,
        }),
    );
    admit(
        &mut ring,
        80,
        WorldInput::Ingress(IngressEvent::TrackerRegistered {
            channel: osc_ch,
            identity: TrackerIdentity::Ephemeral {
                origin: slimevr_domain::EphemeralOrigin::VrChatOsc,
                name: "osc-head-2".into(),
            },
            meta: TrackerHardwareMeta {
                intended_role: Some(Bone::Head),
                ..TrackerHardwareMeta::default()
            },
        }),
    );
    core.advance(ring.seal(ms(80)), &mut out);
    admit(
        &mut ring,
        100,
        WorldInput::Ingress(IngressEvent::TrackerStatusUpdated {
            channel: driver_ch,
            status: TrackerStatus::Active(ActiveStatus::Ok),
            completed_rest_calibration: None,
        }),
    );
    core.advance(ring.seal(ms(100)), &mut out);
    assert_eq!(
        core.project_overview()
            .trackers
            .iter()
            .find(|r| r.key == hmd_key)
            .unwrap()
            .assigned_bone,
        None,
        "returning HMD must not steal Head from an active occupant"
    );

    admit(
        &mut ring,
        120,
        WorldInput::Ingress(IngressEvent::TrackerUnpaired { channel: osc_ch }),
    );
    core.advance(ring.seal(ms(120)), &mut out);
    assert_eq!(
        core.project_overview()
            .trackers
            .iter()
            .find(|r| r.key == hmd_key)
            .unwrap()
            .assigned_bone,
        Some(Bone::Head),
        "HMD must reclaim Head when competing occupant leaves"
    );

    // 3) Explicit user unassign from Head sets manual opt-out; disconnect+reconnect does NOT reclaim
    // until ResetTrackerAssignments.
    let epoch = core.project_overview().profile_epoch;
    admit(
        &mut ring,
        140,
        command(
            1,
            Command::AssignTracker {
                tracker: hmd_key,
                epoch,
                bone: None,
            },
        ),
    );
    core.advance(ring.seal(ms(140)), &mut out);
    admit(
        &mut ring,
        160,
        WorldInput::Ingress(IngressEvent::TrackerStatusUpdated {
            channel: driver_ch,
            status: TrackerStatus::Disconnected,
            completed_rest_calibration: None,
        }),
    );
    core.advance(ring.seal(ms(160)), &mut out);
    admit(
        &mut ring,
        180,
        WorldInput::Ingress(IngressEvent::TrackerStatusUpdated {
            channel: driver_ch,
            status: TrackerStatus::Active(ActiveStatus::Ok),
            completed_rest_calibration: None,
        }),
    );
    core.advance(ring.seal(ms(180)), &mut out);
    assert_eq!(
        core.project_overview()
            .trackers
            .iter()
            .find(|r| r.key == hmd_key)
            .unwrap()
            .assigned_bone,
        None,
        "manually unassigned HMD must stay unassigned across status reconnect"
    );

    // 4) Closing driver session and opening a new session with the same hardware ID keeps manual opt-out
    // until ResetTrackerAssignments; and manually moving OSC off Head wakes a waiting present HMD.
    admit(
        &mut ring,
        200,
        WorldInput::Ingress(IngressEvent::SessionClosed {
            session: driver_ch.session,
        }),
    );
    core.advance(ring.seal(ms(200)), &mut out);
    let driver_ch2 = channel(3, 1);
    admit(&mut ring, 220, open(driver_ch2, TransportOrigin::Driver));
    admit(
        &mut ring,
        220,
        WorldInput::Ingress(IngressEvent::TrackerRegistered {
            channel: driver_ch2,
            identity: TrackerIdentity::Persistent(HardwareTrackerId::Driver {
                hardware_id: "hmd-main".into(),
            }),
            meta: TrackerHardwareMeta {
                intended_role: Some(Bone::Head),
                reliable_reference: true,
                ..TrackerHardwareMeta::default()
            },
        }),
    );
    core.advance(ring.seal(ms(220)), &mut out);
    assert_eq!(
        core.project_overview()
            .trackers
            .iter()
            .find(|r| r.key == hmd_key)
            .unwrap()
            .assigned_bone,
        None,
        "manually unassigned HMD must stay unassigned across SessionClosed reconnect"
    );

    let epoch = core.project_overview().profile_epoch;
    admit(
        &mut ring,
        240,
        command(2, Command::ResetTrackerAssignments { epoch }),
    );
    core.advance(ring.seal(ms(240)), &mut out);
    assert_eq!(
        core.project_overview()
            .trackers
            .iter()
            .find(|r| r.key == hmd_key)
            .unwrap()
            .assigned_bone,
        Some(Bone::Head),
        "ResetTrackerAssignments restores Head role after explicit unassign"
    );

    // OSC steals Head while HMD is offline -> HMD returns online -> manually moving OSC to Chest wakes HMD.
    admit(
        &mut ring,
        260,
        WorldInput::Ingress(IngressEvent::TrackerStatusUpdated {
            channel: driver_ch2,
            status: TrackerStatus::Disconnected,
            completed_rest_calibration: None,
        }),
    );
    admit(
        &mut ring,
        260,
        WorldInput::Ingress(IngressEvent::TrackerRegistered {
            channel: osc_ch,
            identity: TrackerIdentity::Ephemeral {
                origin: slimevr_domain::EphemeralOrigin::VrChatOsc,
                name: "osc-head-3".into(),
            },
            meta: TrackerHardwareMeta {
                intended_role: Some(Bone::Head),
                ..TrackerHardwareMeta::default()
            },
        }),
    );
    core.advance(ring.seal(ms(260)), &mut out);
    let osc_key3 = core
        .project_overview()
        .trackers
        .iter()
        .find(|r| r.key != hmd_key)
        .unwrap()
        .key;
    admit(
        &mut ring,
        280,
        WorldInput::Ingress(IngressEvent::TrackerStatusUpdated {
            channel: driver_ch2,
            status: TrackerStatus::Active(ActiveStatus::Ok),
            completed_rest_calibration: None,
        }),
    );
    core.advance(ring.seal(ms(280)), &mut out);
    let epoch = core.project_overview().profile_epoch;
    admit(
        &mut ring,
        300,
        command(
            3,
            Command::AssignTracker {
                tracker: osc_key3,
                epoch,
                bone: Some(Bone::UpperChest),
            },
        ),
    );
    core.advance(ring.seal(ms(300)), &mut out);
    assert_eq!(
        core.project_overview()
            .trackers
            .iter()
            .find(|r| r.key == hmd_key)
            .unwrap()
            .assigned_bone,
        Some(Bone::Head),
        "moving active occupant off Head must wake waiting HMD"
    );
}

#[test]
fn warmup_indicator_requires_genuine_temperature_samples_and_flags_bmi160_cold_start() {
    use slimevr_state::{IMU_TYPE_BMI160, TrackerWarmupState};

    let mut core = engine();
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(64, 4);

    let udp_ch = channel(1, 0);
    let bmi_ch = channel(2, 0);
    admit(&mut ring, 0, open(udp_ch, TransportOrigin::Udp));
    admit(&mut ring, 0, open(bmi_ch, TransportOrigin::Udp));
    admit(
        &mut ring,
        0,
        WorldInput::Ingress(IngressEvent::TrackerRegistered {
            channel: udp_ch,
            identity: TrackerIdentity::Persistent(HardwareTrackerId::Udp {
                device_mac_or_host: "AA:BB:CC:DD:EE:01".into(),
                sensor_index: 0,
            }),
            meta: TrackerHardwareMeta {
                imu_type: 11, // BMI270
                ..TrackerHardwareMeta::default()
            },
        }),
    );
    admit(
        &mut ring,
        0,
        WorldInput::Ingress(IngressEvent::TrackerRegistered {
            channel: bmi_ch,
            identity: TrackerIdentity::Persistent(HardwareTrackerId::Udp {
                device_mac_or_host: "AA:BB:CC:DD:EE:02".into(),
                sensor_index: 0,
            }),
            meta: TrackerHardwareMeta {
                imu_type: IMU_TYPE_BMI160,
                ..TrackerHardwareMeta::default()
            },
        }),
    );
    core.advance(ring.seal(ms(0)), &mut out);

    // At t=0: StartupHold for non-reliable IMU trackers.
    let ov0 = core.project_overview();
    assert_eq!(
        ov0.trackers[0].warmup_state,
        TrackerWarmupState::StartupHold { remaining_secs: 25 }
    );

    // BMI160 dropping below 15C only 2s after an initial warm sample (within 10s decimation) still flags ColdStart.
    admit(
        &mut ring,
        1_000,
        WorldInput::Ingress(IngressEvent::Telemetry {
            channel: bmi_ch,
            captured_at: CaptureTime(ms(1_000)),
            battery_pct: None,
            volts: None,
            temp_c: Some(16.0),
            rssi_dbm: None,
        }),
    );
    core.advance(ring.seal(ms(1_000)), &mut out);
    assert_ne!(
        core.project_overview().trackers[1].warmup_state,
        TrackerWarmupState::ColdStart
    );
    admit(
        &mut ring,
        3_000,
        WorldInput::Ingress(IngressEvent::Telemetry {
            channel: bmi_ch,
            captured_at: CaptureTime(ms(3_000)),
            battery_pct: None,
            volts: None,
            temp_c: Some(12.5),
            rssi_dbm: None,
        }),
    );
    // One genuine temperature on udp_ch at t=1s, followed only by RSSI for 3 minutes -> MUST NOT become Stable!
    admit(
        &mut ring,
        1_000,
        WorldInput::Ingress(IngressEvent::Telemetry {
            channel: udp_ch,
            captured_at: CaptureTime(ms(1_000)),
            battery_pct: None,
            volts: None,
            temp_c: Some(28.0),
            rssi_dbm: None,
        }),
    );
    core.advance(ring.seal(ms(3_000)), &mut out);
    assert_eq!(
        core.project_overview().trackers[1].warmup_state,
        TrackerWarmupState::ColdStart
    );

    for sec in (5_u64..=180).step_by(4) {
        let t = sec * 1_000;
        admit(
            &mut ring,
            t,
            WorldInput::Ingress(IngressEvent::Telemetry {
                channel: udp_ch,
                captured_at: CaptureTime(ms(t)),
                battery_pct: None,
                volts: None,
                temp_c: None,
                rssi_dbm: Some(-55),
            }),
        );
        core.advance(ring.seal(ms(t)), &mut out);
    }
    let after_rssi_only = core.project_overview();
    assert_ne!(
        after_rssi_only.trackers[0].warmup_state,
        TrackerWarmupState::Stable,
        "a single temp sample followed only by RSSI must never become Stable"
    );
    assert_eq!(
        after_rssi_only.trackers[0].warmup_state,
        TrackerWarmupState::Unknown
    );

    // Equal temperature returning after a >60s stale gap (28.0 at t=181s) must start WarmingUp, NOT jump straight to Stable.
    admit(
        &mut ring,
        181_000,
        WorldInput::Ingress(IngressEvent::Telemetry {
            channel: udp_ch,
            captured_at: CaptureTime(ms(181_000)),
            battery_pct: None,
            volts: None,
            temp_c: Some(28.0),
            rssi_dbm: None,
        }),
    );
    core.advance(ring.seal(ms(181_000)), &mut out);
    assert!(matches!(
        core.project_overview().trackers[0].warmup_state,
        TrackerWarmupState::WarmingUp { .. }
    ));

    // Genuine repeated identical temperature packets over >=120s must reach Stable once the 28.0C sample ages out.
    let prev_rev = after_rssi_only.trackers[0].row_revision;
    for sec in (184_u64..=380).step_by(4) {
        let t = sec * 1_000;
        let temp_c = (sec % 12 == 0).then_some(32.5);
        admit(
            &mut ring,
            t,
            WorldInput::Ingress(IngressEvent::Telemetry {
                channel: udp_ch,
                captured_at: CaptureTime(ms(t)),
                battery_pct: None,
                volts: None,
                temp_c,
                rssi_dbm: Some(-55),
            }),
        );
        core.advance(ring.seal(ms(t)), &mut out);
    }
    let stable_ov = core.project_overview();
    assert_eq!(
        stable_ov.trackers[0].warmup_state,
        TrackerWarmupState::Stable
    );
    assert!(stable_ov.trackers[0].row_revision > prev_rev);
}

#[test]
fn fallback_routing_persists_torso_and_legs_only_excluding_arms_and_sole_trackers() {
    let mut core = engine();
    let mut ring = AdmissionRing::new(64, 8);
    let mut out = Collect::default();

    let drv = channel(1, 0);
    start_driver(&mut ring, 0, drv);
    let thigh_ch = channel(2, 0);
    let shin_ch = channel(3, 0);
    let upper_arm_ch = channel(4, 0);
    let lower_arm_ch = channel(5, 0);
    let right_leg_ch = channel(6, 0);

    for (idx, (ch, mac)) in [
        (thigh_ch, "aa:00:00:00:00:01"),
        (shin_ch, "aa:00:00:00:00:02"),
        (upper_arm_ch, "aa:00:00:00:00:03"),
        (lower_arm_ch, "aa:00:00:00:00:04"),
        (right_leg_ch, "aa:00:00:00:00:05"),
    ]
    .into_iter()
    .enumerate()
    {
        admit(&mut ring, idx as u64 + 1, open(ch, TransportOrigin::Udp));
        admit(
            &mut ring,
            idx as u64 + 1,
            registered(
                ch,
                HardwareTrackerId::Udp {
                    device_mac_or_host: mac.into(),
                    sensor_index: 0,
                },
                None,
            ),
        );
        admit(&mut ring, idx as u64 + 1, sample(ch, idx as u64 + 1, 0.0));
    }
    core.advance(ring.seal(ms(10)), &mut out);

    let ov = core.project_overview();
    let epoch = ov.profile_epoch;
    let bones = [
        Bone::LeftUpperLeg,
        Bone::LeftLowerLeg,
        Bone::LeftUpperArm,
        Bone::LeftLowerArm,
        Bone::RightUpperLeg,
    ];
    for (idx, bone) in bones.into_iter().enumerate() {
        let key = ov.trackers[idx + 1].key;
        admit(
            &mut ring,
            20 + idx as u64,
            command(
                100 + idx as u64,
                Command::AssignTracker {
                    tracker: key,
                    epoch,
                    bone: Some(bone),
                },
            ),
        );
    }
    core.advance(ring.seal(ms(30)), &mut out);

    let thigh_key = ov.trackers[1].key;
    let arm_key = ov.trackers[3].key;
    let right_leg_key = ov.trackers[5].key;
    assert_ne!(
        core.topology_log().latest().active_routes[Bone::LeftUpperLeg.index()]
            & slimevr_domain::ROUTE_DRIVER,
        0
    );
    assert_ne!(
        core.topology_log().latest().active_routes[Bone::LeftUpperArm.index()]
            & slimevr_domain::ROUTE_DRIVER,
        0
    );
    assert_ne!(
        core.topology_log().latest().active_routes[Bone::RightUpperLeg.index()]
            & slimevr_domain::ROUTE_DRIVER,
        0
    );

    // Keep shin, lower arm alive at t=4_000 while thigh, upper arm, and sole right leg time out at t=5_500.
    admit(&mut ring, 4_000, sample(shin_ch, 4_000, 0.1));
    admit(&mut ring, 4_000, sample(lower_arm_ch, 4_000, 0.1));
    core.advance(ring.seal(ms(5_500)), &mut out);

    let ov_timeout = core.project_overview();
    let find = |k| ov_timeout.trackers.iter().find(|t| t.key == k).unwrap();
    assert!(
        find(thigh_key).fallback_active,
        "LeftUpperLeg should enter fallback while LeftLowerLeg is live"
    );
    assert!(
        !find(arm_key).fallback_active,
        "arms/elbows must never enter fallback"
    );
    assert!(
        !find(right_leg_key).fallback_active,
        "sole tracker on right leg has no live sibling"
    );

    // TimedOut tracker in fallback clears its solver input so input::fallback estimates it live.
    assert!(!core.solver_input_active(Bone::LeftUpperLeg).0);

    // Close thigh and right leg sessions -> Disconnected:
    // LeftUpperLeg stays in fallback and routed, while sole RightUpperLeg drops its route.
    admit(&mut ring, 6_000, close(thigh_ch));
    admit(&mut ring, 6_000, close(right_leg_ch));
    core.advance(ring.seal(ms(6_000)), &mut out);
    let ov_disc = core.project_overview();
    assert!(
        ov_disc
            .trackers
            .iter()
            .find(|t| t.key == thigh_key)
            .unwrap()
            .fallback_active
    );
    assert!(
        !ov_disc
            .trackers
            .iter()
            .find(|t| t.key == right_leg_key)
            .unwrap()
            .fallback_active
    );
    assert_ne!(
        core.topology_log().latest().active_routes[Bone::LeftUpperLeg.index()]
            & slimevr_domain::ROUTE_DRIVER,
        0
    );
    assert_eq!(
        core.topology_log().latest().active_routes[Bone::RightUpperLeg.index()]
            & slimevr_domain::ROUTE_DRIVER,
        0
    );

    // Turning fallbackTracking off drops the fallback route immediately.
    admit(
        &mut ring,
        6_100,
        command(
            200,
            Command::SetEngineSetting {
                key: "fallbackTracking".into(),
                json: "false".into(),
            },
        ),
    );
    core.advance(ring.seal(ms(6_100)), &mut out);
    let ov_off = core.project_overview();
    assert!(
        !ov_off
            .trackers
            .iter()
            .find(|t| t.key == thigh_key)
            .unwrap()
            .fallback_active
    );
    assert_eq!(
        core.topology_log().latest().active_routes[Bone::LeftUpperLeg.index()]
            & slimevr_domain::ROUTE_DRIVER,
        0
    );
}

#[test]
fn connection_health_tracks_freeze_reconnect_ignores_wom_sleep_and_bounds_events() {
    use crate::{ConnectionEventReason, MAX_CONNECTION_EVENTS};

    let mut core = engine();
    let mut ring = AdmissionRing::new(64, 8);
    let mut out = Collect::default();

    let hid_ch = channel(1, 0);
    admit(&mut ring, 0, open(hid_ch, TransportOrigin::HidV3));
    admit(
        &mut ring,
        0,
        registered(
            hid_ch,
            HardwareTrackerId::HidRadioV3 {
                hardware_id: [0x10, 0, 0, 0, 0, 0, 0, 1],
            },
            Some(Bone::Hip),
        ),
    );
    admit(&mut ring, 0, sample(hid_ch, 0, 0.0));
    core.advance(ring.seal(ms(0)), &mut out);
    let key = core.project_overview().trackers[0].key;

    // Ping keeps status Ok while rotation stops -> 1 Hz warmup/health pass flags Frozen after >= 2s.
    admit(
        &mut ring,
        1_500,
        WorldInput::Ingress(IngressEvent::PingRtt {
            channel: hid_ch,
            captured_at: CaptureTime(ms(1_500)),
            rtt_ms: 8,
        }),
    );
    core.advance(ring.seal(ms(2_100)), &mut out);
    let h1 = core.connection_health();
    assert_eq!(h1.tracker_health[0].drop_count, 1);
    assert!(h1.tracker_health[0].is_frozen);
    assert_eq!(
        h1.events.last().unwrap().reason,
        ConnectionEventReason::Frozen
    );

    // Rotation resumes -> clears Frozen and logs Reconnected without adding another drop.
    admit(&mut ring, 2_500, sample(hid_ch, 2_500, 0.2));
    core.advance(ring.seal(ms(2_500)), &mut out);
    let h2 = core.connection_health();
    assert_eq!(h2.tracker_health[0].drop_count, 1);
    assert!(!h2.tracker_health[0].is_frozen);
    assert_eq!(
        h2.events.last().unwrap().reason,
        ConnectionEventReason::Reconnected
    );

    // HID WOM sleep must NOT count as a drop.
    admit(
        &mut ring,
        3_000,
        WorldInput::Ingress(IngressEvent::WakeOnMotion {
            channel: hid_ch,
            captured_at: CaptureTime(ms(3_000)),
            deadline: Some(ms(6_000)),
        }),
    );
    core.advance(ring.seal(ms(5_500)), &mut out);
    assert_eq!(
        core.project_overview().trackers[0].status,
        TrackerStatus::Active(ActiveStatus::Sleeping)
    );
    assert_eq!(core.connection_health().tracker_health[0].drop_count, 1);

    // Clear command resets event list and drop counts.
    admit(&mut ring, 6_000, command(1, Command::ClearConnectionEvents));
    core.advance(ring.seal(ms(6_000)), &mut out);
    let cleared = core.connection_health();
    assert!(cleared.events.is_empty());
    assert_eq!(cleared.tracker_health[0].drop_count, 0);

    // Exceeding MAX_CONNECTION_EVENTS wraps cleanly at 64.
    let mut t = 7_000u64;
    for i in 0..40u64 {
        admit(
            &mut ring,
            t,
            WorldInput::Ingress(IngressEvent::TrackerStatusUpdated {
                channel: hid_ch,
                status: TrackerStatus::Active(ActiveStatus::TimedOut),
                completed_rest_calibration: None,
            }),
        );
        core.advance(ring.seal(ms(t)), &mut out);
        t += 100;
        admit(
            &mut ring,
            t,
            WorldInput::Ingress(IngressEvent::TrackerStatusUpdated {
                channel: hid_ch,
                status: TrackerStatus::Active(ActiveStatus::Ok),
                completed_rest_calibration: None,
            }),
        );
        core.advance(ring.seal(ms(t)), &mut out);
        t += 100;
        let _ = i;
    }
    let wrapped = core.connection_health();
    assert_eq!(wrapped.events.len(), MAX_CONNECTION_EVENTS);
    assert_eq!(wrapped.tracker_health[0].key, key);
    assert_eq!(wrapped.tracker_health[0].drop_count, 40);
}

#[test]
fn observational_drift_measures_ema_rejects_one_off_slip_and_does_not_alter_stay_aligned() {
    let mut core = engine();
    let mut ring = AdmissionRing::new(64, 8);
    let mut out = Collect::default();

    let hmd = channel(1, 0);
    admit(&mut ring, 0, open(hmd, TransportOrigin::Driver));
    admit(
        &mut ring,
        0,
        WorldInput::Ingress(IngressEvent::TrackerRegistered {
            channel: hmd,
            identity: TrackerIdentity::Persistent(HardwareTrackerId::Driver {
                hardware_id: "HMD".into(),
            }),
            meta: TrackerHardwareMeta {
                intended_role: Some(Bone::Head),
                reliable_reference: true,
                ..TrackerHardwareMeta::default()
            },
        }),
    );
    admit(
        &mut ring,
        0,
        WorldInput::Ingress(IngressEvent::Sample {
            channel: hmd,
            sample: RawSample {
                captured_at: CaptureTime(ms(0)),
                pose_time: PoseTime(ms(0)),
                rotation: Some(RawRotation::from_wire_xyzw([0.0, 0.0, 0.0, 1.0])),
                position: Some(slimevr_domain::Point::new(0.0, 1.6, 0.0)),
                accel_mps2: None,
                mag_ut: None,
            },
        }),
    );

    let udp_ch = channel(2, 0);
    admit(&mut ring, 10, open(udp_ch, TransportOrigin::Udp));
    admit(
        &mut ring,
        10,
        registered(
            udp_ch,
            HardwareTrackerId::Udp {
                device_mac_or_host: "dd:00:00:00:00:01".into(),
                sensor_index: 0,
            },
            Some(Bone::Hip),
        ),
    );
    admit(&mut ring, 10, sample(udp_ch, 10, 0.0));
    core.advance(ring.seal(ms(20)), &mut out);

    let init_ov = core.project_overview();
    let hip_key = init_ov
        .trackers
        .iter()
        .find(|t| {
            matches!(
                t.identity,
                TrackerIdentity::Persistent(HardwareTrackerId::Udp { .. })
            )
        })
        .unwrap()
        .key;
    admit(
        &mut ring,
        30,
        command(
            10,
            Command::AssignTracker {
                tracker: hip_key,
                epoch: init_ov.profile_epoch,
                bone: Some(Bone::Hip),
            },
        ),
    );
    core.advance(ring.seal(ms(30)), &mut out);

    // Initial full reset establishes t0 baseline (no drift sample yet).
    admit(
        &mut ring,
        1_000,
        command(1, Command::Reset(ResetKind::Full)),
    );
    core.advance(ring.seal(ms(1_000)), &mut out);
    assert_eq!(
        core.project_overview()
            .trackers
            .iter()
            .find(|t| t.key == hip_key)
            .unwrap()
            .drift_rate_deg_per_min,
        None
    );

    fn keep_alive(
        core: &mut TrackingCore,
        ring: &mut AdmissionRing,
        out: &mut Collect,
        udp_ch: LiveChannel,
        from_ms: u64,
        to_ms: u64,
        yaw_rad: f32,
    ) {
        let mut t = from_ms + 4_000;
        while t < to_ms {
            admit(ring, t, sample(udp_ch, t, yaw_rad));
            core.advance(ring.seal(ms(t)), out);
            t += 4_000;
        }
    }

    // 2 minutes later, raw drifted +4 deg -> 2.0 deg/min.
    keep_alive(&mut core, &mut ring, &mut out, udp_ch, 1_000, 121_000, 0.0);
    admit(
        &mut ring,
        121_000,
        sample(udp_ch, 121_000, 4.0_f32.to_radians()),
    );
    admit(
        &mut ring,
        121_000,
        command(2, Command::Reset(ResetKind::Yaw)),
    );
    core.advance(ring.seal(ms(121_000)), &mut out);
    let r1 = core
        .project_overview()
        .trackers
        .iter()
        .find(|t| t.key == hip_key)
        .unwrap()
        .drift_rate_deg_per_min
        .expect("first drift sample");
    assert!((r1 - 2.0).abs() < 0.05, "expected ~2.0 deg/min, got {r1}");

    // 2 minutes later, +40 deg jump (20 deg/min > 4x & > +5) -> rejected as one-off slip.
    keep_alive(
        &mut core,
        &mut ring,
        &mut out,
        udp_ch,
        121_000,
        241_000,
        4.0_f32.to_radians(),
    );
    admit(
        &mut ring,
        241_000,
        sample(udp_ch, 241_000, 44.0_f32.to_radians()),
    );
    admit(
        &mut ring,
        241_000,
        command(3, Command::Reset(ResetKind::Yaw)),
    );
    core.advance(ring.seal(ms(241_000)), &mut out);
    let r_slip = core
        .project_overview()
        .trackers
        .iter()
        .find(|t| t.key == hip_key)
        .unwrap()
        .drift_rate_deg_per_min
        .unwrap();
    assert!(
        (r_slip - r1).abs() < 1e-4,
        "one-off slip should be rejected"
    );

    // 2 minutes later, normal +6 deg (3.0 deg/min) -> EMA = 2.0 + 0.3*(3-2) = 2.3 deg/min and stability becomes Some.
    keep_alive(
        &mut core,
        &mut ring,
        &mut out,
        udp_ch,
        241_000,
        361_000,
        44.0_f32.to_radians(),
    );
    admit(
        &mut ring,
        361_000,
        sample(udp_ch, 361_000, 50.0_f32.to_radians()),
    );
    admit(
        &mut ring,
        361_000,
        command(4, Command::Reset(ResetKind::Yaw)),
    );
    core.advance(ring.seal(ms(361_000)), &mut out);
    let row = core
        .project_overview()
        .trackers
        .into_vec()
        .into_iter()
        .find(|t| t.key == hip_key)
        .unwrap();
    assert!(
        (row.drift_rate_deg_per_min.unwrap() - 2.3).abs() < 0.1,
        "expected EMA ~2.3 deg/min, got {:?}",
        row.drift_rate_deg_per_min
    );
    assert!(row.drift_stability_deg_per_min.is_some());
}

#[test]
fn stay_aligned_resting_baseline_hysteresis_preserves_micro_shifts_and_relocks_large_turns() {
    use super::world::TrackerMotionTestAccess;
    let mut motion = TrackerMotionTestAccess::new();

    let rot = |pitch_deg: f32, yaw_deg: f32| {
        let q = Rotation::<WorldSpace, WorldSpace>::from_euler_yxz(
            pitch_deg.to_radians(),
            yaw_deg.to_radians(),
            0.0,
        );
        (
            RawRotation::from_wire_xyzw(q.xyzw()),
            q.into_space::<slimevr_domain::BoneSpace, WorldSpace>(),
        )
    };

    // Enter initial rest at 0 deg yaw.
    let (r0, c0) = rot(0.0, 0.0);
    motion.observe(CaptureTime(ms(0)), r0, c0);
    motion.observe(CaptureTime(ms(1_100)), r0, c0);
    let locked_initial = motion.locked_orientation().expect("entered rest");
    assert!(locked_initial.angle_between(c0) < 1e-4);

    // Brief 3 deg twitch (< 3s) then settle back -> must keep original 0 deg baseline.
    let (r3, c3) = rot(0.0, 3.0);
    motion.observe(CaptureTime(ms(1_500)), r3, c3);
    assert!(motion.is_started_rotating());
    motion.observe(CaptureTime(ms(2_600)), r3, c3);
    let relocked = motion.locked_orientation().expect("re-entered rest");
    assert!(
        relocked.angle_between(c0) < 1e-4,
        "expected preserved 0 deg baseline on 3 deg micro-shift"
    );

    // Large pitch tilt (15 deg, even with 0 deg yaw) must NOT reuse old baseline.
    let (r15_pitch, c15_pitch) = rot(15.0, 0.0);
    motion.observe(CaptureTime(ms(3_000)), r15_pitch, c15_pitch);
    motion.observe(CaptureTime(ms(4_100)), r15_pitch, c15_pitch);
    let relocked_pitch = motion.locked_orientation().expect("re-entered rest");
    assert!(
        relocked_pitch.angle_between(c15_pitch) < 1e-4,
        "expected fresh baseline after 15 deg attitude shift"
    );
}
