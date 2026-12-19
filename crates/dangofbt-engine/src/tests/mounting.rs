use super::*;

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
        command(
            2,
            Command::ManualMountingAtEpoch {
                tracker,
                epoch: ProfileEpoch(0),
                mounting,
                fixed: true,
            },
        ),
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
                fixed: false,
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
    assert!(saved.mounting_fixed);
    assert!(core.project_overview().trackers[0].mounting_fixed);
    assert!(out.effects.iter().any(|effect| matches!(
        effect,
        EngineEffect::CommandReply { ticket_id, result: Err(CommandError::StaleEpoch) } if ticket_id.get() == 3
    )));
    assert!(out.effects.iter().any(|effect| matches!(
        effect,
        EngineEffect::CommandReply { ticket_id, result: Err(CommandError::StaleEpoch) } if ticket_id.get() == 4
    )));

    let mut restored = TrackingCore::with_snapshot(
        SkeletonSolver::new([BoneState::DEFAULT; BONE_COUNT]),
        latest_save,
    );
    admit(&mut ring, 2, open(channel, TransportOrigin::HidV3));
    admit(&mut ring, 2, registered(channel, id, None));
    restored.advance(ring.seal(ms(2)), &mut out);
    let row = &restored.project_overview().trackers[0];
    assert!(row.mounting_fixed);
    assert!((row.mounting_yaw_deg().unwrap() - 0.8_f32.to_degrees()).abs() < 0.001);
    admit(
        &mut ring,
        3,
        command(
            5,
            Command::AssignTracker {
                tracker: row.key,
                epoch: restored.project_overview().profile_epoch,
                bone: Some(Bone::LeftUpperLeg),
            },
        ),
    );
    restored.advance(ring.seal(ms(3)), &mut out);
    assert!(!restored.project_overview().trackers[0].mounting_fixed);
}

#[test]
fn swap_tracker_assignments_rejects_stale_inputs_and_saves_both_roles_together() {
    let mut core = engine();
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(16, 4);
    let ids = [1, 2].map(|byte| HardwareTrackerId::HidRadio {
        wireless_addr: [byte; 6],
    });
    for (ch, id) in [channel(1, 0), channel(2, 0)].into_iter().zip(&ids) {
        admit(&mut ring, 0, open(ch, TransportOrigin::HidV3));
        admit(&mut ring, 0, registered(ch, id.clone(), None));
    }
    core.advance(ring.seal(ms(0)), &mut out);
    let overview = core.project_overview();
    let epoch = overview.profile_epoch;
    let [tracker, other] = ids.each_ref().map(|id| {
        overview
            .trackers
            .iter()
            .find(|row| matches!(&row.identity, TrackerIdentity::Persistent(saved) if saved == id))
            .unwrap()
            .key
    });
    for (ticket, tracker, bone) in [(1, tracker, Bone::Hip), (3, other, Bone::LeftFoot)] {
        admit(
            &mut ring,
            1,
            command(
                ticket,
                Command::AssignTracker {
                    tracker,
                    epoch,
                    bone: Some(bone),
                },
            ),
        );
        admit(
            &mut ring,
            1,
            command(
                ticket + 1,
                Command::ManualMountingAtEpoch {
                    tracker,
                    epoch,
                    mounting: Rotation::IDENTITY,
                    fixed: true,
                },
            ),
        );
    }
    core.advance(ring.seal(ms(1)), &mut out);
    out.effects.clear();
    let swap = |epoch, other, other_bone| Command::SwapTrackerAssignments {
        tracker,
        bone: Bone::Hip,
        other,
        other_bone,
        epoch,
    };
    let mut stale = other;
    stale.generation = NonZeroU64::new(other.generation.get() + 1).unwrap();
    for (ticket, request) in [
        (5, swap(ProfileEpoch(epoch.0 + 1), other, Bone::LeftFoot)),
        (6, swap(epoch, stale, Bone::LeftFoot)),
        (7, swap(epoch, other, Bone::RightFoot)),
    ] {
        admit(&mut ring, 2, command(ticket, request));
    }
    core.advance(ring.seal(ms(2)), &mut out);
    let errors: Vec<_> = out
        .effects
        .iter()
        .filter_map(|effect| match effect {
            EngineEffect::CommandReply { result: Err(e), .. } => Some(*e),
            _ => None,
        })
        .collect();
    assert!(matches!(
        errors.as_slice(),
        [
            CommandError::StaleEpoch,
            CommandError::NotFound,
            CommandError::Precondition(_)
        ]
    ));
    assert!(
        core.project_overview()
            .trackers
            .iter()
            .all(|t| t.mounting_fixed)
    );
    admit(&mut ring, 3, command(8, swap(epoch, other, Bone::LeftFoot)));
    core.advance(ring.seal(ms(3)), &mut out);
    let mut saves = out.effects.iter().filter_map(|effect| match effect {
        EngineEffect::ScheduleSave { snapshot, .. } => Some(snapshot),
        _ => None,
    });
    let saved = saves.next().unwrap();
    assert!(saves.next().is_none());
    let overview = core.project_overview();
    for (id, key, bone) in [
        (&ids[0], tracker, Bone::LeftFoot),
        (&ids[1], other, Bone::Hip),
    ] {
        let row = overview.trackers.iter().find(|row| row.key == key).unwrap();
        assert_eq!(row.assigned_bone, Some(bone));
        assert!(!row.mounting_fixed);
        let config = saved.devices().tracker(id).unwrap();
        assert_eq!(config.body_part, Some(bone));
        assert!(!config.mounting_fixed);
    }
}

#[test]
fn mounting_angle_updates_without_samples_and_expires_on_clear_or_reassignment() {
    let mut core = engine();
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(16, 4);
    let ch = channel(1, 0);
    let id = HardwareTrackerId::HidRadioV3 {
        hardware_id: [5; 8],
    };
    core.register_settings_profile("other".into(), SettingsProfile::default());
    admit(&mut ring, 0, open(ch, TransportOrigin::HidV3));
    admit(&mut ring, 0, registered(ch, id, None));
    core.advance(ring.seal(ms(0)), &mut out);
    let initial = &core.project_overview().trackers[0];
    assert_eq!(initial.mounting_yaw_deg(), None);
    let tracker = initial.key;
    let mut revision = initial.row_revision;
    let mut apply = |at, cmd, expected: Option<f32>| {
        admit(&mut ring, at, command(at, cmd));
        core.advance(ring.seal(ms(at)), &mut out);
        let row = &core.project_overview().trackers[0];
        assert!(row.row_revision > revision);
        revision = row.row_revision;
        match expected {
            Some(deg) => assert!((row.mounting_yaw_deg().unwrap() - deg).abs() < 0.001),
            None => assert_eq!(row.mounting_yaw_deg(), None),
        }
    };
    let manual = |deg: f32| Command::ManualMounting {
        tracker,
        mounting: Rotation::from_euler_yxz(0.0, deg.to_radians(), 0.0),
    };
    apply(
        1,
        Command::AssignTracker {
            tracker,
            epoch: ProfileEpoch(0),
            bone: Some(Bone::Hip),
        },
        None,
    );
    apply(2, manual(-76.0), Some(-76.0));
    apply(
        3,
        Command::SwitchSettingsProfile("other".into()),
        Some(-76.0),
    );
    apply(4, Command::Reset(ResetKind::ClearMounting), None);
    apply(5, manual(0.0), Some(0.0));
    apply(
        6,
        Command::AssignTracker {
            tracker,
            epoch: ProfileEpoch(1),
            bone: Some(Bone::UpperChest),
        },
        None,
    );
    apply(7, manual(42.0), Some(42.0));
    admit(
        &mut ring,
        8,
        sample_pose(
            ch,
            8,
            None,
            Some(dangofbt_domain::Point::new(0.0, 1.0, 0.0)),
        ),
    );
    core.advance(ring.seal(ms(8)), &mut out);
    let positional = &core.project_overview().trackers[0];
    assert_eq!(positional.mounting_yaw_deg(), None);
    assert!(positional.row_revision > revision);
}

#[test]
fn digit_mounting_keeps_fingers_toes_and_body_separate_after_full_and_yaw() {
    use dangofbt_state::PersistentSnapshot;

    const FINGERS: [Bone; 6] = [
        Bone::LeftThumbMetacarpal,
        Bone::LeftIndexIntermediate,
        Bone::LeftLittleDistal,
        Bone::RightThumbDistal,
        Bone::RightMiddleProximal,
        Bone::RightRingIntermediate,
    ];
    const TOES: [Bone; 4] = [
        Bone::LeftBigToe,
        Bone::LeftLittleToe,
        Bone::RightBigToe,
        Bone::RightIndexToe,
    ];
    const BODY: [Bone; 4] = [
        Bone::LeftHand,
        Bone::RightHand,
        Bone::LeftFoot,
        Bone::RightFoot,
    ];
    let bones = || FINGERS.into_iter().chain(TOES).chain(BODY);
    let fixed = |bone| matches!(bone, Bone::RightRingIntermediate | Bone::LeftLittleToe);
    let id = |bone: Bone| HardwareTrackerId::HidRadioV3 {
        hardware_id: [bone.index() as u8; 8],
    };
    let ch = |bone: Bone| {
        channel(
            if BODY.contains(&bone) { 2 } else { 1 },
            bone.index() as u16,
        )
    };
    let settings = SettingsProfile::from_json(
        r#"{"resetsConfig":{"saveMountingReset":true,"resetMountingFeet":true}}"#,
    )
    .unwrap();
    let initial = PersistentSnapshot::from_profiles(
        dangofbt_domain::Revision(0),
        Default::default(),
        settings,
        Default::default(),
        Default::default(),
    );
    let mut core = TrackingCore::with_snapshot(
        SkeletonSolver::new([BoneState::DEFAULT; BONE_COUNT]),
        &initial,
    );
    let mut ring = AdmissionRing::new(64, 8);
    let mut out = Collect::default();
    admit(
        &mut ring,
        0,
        open(ch(Bone::LeftThumbMetacarpal), TransportOrigin::HidV3),
    );
    admit(
        &mut ring,
        0,
        open(ch(Bone::LeftHand), TransportOrigin::HidV3),
    );
    for bone in bones() {
        admit(&mut ring, 0, registered(ch(bone), id(bone), None));
    }
    core.advance(ring.seal(ms(0)), &mut out);
    let overview = core.project_overview();
    let epoch = overview.profile_epoch;
    for bone in bones() {
        let identity = TrackerIdentity::Persistent(id(bone));
        let tracker = overview
            .trackers
            .iter()
            .find(|row| row.identity == identity)
            .unwrap()
            .key;
        let ticket = 2 * bone.index() as u64;
        admit(
            &mut ring,
            1,
            command(
                ticket,
                Command::AssignTracker {
                    tracker,
                    epoch,
                    bone: Some(bone),
                },
            ),
        );
        if fixed(bone) {
            admit(
                &mut ring,
                1,
                command(
                    ticket + 1,
                    Command::ManualMountingAtEpoch {
                        tracker,
                        epoch,
                        mounting: Rotation::from_euler_yxz(0.0, 0.37, 0.0),
                        fixed: true,
                    },
                ),
            );
        }
    }
    core.advance(ring.seal(ms(1)), &mut out);

    let mut reset = |at, rotation, kind| {
        out.effects.clear();
        for bone in bones() {
            admit(
                &mut ring,
                at,
                sample_pose(ch(bone), at, Some(rotation), None),
            );
        }
        admit(&mut ring, at, command(at, Command::Reset(kind)));
        core.advance(ring.seal(ms(at)), &mut out);
        let mut reply = None;
        let mut saved = None;
        for effect in out.effects.drain(..) {
            match effect {
                EngineEffect::CommandReply { result, .. } => reply = Some(result),
                EngineEffect::ScheduleSave { snapshot, .. } => saved = Some(snapshot),
                _ => {}
            }
        }
        (reply.unwrap(), saved)
    };
    let changed = |a: [f32; 4], b: [f32; 4]| {
        a.into_iter().zip(b).map(|(x, y)| x * y).sum::<f32>().abs() < 0.9999
    };
    let (reply, full) = reset(
        200,
        Rotation::from_euler_yxz(0.2, 0.3, 0.0),
        ResetKind::Full,
    );
    reply.unwrap();
    let full = full.unwrap();
    let (reply, yaw) = reset(210, Rotation::from_euler_yxz(0.2, 0.9, 0.0), ResetKind::Yaw);
    reply.unwrap();
    let mut previous = yaw.unwrap();
    for bone in bones() {
        let before = full.devices().tracker(&id(bone)).unwrap();
        let after = previous.devices().tracker(&id(bone)).unwrap();
        assert_eq!(before.body_part, Some(bone));
        assert_eq!(before.mounting_fixed, fixed(bone), "{bone:?}");
        assert!(
            changed(before.full_reset_attitude.unwrap(), [0.0, 0.0, 0.0, 1.0]),
            "{bone:?}"
        );
        assert_eq!(
            after.full_reset_attitude, before.full_reset_attitude,
            "{bone:?}"
        );
        assert!(
            changed(
                after.heading_correction.unwrap(),
                before.heading_correction.unwrap()
            ),
            "{bone:?}"
        );
    }

    for (at, roll, parts, selected) in [
        (220, 0.3, None, BODY.as_slice()),
        (230, -0.4, Some(FINGERS.as_slice()), FINGERS.as_slice()),
        (240, 0.6, Some(TOES.as_slice()), TOES.as_slice()),
        (250, -0.7, None, BODY.as_slice()),
    ] {
        let (reply, saved) = reset(
            at,
            Rotation::from_euler_yxz(0.7, 0.9, roll),
            ResetKind::MountingPose {
                parts: parts.map(Box::from),
            },
        );
        reply.unwrap();
        let saved = saved.unwrap();
        for bone in bones() {
            let before = previous.devices().tracker(&id(bone)).unwrap();
            let after = saved.devices().tracker(&id(bone)).unwrap();
            if selected.contains(&bone) && !fixed(bone) {
                let alignment = after.mounting_reset_orientation.unwrap();
                assert!(
                    changed(
                        alignment,
                        before
                            .mounting_reset_orientation
                            .unwrap_or(before.mounting_orientation)
                    ),
                    "at {at}: {bone:?}"
                );
            } else {
                assert_eq!(after, before, "at {at}: {bone:?}");
            }
        }
        previous = saved;
    }

    for (at, bone) in [
        (260, Bone::RightRingIntermediate),
        (270, Bone::LeftLittleToe),
        (280, Bone::LeftThumbProximal),
        (290, Bone::RightLittleToe),
    ] {
        let (reply, saved) = reset(
            at,
            Rotation::from_euler_yxz(0.4, 0.9, -0.2),
            ResetKind::MountingPose {
                parts: Some(Box::new([bone])),
            },
        );
        assert!(
            matches!(reply, Err(CommandError::Precondition("no active trackers"))),
            "{bone:?}"
        );
        assert!(saved.is_none());
    }

    for (at, parts) in [(120_200, FINGERS.as_slice()), (120_210, TOES.as_slice())] {
        let (reply, saved) = reset(
            at,
            Rotation::from_euler_yxz(0.4, 0.9, -0.2),
            ResetKind::MountingPose {
                parts: Some(Box::from(parts)),
            },
        );
        assert!(matches!(
            reply,
            Err(CommandError::Precondition("full reset required"))
        ));
        assert!(saved.is_none());
    }

    let (reply, _) = reset(120_220, Rotation::IDENTITY, ResetKind::Full);
    reply.unwrap();
    admit(&mut ring, 120_221, close(ch(Bone::LeftThumbMetacarpal)));
    for (at, parts) in [(120_222, FINGERS.as_slice()), (120_223, TOES.as_slice())] {
        out.effects.clear();
        admit(
            &mut ring,
            at,
            command(
                at,
                Command::Reset(ResetKind::MountingPose {
                    parts: Some(Box::from(parts)),
                }),
            ),
        );
        core.advance(ring.seal(ms(at)), &mut out);
        assert!(
            out.effects.iter().any(|effect| matches!(
                effect,
                EngineEffect::CommandReply {
                    result: Err(CommandError::Precondition("no active trackers")),
                    ..
                }
            )),
            "{parts:?}"
        );
    }
}

#[test]
fn fixed_foot_keeps_manual_mounting_across_mixed_resets() {
    use crate::StepEvent;
    use dangofbt_solver::ResetLifecycle;
    use dangofbt_state::{ChecklistStep, MountingMethod, PersistentSnapshot};

    let settings = SettingsProfile::from_json(
        r#"{"driverConfig":{"keepOutputOnExit":true},"resetsConfig":{"mountingMethod":"POSE","resetMountingFeet":false}}"#,
    ).unwrap();
    let initial = PersistentSnapshot::from_profiles(
        dangofbt_domain::Revision(0),
        Default::default(),
        settings,
        Default::default(),
        Default::default(),
    );
    let mut core = TrackingCore::with_snapshot(
        SkeletonSolver::new([BoneState::DEFAULT; BONE_COUNT]),
        &initial,
    );
    let mut ring = AdmissionRing::new(32, 8);
    let mut out = Collect::default();
    let head = channel(1, 0);
    let chest = channel(2, 0);
    let foot = channel(3, 0);
    let chest_id = HardwareTrackerId::HidRadioV3 {
        hardware_id: [21; 8],
    };
    let foot_id = HardwareTrackerId::HidRadioV3 {
        hardware_id: [22; 8],
    };
    for event in [
        open(head, TransportOrigin::Driver),
        registered(
            head,
            HardwareTrackerId::Driver {
                hardware_id: "head".into(),
            },
            Some(Bone::Head),
        ),
        open(chest, TransportOrigin::HidV3),
        registered(chest, chest_id.clone(), None),
        open(foot, TransportOrigin::HidV3),
        registered(foot, foot_id.clone(), None),
    ] {
        admit(&mut ring, 0, event);
    }
    core.advance(ring.seal(ms(0)), &mut out);
    let overview = core.project_overview();
    let key = |id| {
        let identity = TrackerIdentity::Persistent(id);
        overview
            .trackers
            .iter()
            .find(|row| row.identity == identity)
            .unwrap()
            .key
    };
    let chest_key = key(chest_id.clone());
    let foot_key = key(foot_id.clone());
    let epoch = overview.profile_epoch;
    let manual = |tracker, fixed| Command::ManualMountingAtEpoch {
        tracker,
        epoch,
        fixed,
        mounting: Rotation::from_euler_yxz(0.0, 37.0_f32.to_radians(), 0.0),
    };
    for event in [
        command(
            1,
            Command::AssignTracker {
                tracker: chest_key,
                epoch,
                bone: Some(Bone::UpperChest),
            },
        ),
        command(
            2,
            Command::AssignTracker {
                tracker: foot_key,
                epoch,
                bone: Some(Bone::LeftFoot),
            },
        ),
        sample_pose(
            head,
            1,
            Some(Rotation::IDENTITY),
            Some(dangofbt_domain::Point::new(0.0, 1.7, 0.0)),
        ),
        sample(chest, 1, 0.0),
        sample(foot, 1, 0.0),
        command(3, Command::Reset(ResetKind::Full)),
        command(4, manual(foot_key, true)),
    ] {
        admit(&mut ring, 1, event);
    }
    core.advance(ring.seal(ms(1)), &mut out);
    let checklist = core.checklist_snapshot();
    assert_eq!(
        checklist.enabled_bits & ChecklistStep::FeetMountingCalibration.bit(),
        0
    );
    assert_ne!(
        checklist.enabled_bits & ChecklistStep::MountingCalibration.bit(),
        0
    );
    assert!(!core.calibration_status().step_mounting_needs_full);

    admit(
        &mut ring,
        2,
        command(5, Command::Reset(ResetKind::MountingStep)),
    );
    core.advance(ring.seal(ms(2)), &mut out);
    assert_eq!(
        core.calibration_status().step_mounting_lifecycle,
        ResetLifecycle::Running
    );
    assert_eq!(
        core.calibration_status().step_progress.bones[Bone::LeftFoot.index()],
        None
    );
    admit(&mut ring, 3, sample(foot, 3, 0.2));
    admit(&mut ring, 3, sample(chest, 3, 0.2));
    admit(&mut ring, 3, command(6, manual(chest_key, true)));
    admit(&mut ring, 3, sample(chest, 3, 0.3));
    core.advance(ring.seal(ms(3)), &mut out);
    let recording = core.take_step_recording().unwrap();
    assert_eq!(recording.selected, [Bone::UpperChest]);
    assert_eq!(
        recording
            .events
            .iter()
            .filter(|e| matches!(e, StepEvent::Raw(_, Bone::UpperChest, _)))
            .count(),
        1
    );
    assert!(
        !recording
            .events
            .iter()
            .any(|e| matches!(e, StepEvent::Raw(_, Bone::LeftFoot, _)))
    );
    assert_eq!(
        core.calibration_status().step_mounting_lifecycle,
        ResetLifecycle::Canceled
    );
    assert!(!core.calibration_status().step_has_trackers);

    admit(&mut ring, 4, command(7, manual(chest_key, false)));
    core.advance(ring.seal(ms(4)), &mut out);
    assert!(core.calibration_status().step_has_trackers);
    assert!(core.calibration_status().step_mounting_needs_full);
    admit(&mut ring, 5, command(8, Command::Reset(ResetKind::Full)));
    core.advance(ring.seal(ms(5)), &mut out);
    let before = core.export_session_handoff(5).unwrap();
    let foot_id = foot_id.to_string();
    let chest_id = chest_id.to_string();
    assert_eq!(
        before.trackers[&foot_id].mounting_method,
        Some(MountingMethod::Manual)
    );
    admit(&mut ring, 6, sample(foot, 6, 0.9));
    admit(&mut ring, 6, command(9, Command::Reset(ResetKind::Yaw)));
    core.advance(ring.seal(ms(6)), &mut out);
    let yaw = core.export_session_handoff(6).unwrap();
    assert_ne!(
        yaw.trackers[&foot_id].heading_correction,
        before.trackers[&foot_id].heading_correction
    );

    admit(
        &mut ring,
        7,
        command(10, Command::Reset(ResetKind::MountingPose { parts: None })),
    );
    admit(
        &mut ring,
        7,
        command(
            11,
            Command::Reset(ResetKind::MountingPose {
                parts: Some(Box::new([Bone::LeftFoot])),
            }),
        ),
    );
    core.advance(ring.seal(ms(7)), &mut out);
    let pose = core.export_session_handoff(7).unwrap();
    assert_eq!(
        pose.trackers[&chest_id].mounting_method,
        Some(MountingMethod::Pose)
    );
    assert_eq!(pose.trackers[&foot_id], yaw.trackers[&foot_id]);

    admit(
        &mut ring,
        8,
        command(12, Command::Reset(ResetKind::ClearMounting)),
    );
    core.advance(ring.seal(ms(8)), &mut out);
    let cleared = core.export_session_handoff(8).unwrap();
    assert_eq!(cleared.trackers[&foot_id], yaw.trackers[&foot_id]);
    assert!(!cleared.trackers.contains_key(&chest_id));
    let overview = core.project_overview();
    let foot = overview
        .trackers
        .iter()
        .find(|row| row.key == foot_key)
        .unwrap();
    assert!(foot.mounting_fixed);
    assert!((foot.mounting_yaw_deg().unwrap() - 37.0).abs() < 0.001);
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
                position: Some(dangofbt_domain::Point::new(0.0, 1.65, 0.0)),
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
        Rotation<dangofbt_domain::SensorSpace, dangofbt_domain::BoneSpace>,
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
            Some(dangofbt_domain::Point::new(0.0, 1.6, 0.0)),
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
            Some(dangofbt_domain::Point::new(0.0, 1.6, 0.0)),
        ),
    );
    admit(&mut ring, 10, command(3, Command::Reset(ResetKind::Full)));
    core.advance(ring.seal(ms(10)), &mut out);
    core.advance(ring.seal(ms(3100)), &mut out);
    let chest_rot = out.poses.last().unwrap().bones[Bone::UpperChest.index()].geometric_orientation;
    let chest_up = chest_rot.rotate_vector(dangofbt_domain::Vector::Y);
    assert!(
        chest_up.0[1] > 0.99,
        "reassigned reference tracker should have attitude calibrated by full reset, got up={chest_up:?}"
    );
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
fn save_mounting_reset_persists_per_tracker_id_across_restart() {
    let settings =
        SettingsProfile::from_json(r#"{"resetsConfig":{"saveMountingReset":true}}"#).unwrap();
    let initial = dangofbt_state::PersistentSnapshot::from_profiles(
        dangofbt_domain::Revision(1),
        dangofbt_state::GlobalConfig::default(),
        settings,
        dangofbt_state::UserProfile::default(),
        dangofbt_state::DevicesConfig::default(),
    );
    let mut core = TrackingCore::with_snapshot(
        SkeletonSolver::new([BoneState::DEFAULT; BONE_COUNT]),
        &initial,
    );
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(32, 4);

    let ch_head = channel(1, 0);
    let ch_hip = channel(2, 0);
    let hip_id = HardwareTrackerId::HidRadio {
        wireless_addr: [0x11, 0x22, 0x33, 0x44, 0x55, 0x66],
    };
    admit(&mut ring, 0, open(ch_head, TransportOrigin::Driver));
    admit(&mut ring, 0, open(ch_hip, TransportOrigin::HidLegacy));
    admit(
        &mut ring,
        0,
        registered(
            ch_head,
            HardwareTrackerId::Driver {
                hardware_id: "hmd".into(),
            },
            Some(Bone::Head),
        ),
    );
    admit(&mut ring, 0, registered(ch_hip, hip_id.clone(), None));
    core.advance(ring.seal(ms(0)), &mut out);

    let overview = core.project_overview();
    let epoch = overview.profile_epoch;
    let hip_key = overview
        .trackers
        .iter()
        .find(|row| row.identity == TrackerIdentity::Persistent(hip_id.clone()))
        .unwrap()
        .key;
    admit(
        &mut ring,
        10,
        command(
            1,
            Command::AssignTracker {
                tracker: hip_key,
                bone: Some(Bone::Hip),
                epoch,
            },
        ),
    );
    core.advance(ring.seal(ms(10)), &mut out);

    let raw_sample = |ch, at_ms, q: [f32; 4], pos: Option<[f32; 3]>| {
        WorldInput::Ingress(IngressEvent::Sample {
            channel: ch,
            sample: RawSample {
                captured_at: CaptureTime(ms(at_ms)),
                pose_time: PoseTime(ms(at_ms)),
                rotation: Some(RawRotation::from_wire_xyzw(q)),
                position: pos.map(|[x, y, z]| dangofbt_domain::Point::new(x, y, z)),
                accel_mps2: None,
                mag_ut: None,
            },
        })
    };

    // Standing pose + Full reset, then tilted forward pose + MountingPose reset.
    let hip_standing =
        Rotation::<WorldSpace, WorldSpace>::from_axis_angle(Vector::Y, std::f32::consts::FRAC_PI_4);
    admit(
        &mut ring,
        20,
        raw_sample(ch_head, 20, [0.0, 0.0, 0.0, 1.0], Some([0.0, 1.7, 0.0])),
    );
    admit(
        &mut ring,
        20,
        raw_sample(ch_hip, 20, hip_standing.xyzw(), None),
    );
    admit(&mut ring, 20, command(2, Command::Reset(ResetKind::Full)));
    core.advance(ring.seal(ms(20)), &mut out);

    // Pitch forward around tracker-local axis to produce a non-identity mounting alignment.
    let hip_ski =
        hip_standing * Rotation::<WorldSpace, WorldSpace>::from_axis_angle(Vector::X, 0.55);
    admit(&mut ring, 40, raw_sample(ch_hip, 40, hip_ski.xyzw(), None));
    admit(
        &mut ring,
        40,
        command(3, Command::Reset(ResetKind::MountingPose { parts: None })),
    );
    core.advance(ring.seal(ms(40)), &mut out);

    let saved_snapshot = out
        .effects
        .iter()
        .rev()
        .find_map(|effect| match effect {
            EngineEffect::ScheduleSave { snapshot, .. } => Some(snapshot.clone()),
            _ => None,
        })
        .expect("mounting reset should emit ScheduleSave when saveMountingReset is enabled");
    let saved_rot = saved_snapshot
        .devices()
        .tracker(&hip_id)
        .and_then(|cfg| cfg.mounting_reset_orientation)
        .expect("mounting_reset_orientation should be persisted when saveMountingReset is enabled");
    let saved_att = saved_snapshot
        .devices()
        .tracker(&hip_id)
        .and_then(|cfg| cfg.full_reset_attitude)
        .expect("full_reset_attitude should be persisted when saveMountingReset is enabled");
    let saved_heading = saved_snapshot
        .devices()
        .tracker(&hip_id)
        .and_then(|cfg| cfg.heading_correction)
        .expect("heading_correction should be persisted when saveMountingReset is enabled");

    // Verify JSON round-trip preserves fullResetAttitude and headingCorrection.
    let round_tripped_devices =
        dangofbt_state::DevicesConfig::from_json(&saved_snapshot.devices().to_json().unwrap())
            .unwrap();
    let rt_cfg = round_tripped_devices.tracker(&hip_id).unwrap();
    assert_eq!(rt_cfg.full_reset_attitude, Some(saved_att));
    assert_eq!(rt_cfg.heading_correction, Some(saved_heading));
    let restart_snapshot = dangofbt_state::PersistentSnapshot::from_profiles(
        dangofbt_domain::Revision(10),
        saved_snapshot.global().clone(),
        saved_snapshot.settings().clone(),
        saved_snapshot.user().clone(),
        round_tripped_devices,
    );

    // Restart with the saved snapshot: same tracker ID restores mounting + full/yaw alignment.
    let mut restarted = TrackingCore::with_snapshot(
        SkeletonSolver::new([BoneState::DEFAULT; BONE_COUNT]),
        &restart_snapshot,
    );
    let mut out2 = Collect::default();
    let mut ring2 = AdmissionRing::new(32, 4);
    let ch_same = channel(3, 0);
    let ch_other = channel(3, 1);
    let ch_head2 = channel(4, 0);
    let other_id = HardwareTrackerId::HidRadio {
        wireless_addr: [0x66, 0x55, 0x44, 0x33, 0x22, 0x11],
    };
    admit(&mut ring2, 0, open(ch_head2, TransportOrigin::Driver));
    admit(&mut ring2, 0, open(ch_same, TransportOrigin::HidLegacy));
    admit(
        &mut ring2,
        0,
        registered(
            ch_head2,
            HardwareTrackerId::Driver {
                hardware_id: "hmd".into(),
            },
            Some(Bone::Head),
        ),
    );
    admit(&mut ring2, 0, registered(ch_same, hip_id.clone(), None));
    admit(&mut ring2, 0, registered(ch_other, other_id.clone(), None));
    // Feed the same tilted sample to both trackers; only `hip_id` has the restored calibration.
    admit(
        &mut ring2,
        10,
        raw_sample(ch_head2, 10, [0.0, 0.0, 0.0, 1.0], Some([0.0, 1.7, 0.0])),
    );
    admit(
        &mut ring2,
        10,
        raw_sample(ch_same, 10, hip_ski.xyzw(), None),
    );
    admit(
        &mut ring2,
        10,
        raw_sample(ch_other, 10, hip_ski.xyzw(), None),
    );
    restarted.advance(ring2.seal(ms(10)), &mut out2);

    let restarted_overview = restarted.project_overview();
    let same_row = restarted_overview
        .trackers
        .iter()
        .find(|row| row.identity == TrackerIdentity::Persistent(hip_id.clone()))
        .unwrap();
    let other_row = restarted_overview
        .trackers
        .iter()
        .find(|row| row.identity == TrackerIdentity::Persistent(other_id.clone()))
        .unwrap();
    assert_eq!(same_row.assigned_bone, Some(Bone::Hip));
    assert_eq!(other_row.assigned_bone, None);
    let before_restart = core.project_overview();
    let hip = before_restart
        .trackers
        .iter()
        .find(|row| row.key == hip_key)
        .unwrap();
    assert!((same_row.mounting_yaw_deg().unwrap() - hip.mounting_yaw_deg().unwrap()).abs() < 0.001);
    assert_eq!(other_row.mounting_yaw_deg(), None);
    assert_ne!(saved_rot, [0.0, 0.0, 0.0, 1.0]);
    assert_ne!(
        same_row.rotation_deg, other_row.rotation_deg,
        "restored calibration should distinguish same tracker ID from a new tracker ID"
    );

    // Regression test for RC1: restored full reset must clear FullReset checklist warning
    // instead of being clobbered by finalize_tracker_registration -> sync_status.
    let checklist = restarted.checklist_snapshot();
    assert_eq!(
        checklist.pending_bits & dangofbt_state::ChecklistStep::FullReset.bit(),
        0,
        "FullReset checklist step should be clear after restoring saved calibration"
    );
    assert!(
        !checklist.affected_trackers.iter().any(|(step, keys)| *step
            == dangofbt_state::ChecklistStep::FullReset
            && keys.contains(&same_row.key)),
        "restored tracker must not be flagged with FullReset warning"
    );

    // Yaw reset succeeds immediately after restart without requiring a Full reset.
    admit(&mut ring2, 20, command(10, Command::Reset(ResetKind::Yaw)));
    // Mounting calibration still requires a fresh Full reset.
    admit(
        &mut ring2,
        20,
        command(11, Command::Reset(ResetKind::MountingPose { parts: None })),
    );
    restarted.advance(ring2.seal(ms(20)), &mut out2);

    let yaw_reply = out2.effects.iter().find_map(|effect| match effect {
        EngineEffect::CommandReply { ticket_id, result } if ticket_id.get() == 10 => Some(result),
        _ => None,
    });
    assert!(
        matches!(yaw_reply, Some(Ok(_))),
        "Yaw reset should succeed immediately after restart when full_reset_attitude was restored: {yaw_reply:?}"
    );
    let mount_reply = out2.effects.iter().find_map(|effect| match effect {
        EngineEffect::CommandReply { ticket_id, result } if ticket_id.get() == 11 => Some(result),
        _ => None,
    });
    assert!(
        matches!(
            mount_reply,
            Some(Err(CommandError::Precondition("full reset required")))
        ),
        "MountingPose should still require a fresh Full reset after restart: {mount_reply:?}"
    );
}

#[test]
fn smoothed_yaw_reset_persists_target_heading_correction() {
    let settings = SettingsProfile::from_json(
        r#"{"resetsConfig":{"saveMountingReset":true,"yawResetSmoothTime":0.5}}"#,
    )
    .unwrap();
    let initial = dangofbt_state::PersistentSnapshot::from_profiles(
        dangofbt_domain::Revision(0),
        Default::default(),
        settings,
        Default::default(),
        Default::default(),
    );
    let mut core = TrackingCore::with_snapshot(
        SkeletonSolver::new([BoneState::DEFAULT; BONE_COUNT]),
        &initial,
    );
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(32, 4);
    let ch_head = channel(1, 0);
    let ch_hip = channel(2, 0);
    let hip_id = HardwareTrackerId::HidRadio {
        wireless_addr: [0x21, 0x22, 0x23, 0x24, 0x25, 0x26],
    };

    admit(&mut ring, 0, open(ch_head, TransportOrigin::Driver));
    admit(&mut ring, 0, open(ch_hip, TransportOrigin::HidLegacy));
    admit(
        &mut ring,
        0,
        registered(
            ch_head,
            HardwareTrackerId::Driver {
                hardware_id: "hmd".into(),
            },
            Some(Bone::Head),
        ),
    );
    admit(&mut ring, 0, registered(ch_hip, hip_id.clone(), None));
    core.advance(ring.seal(ms(0)), &mut out);

    let hip_key = core
        .project_overview()
        .trackers
        .iter()
        .find(|row| row.identity == TrackerIdentity::Persistent(hip_id.clone()))
        .unwrap()
        .key;
    let epoch = core.project_overview().profile_epoch;
    admit(
        &mut ring,
        10,
        command(
            1,
            Command::AssignTracker {
                tracker: hip_key,
                epoch,
                bone: Some(Bone::Hip),
            },
        ),
    );
    let raw_sample = |ch, at_ms: u64, q: [f32; 4], pos: Option<[f32; 3]>| {
        WorldInput::Ingress(IngressEvent::Sample {
            channel: ch,
            sample: RawSample {
                captured_at: CaptureTime(ms(at_ms)),
                pose_time: PoseTime(ms(at_ms)),
                rotation: Some(RawRotation::from_wire_xyzw(q)),
                position: pos.map(|[x, y, z]| dangofbt_domain::Point::new(x, y, z)),
                accel_mps2: None,
                mag_ut: None,
            },
        })
    };
    let hip_q =
        Rotation::<WorldSpace, WorldSpace>::from_axis_angle(Vector::Y, std::f32::consts::FRAC_PI_4);
    admit(
        &mut ring,
        20,
        raw_sample(ch_head, 20, [0.0, 0.0, 0.0, 1.0], Some([0.0, 1.7, 0.0])),
    );
    admit(&mut ring, 20, raw_sample(ch_hip, 20, hip_q.xyzw(), None));
    admit(&mut ring, 20, command(2, Command::Reset(ResetKind::Full)));
    core.advance(ring.seal(ms(20)), &mut out);

    let after_full = out
        .effects
        .iter()
        .rev()
        .find_map(|effect| match effect {
            EngineEffect::ScheduleSave { snapshot, .. } => {
                snapshot.devices().tracker(&hip_id)?.heading_correction
            }
            _ => None,
        })
        .expect("Full reset persists heading_correction");
    out.effects.clear();

    // Rotate head yaw by +90 deg and trigger smoothed Yaw reset.
    let head_turned =
        Rotation::<WorldSpace, WorldSpace>::from_axis_angle(Vector::Y, std::f32::consts::FRAC_PI_2);
    admit(
        &mut ring,
        40,
        raw_sample(ch_head, 40, head_turned.xyzw(), Some([0.0, 1.7, 0.0])),
    );
    admit(&mut ring, 40, raw_sample(ch_hip, 40, hip_q.xyzw(), None));
    admit(&mut ring, 40, command(3, Command::Reset(ResetKind::Yaw)));
    core.advance(ring.seal(ms(40)), &mut out);

    let after_yaw = out
        .effects
        .iter()
        .rev()
        .find_map(|effect| match effect {
            EngineEffect::ScheduleSave { snapshot, .. } => {
                snapshot.devices().tracker(&hip_id)?.heading_correction
            }
            _ => None,
        })
        .expect("Smoothed Yaw reset must persist target heading_correction");
    let q_before = Rotation::<WorldSpace, WorldSpace>::try_from_xyzw(after_full).unwrap();
    let q_after = Rotation::<WorldSpace, WorldSpace>::try_from_xyzw(after_yaw).unwrap();
    assert!(
        q_before.angle_between(q_after) > 0.5,
        "persisted heading_correction should reflect smoothed target yaw, not stale pre-reset yaw"
    );
}

#[test]
fn keep_output_on_exit_handoff_restores_hid_calibration_and_invalidates_on_reboot() {
    use dangofbt_domain::{
        TrackerEventSource, TrackerFirmwareEvent, TrackerFirmwareEventKind, TrackerPowerPhase,
        TrackerRestDetail, TrackerRestState,
    };

    // Normal user config: keepOutputOnExit = true, saveMountingReset = false.
    let settings = SettingsProfile::from_json(
        r#"{"driverConfig":{"keepOutputOnExit":true},"resetsConfig":{"saveMountingReset":false,"mountingMethod":"POSE"}}"#,
    )
    .unwrap();
    let initial = dangofbt_state::PersistentSnapshot::from_profiles(
        dangofbt_domain::Revision(0),
        Default::default(),
        settings,
        Default::default(),
        Default::default(),
    );
    let mut core = TrackingCore::with_snapshot(
        SkeletonSolver::new([BoneState::DEFAULT; BONE_COUNT]),
        &initial,
    );
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(64, 8);
    let ch_head = channel(1, 0);
    let ch_hip = channel(2, 0);
    let hip_id = HardwareTrackerId::HidRadio {
        wireless_addr: [0x10, 0x20, 0x30, 0x40, 0x50, 0x60],
    };

    admit(&mut ring, 0, open(ch_head, TransportOrigin::Driver));
    admit(&mut ring, 0, open(ch_hip, TransportOrigin::HidLegacy));
    admit(
        &mut ring,
        0,
        registered(
            ch_head,
            HardwareTrackerId::Driver {
                hardware_id: "hmd".into(),
            },
            Some(Bone::Head),
        ),
    );
    admit(&mut ring, 0, registered(ch_hip, hip_id.clone(), None));
    core.advance(ring.seal(ms(0)), &mut out);

    let hip_key = core
        .project_overview()
        .trackers
        .iter()
        .find(|row| row.identity == TrackerIdentity::Persistent(hip_id.clone()))
        .unwrap()
        .key;
    let epoch = core.project_overview().profile_epoch;
    admit(
        &mut ring,
        10,
        command(
            1,
            Command::AssignTracker {
                tracker: hip_key,
                epoch,
                bone: Some(Bone::Hip),
            },
        ),
    );
    let raw_sample = |ch, at_ms: u64, q: [f32; 4], pos: Option<[f32; 3]>| {
        WorldInput::Ingress(IngressEvent::Sample {
            channel: ch,
            sample: RawSample {
                captured_at: CaptureTime(ms(at_ms)),
                pose_time: PoseTime(ms(at_ms)),
                rotation: Some(RawRotation::from_wire_xyzw(q)),
                position: pos.map(|[x, y, z]| dangofbt_domain::Point::new(x, y, z)),
                accel_mps2: None,
                mag_ut: None,
            },
        })
    };
    let hip_standing =
        Rotation::<WorldSpace, WorldSpace>::from_axis_angle(Vector::Y, std::f32::consts::FRAC_PI_4);
    admit(
        &mut ring,
        20,
        raw_sample(ch_head, 20, [0.0, 0.0, 0.0, 1.0], Some([0.0, 1.7, 0.0])),
    );
    admit(
        &mut ring,
        20,
        raw_sample(ch_hip, 20, hip_standing.xyzw(), None),
    );
    admit(
        &mut ring,
        20,
        WorldInput::Ingress(IngressEvent::TrackerEvent {
            channel: ch_hip,
            captured_at: CaptureTime(ms(20)),
            event: TrackerFirmwareEvent {
                source: TrackerEventSource::Tracker,
                boot_nonce: 0x1122_3344,
                event_seq: 1,
                kind: TrackerFirmwareEventKind::TrackerRest {
                    state: TrackerRestState::NotRest,
                    detail: TrackerRestDetail::Observed,
                },
            },
        }),
    );
    admit(&mut ring, 20, command(2, Command::Reset(ResetKind::Full)));
    core.advance(ring.seal(ms(20)), &mut out);

    let hip_ski =
        hip_standing * Rotation::<WorldSpace, WorldSpace>::from_axis_angle(Vector::X, 0.55);
    admit(&mut ring, 40, raw_sample(ch_hip, 40, hip_ski.xyzw(), None));
    admit(
        &mut ring,
        40,
        command(3, Command::Reset(ResetKind::MountingPose { parts: None })),
    );
    admit(&mut ring, 45, raw_sample(ch_hip, 45, hip_ski.xyzw(), None));
    core.advance(ring.seal(ms(45)), &mut out);

    let pre_restart_rot = core
        .project_overview()
        .trackers
        .iter()
        .find(|row| row.identity == TrackerIdentity::Persistent(hip_id.clone()))
        .unwrap()
        .rotation_deg;
    let saved_snapshot = out
        .effects
        .iter()
        .rev()
        .find_map(|effect| match effect {
            EngineEffect::ScheduleSave { snapshot, .. } => Some(snapshot.clone()),
            _ => None,
        })
        .expect("AssignTracker persisted devices.json");
    assert_eq!(
        saved_snapshot
            .devices()
            .tracker(&hip_id)
            .unwrap()
            .full_reset_attitude,
        None,
        "saveMountingReset=false must not write fullResetAttitude into devices.json"
    );

    // Simulate shutdown ordering where HidReceiver closes its session before solver exits.
    admit(&mut ring, 50, close(ch_hip));
    core.advance(ring.seal(ms(50)), &mut out);

    let handoff = core
        .export_session_handoff(1_700_000_000_000)
        .expect("handoff must survive SessionClosed during shutdown when keepOutputOnExit=true");
    assert!(handoff.is_fresh(1_700_000_100_000));
    assert!(!handoff.is_fresh(1_700_000_300_001));
    let handoff_rt = crate::SessionHandoff::from_json(&handoff.to_json()).unwrap();

    let ch_head2 = channel(3, 0);
    let ch_hip2 = channel(4, 0);
    let restart = |handoff: Option<crate::SessionHandoff>, connected_at: u64| {
        let mut restarted = TrackingCore::with_snapshot(
            SkeletonSolver::new([BoneState::DEFAULT; BONE_COUNT]),
            &saved_snapshot,
        );
        if let Some(handoff) = handoff {
            restarted.install_pending_handoff(handoff, ms(0));
        }
        let mut out2 = Collect::default();
        let mut ring2 = AdmissionRing::new(64, 8);
        admit(&mut ring2, 0, open(ch_head2, TransportOrigin::Driver));
        admit(
            &mut ring2,
            0,
            registered(
                ch_head2,
                HardwareTrackerId::Driver {
                    hardware_id: "hmd".into(),
                },
                Some(Bone::Head),
            ),
        );
        admit(
            &mut ring2,
            connected_at,
            open(ch_hip2, TransportOrigin::HidLegacy),
        );
        admit(
            &mut ring2,
            connected_at,
            registered(ch_hip2, hip_id.clone(), None),
        );
        let sampled_at = connected_at + 10;
        admit(
            &mut ring2,
            sampled_at,
            raw_sample(
                ch_head2,
                sampled_at,
                [0.0, 0.0, 0.0, 1.0],
                Some([0.0, 1.7, 0.0]),
            ),
        );
        admit(
            &mut ring2,
            sampled_at,
            raw_sample(ch_hip2, sampled_at, hip_ski.xyzw(), None),
        );
        restarted.advance(ring2.seal(ms(sampled_at)), &mut out2);
        (restarted, out2, ring2)
    };
    let hip_rotation = |core: &TrackingCore| {
        core.project_overview()
            .trackers
            .iter()
            .find(|row| row.identity == TrackerIdentity::Persistent(hip_id.clone()))
            .unwrap()
            .rotation_deg
    };
    let startup_event = |at_ms, seq, kind| {
        WorldInput::Ingress(IngressEvent::TrackerEvent {
            channel: ch_hip2,
            captured_at: CaptureTime(ms(at_ms)),
            event: TrackerFirmwareEvent {
                source: TrackerEventSource::Tracker,
                boot_nonce: 0xCAFE_BABE,
                event_seq: seq,
                kind,
            },
        })
    };
    let rest_kind = TrackerFirmwareEventKind::TrackerRest {
        state: TrackerRestState::Rest,
        detail: TrackerRestDetail::Observed,
    };
    let full_reset = dangofbt_state::ChecklistStep::FullReset.bit();
    let (without_handoff, _, _) = restart(None, 24_000);
    let uncalibrated_rotation = hip_rotation(&without_handoff);
    assert_ne!(uncalibrated_rotation, pre_restart_rot);

    for (first_kind, wake_delay) in [
        (
            TrackerFirmwareEventKind::Power(TrackerPowerPhase::Wake),
            None,
        ),
        (rest_kind, Some(2_700)),
        (rest_kind, None),
        (
            TrackerFirmwareEventKind::Power(TrackerPowerPhase::Boot),
            None,
        ),
        (
            TrackerFirmwareEventKind::Power(TrackerPowerPhase::WatchdogReset),
            None,
        ),
    ] {
        let (mut startup, mut startup_out, mut startup_ring) =
            restart(Some(handoff_rt.clone()), 24_000);
        assert_eq!(hip_rotation(&startup), pre_restart_rot);
        admit(
            &mut startup_ring,
            24_020,
            startup_event(24_020, 1, first_kind),
        );
        startup.advance(startup_ring.seal(ms(24_020)), &mut startup_out);
        let mut resolved_at = 24_020;
        if first_kind == rest_kind {
            assert_eq!(startup.checklist_snapshot().pending_bits & full_reset, 0);
            assert!(startup.export_session_handoff(1_700_000_024_020).is_none());
            admit(
                &mut startup_ring,
                25_020,
                startup_event(25_020, 2, rest_kind),
            );
            startup.advance(startup_ring.seal(ms(25_020)), &mut startup_out);
            assert_eq!(startup.checklist_snapshot().pending_bits & full_reset, 0);
            if let Some(delay) = wake_delay {
                resolved_at = 24_020 + delay;
                admit(
                    &mut startup_ring,
                    resolved_at,
                    startup_event(
                        resolved_at,
                        3,
                        TrackerFirmwareEventKind::Power(TrackerPowerPhase::Wake),
                    ),
                );
            } else {
                resolved_at = 29_021;
            }
            startup.advance(startup_ring.seal(ms(resolved_at)), &mut startup_out);
        }
        let preserved = first_kind == TrackerFirmwareEventKind::Power(TrackerPowerPhase::Wake)
            || wake_delay.is_some();
        assert_eq!(
            startup.checklist_snapshot().pending_bits & full_reset == 0,
            preserved,
            "{first_kind:?}, wake_delay={wake_delay:?}"
        );
        let sampled_at = resolved_at + 10;
        admit(
            &mut startup_ring,
            sampled_at,
            raw_sample(ch_hip2, sampled_at, hip_ski.xyzw(), None),
        );
        startup.advance(startup_ring.seal(ms(sampled_at)), &mut startup_out);
        assert_eq!(
            hip_rotation(&startup),
            if preserved {
                pre_restart_rot
            } else {
                uncalibrated_rotation
            },
            "{first_kind:?}, wake_delay={wake_delay:?}"
        );
        if !preserved {
            assert!(startup.export_session_handoff(1_700_000_030_000).is_none());
            continue;
        }
        let confirmed = startup.export_session_handoff(1_700_000_029_000).unwrap();
        assert_eq!(
            confirmed
                .trackers
                .get(&hip_id.to_string())
                .and_then(|entry| entry.last_boot_nonce),
            Some(0xCAFE_BABE)
        );
        let yaw_at = sampled_at + 10;
        admit(
            &mut startup_ring,
            yaw_at,
            startup_event(yaw_at, 4, rest_kind),
        );
        admit(
            &mut startup_ring,
            yaw_at,
            raw_sample(
                ch_head2,
                yaw_at,
                [0.0, 0.0, 0.0, 1.0],
                Some([0.0, 1.7, 0.0]),
            ),
        );
        admit(
            &mut startup_ring,
            yaw_at,
            command(100, Command::Reset(ResetKind::Yaw)),
        );
        startup.advance(startup_ring.seal(ms(yaw_at)), &mut startup_out);
        assert_eq!(startup.checklist_snapshot().pending_bits & full_reset, 0);
        assert!(startup_out.effects.iter().any(|effect| matches!(
            effect,
            EngineEffect::CommandReply { ticket_id, result: Ok(_) } if ticket_id.get() == 100
        )));
        let exported = startup
            .export_session_handoff(1_700_000_030_000)
            .expect("confirmed startup WOM wake must remain exportable after later events and yaw");
        let entry = exported.trackers.get(&hip_id.to_string()).unwrap();
        let original = handoff_rt.trackers.get(&hip_id.to_string()).unwrap();
        assert_eq!(entry.last_boot_nonce, Some(0xCAFE_BABE));
        assert_eq!(entry.attitude_alignment, original.attitude_alignment);
        assert_eq!(entry.heading_alignment, original.heading_alignment);
    }

    // Restart within TTL with saveMountingReset=false and keepOutputOnExit=true.
    let (mut restarted, mut out2, mut ring2) = restart(Some(handoff_rt), 0);

    let same_row = restarted
        .project_overview()
        .trackers
        .iter()
        .find(|row| row.identity == TrackerIdentity::Persistent(hip_id.clone()))
        .unwrap()
        .clone();
    assert_eq!(same_row.assigned_bone, Some(Bone::Hip));
    assert_eq!(same_row.rotation_deg, pre_restart_rot);

    let checklist = restarted.checklist_snapshot();
    assert_eq!(
        checklist.pending_bits & dangofbt_state::ChecklistStep::FullReset.bit(),
        0,
        "HID tracker restored from keepOutputOnExit handoff must not show FullReset warning"
    );
    assert!(
        !checklist.affected_trackers.iter().any(|(step, keys)| *step
            == dangofbt_state::ChecklistStep::FullReset
            && keys.contains(&same_row.key)),
        "restored HID tracker must not be highlighted in FullReset affected_trackers"
    );

    // Immediate Yaw reset works after handoff restore.
    admit(&mut ring2, 20, command(10, Command::Reset(ResetKind::Yaw)));
    // Same boot_nonce keeps restored full reset valid.
    admit(
        &mut ring2,
        20,
        WorldInput::Ingress(IngressEvent::TrackerEvent {
            channel: ch_hip2,
            captured_at: CaptureTime(ms(20)),
            event: TrackerFirmwareEvent {
                source: TrackerEventSource::Tracker,
                boot_nonce: 0x1122_3344,
                event_seq: 2,
                kind: TrackerFirmwareEventKind::TrackerRest {
                    state: TrackerRestState::Rest,
                    detail: TrackerRestDetail::Observed,
                },
            },
        }),
    );
    restarted.advance(ring2.seal(ms(20)), &mut out2);
    let yaw_reply = out2.effects.iter().find_map(|effect| match effect {
        EngineEffect::CommandReply { ticket_id, result } if ticket_id.get() == 10 => Some(result),
        _ => None,
    });
    assert!(matches!(yaw_reply, Some(Ok(_))));
    assert_eq!(
        restarted.checklist_snapshot().pending_bits
            & dangofbt_state::ChecklistStep::FullReset.bit(),
        0
    );

    // Different boot_nonce (tracker rebooted across restart) invalidates restored full reset!
    admit(
        &mut ring2,
        30,
        WorldInput::Ingress(IngressEvent::TrackerEvent {
            channel: ch_hip2,
            captured_at: CaptureTime(ms(30)),
            event: TrackerFirmwareEvent {
                source: TrackerEventSource::Tracker,
                boot_nonce: 0x9988_7766,
                event_seq: 1,
                kind: TrackerFirmwareEventKind::TrackerRest {
                    state: TrackerRestState::NotRest,
                    detail: TrackerRestDetail::Observed,
                },
            },
        }),
    );
    restarted.advance(ring2.seal(ms(30)), &mut out2);
    let after_reboot = restarted.checklist_snapshot();
    assert_ne!(
        after_reboot.pending_bits & dangofbt_state::ChecklistStep::FullReset.bit(),
        0,
        "boot_nonce mismatch must invalidate restored full reset"
    );
    assert!(
        after_reboot
            .affected_trackers
            .iter()
            .any(
                |(step, keys)| *step == dangofbt_state::ChecklistStep::FullReset
                    && keys.contains(&same_row.key)
            )
    );

    // Power Boot / WatchdogReset after a fresh Full Reset also re-flags FullReset and clears export.
    admit(&mut ring2, 40, command(11, Command::Reset(ResetKind::Full)));
    restarted.advance(ring2.seal(ms(40)), &mut out2);
    assert!(
        restarted
            .export_session_handoff(1_700_000_001_000)
            .is_some()
    );

    admit(
        &mut ring2,
        50,
        WorldInput::Ingress(IngressEvent::TrackerEvent {
            channel: ch_hip2,
            captured_at: CaptureTime(ms(50)),
            event: TrackerFirmwareEvent {
                source: TrackerEventSource::Tracker,
                boot_nonce: 0xAABB_CCDD,
                event_seq: 1,
                kind: TrackerFirmwareEventKind::Power(TrackerPowerPhase::WatchdogReset),
            },
        }),
    );
    restarted.advance(ring2.seal(ms(50)), &mut out2);
    assert_ne!(
        restarted.checklist_snapshot().pending_bits
            & dangofbt_state::ChecklistStep::FullReset.bit(),
        0
    );
    assert!(
        restarted
            .export_session_handoff(1_700_000_002_000)
            .is_none()
    );

    // Mid-session Disconnected -> Ok reconnect still requires full reset.
    admit(&mut ring2, 60, command(12, Command::Reset(ResetKind::Full)));
    restarted.advance(ring2.seal(ms(60)), &mut out2);
    assert_eq!(
        restarted.checklist_snapshot().pending_bits
            & dangofbt_state::ChecklistStep::FullReset.bit(),
        0
    );
    admit(&mut ring2, 70, close(ch_hip2));
    restarted.advance(ring2.seal(ms(70)), &mut out2);
    let ch_hip3 = channel(5, 0);
    admit(&mut ring2, 80, open(ch_hip3, TransportOrigin::HidLegacy));
    admit(&mut ring2, 80, registered(ch_hip3, hip_id, None));
    restarted.advance(ring2.seal(ms(80)), &mut out2);
    assert_ne!(
        restarted.checklist_snapshot().pending_bits
            & dangofbt_state::ChecklistStep::FullReset.bit(),
        0,
        "mid-session Disconnected -> Ok reconnect must still require a full reset"
    );
}

#[test]
fn keep_output_on_exit_disabled_ignores_pending_handoff() {
    let settings = SettingsProfile::from_json(
        r#"{"driverConfig":{"keepOutputOnExit":false},"resetsConfig":{"saveMountingReset":false}}"#,
    )
    .unwrap();
    let hip_id = HardwareTrackerId::HidRadio {
        wireless_addr: [0x31, 0x32, 0x33, 0x34, 0x35, 0x36],
    };
    let mut devices = dangofbt_state::DevicesConfig::default();
    devices.set_assignment(&hip_id, Some(Bone::Hip));
    let snapshot = dangofbt_state::PersistentSnapshot::from_profiles(
        dangofbt_domain::Revision(1),
        Default::default(),
        settings,
        Default::default(),
        devices,
    );
    let mut trackers = std::collections::BTreeMap::new();
    trackers.insert(
        hip_id.to_string(),
        crate::SessionHandoffTracker {
            body_part: Bone::Hip,
            attitude_alignment: [0.0, 0.0, 0.0, 1.0],
            heading_correction: [0.0, 0.0, 0.0, 1.0],
            heading_alignment: Some([0.0, 0.0, 0.0, 1.0]),
            mounting_method: Some(dangofbt_state::MountingMethod::Pose),
            joint_axes: Default::default(),
            last_boot_nonce: None,
        },
    );
    let handoff = crate::SessionHandoff {
        version: crate::SESSION_HANDOFF_VERSION,
        saved_at_unix_ms: 1_700_000_000_000,
        floor_level_m: None,
        floor_eye_height_m: None,
        trackers,
    };

    let mut core = TrackingCore::with_snapshot(
        SkeletonSolver::new([BoneState::DEFAULT; BONE_COUNT]),
        &snapshot,
    );
    core.install_pending_handoff(handoff, ms(0));
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(16, 4);
    let ch = channel(1, 0);
    admit(&mut ring, 0, open(ch, TransportOrigin::HidLegacy));
    admit(&mut ring, 0, registered(ch, hip_id, None));
    core.advance(ring.seal(ms(0)), &mut out);

    assert_ne!(
        core.checklist_snapshot().pending_bits & dangofbt_state::ChecklistStep::FullReset.bit(),
        0,
        "when keepOutputOnExit is false, pending handoff must be ignored"
    );
}

#[test]
fn disconnect_reconnect_new_boot_nonce_never_resurrects_stale_handoff_or_saved_full() {
    use dangofbt_domain::{
        TrackerEventSource, TrackerFirmwareEvent, TrackerFirmwareEventKind, TrackerRestDetail,
        TrackerRestState,
    };

    let settings = SettingsProfile::from_json(
        r#"{"driverConfig":{"keepOutputOnExit":true},"resetsConfig":{"saveMountingReset":true}}"#,
    )
    .unwrap();
    let initial = dangofbt_state::PersistentSnapshot::from_profiles(
        dangofbt_domain::Revision(0),
        Default::default(),
        settings,
        Default::default(),
        Default::default(),
    );
    let mut core = TrackingCore::with_snapshot(
        SkeletonSolver::new([BoneState::DEFAULT; BONE_COUNT]),
        &initial,
    );
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(64, 8);
    let ch_head = channel(1, 0);
    let ch_hip = channel(2, 0);
    let hip_id = HardwareTrackerId::HidRadio {
        wireless_addr: [0x41, 0x42, 0x43, 0x44, 0x45, 0x46],
    };

    admit(&mut ring, 0, open(ch_head, TransportOrigin::Driver));
    admit(&mut ring, 0, open(ch_hip, TransportOrigin::HidLegacy));
    admit(
        &mut ring,
        0,
        registered(
            ch_head,
            HardwareTrackerId::Driver {
                hardware_id: "hmd".into(),
            },
            Some(Bone::Head),
        ),
    );
    admit(&mut ring, 0, registered(ch_hip, hip_id.clone(), None));
    core.advance(ring.seal(ms(0)), &mut out);

    let hip_key = core
        .project_overview()
        .trackers
        .iter()
        .find(|row| row.identity == TrackerIdentity::Persistent(hip_id.clone()))
        .unwrap()
        .key;
    let epoch = core.project_overview().profile_epoch;
    admit(
        &mut ring,
        10,
        command(
            1,
            Command::AssignTracker {
                tracker: hip_key,
                epoch,
                bone: Some(Bone::Hip),
            },
        ),
    );
    admit(&mut ring, 20, sample(ch_head, 20, 0.0));
    admit(&mut ring, 20, sample(ch_hip, 20, 0.4));
    admit(
        &mut ring,
        20,
        WorldInput::Ingress(IngressEvent::TrackerEvent {
            channel: ch_hip,
            captured_at: CaptureTime(ms(20)),
            event: TrackerFirmwareEvent {
                source: TrackerEventSource::Tracker,
                boot_nonce: 0x0102_0304,
                event_seq: 1,
                kind: TrackerFirmwareEventKind::TrackerRest {
                    state: TrackerRestState::NotRest,
                    detail: TrackerRestDetail::Observed,
                },
            },
        }),
    );
    admit(&mut ring, 20, command(2, Command::Reset(ResetKind::Full)));
    core.advance(ring.seal(ms(20)), &mut out);
    assert!(core.export_session_handoff(1_700_000_000_000).is_some());

    // Disconnect, reconnect with a NEW boot_nonce (tracker rebooted while disconnected).
    admit(&mut ring, 30, close(ch_hip));
    core.advance(ring.seal(ms(30)), &mut out);

    let ch_hip2 = channel(3, 0);
    admit(&mut ring, 40, open(ch_hip2, TransportOrigin::HidLegacy));
    admit(&mut ring, 40, registered(ch_hip2, hip_id.clone(), None));
    admit(
        &mut ring,
        40,
        WorldInput::Ingress(IngressEvent::TrackerEvent {
            channel: ch_hip2,
            captured_at: CaptureTime(ms(40)),
            event: TrackerFirmwareEvent {
                source: TrackerEventSource::Tracker,
                boot_nonce: 0x0506_0708,
                event_seq: 1,
                kind: TrackerFirmwareEventKind::TrackerRest {
                    state: TrackerRestState::NotRest,
                    detail: TrackerRestDetail::Observed,
                },
            },
        }),
    );
    core.advance(ring.seal(ms(40)), &mut out);

    // Must invalidate active_entries (NOT inherit 0x0506_0708!) and require FullReset.
    assert!(
        core.export_session_handoff(1_700_000_001_000).is_none(),
        "rebooted tracker must not inherit new boot_nonce on stale calibration"
    );
    assert_ne!(
        core.checklist_snapshot().pending_bits & dangofbt_state::ChecklistStep::FullReset.bit(),
        0
    );

    // Even if it disconnects and re-registers again in the same process, reboot_invalidated_ids
    // must block falling back to stale devices.json full_reset_attitude.
    admit(&mut ring, 50, close(ch_hip2));
    core.advance(ring.seal(ms(50)), &mut out);
    let ch_hip3 = channel(4, 0);
    admit(&mut ring, 60, open(ch_hip3, TransportOrigin::HidLegacy));
    admit(&mut ring, 60, registered(ch_hip3, hip_id, None));
    core.advance(ring.seal(ms(60)), &mut out);
    assert_ne!(
        core.checklist_snapshot().pending_bits & dangofbt_state::ChecklistStep::FullReset.bit(),
        0,
        "in-session re-registration after reboot must not fall back to stale devices.json full_reset_attitude"
    );
    assert!(core.export_session_handoff(1_700_000_002_000).is_none());
}

#[test]
fn handoff_floor_level_applies_only_on_claim_and_offline_manual_mounting_invalidates_pending() {
    let settings = SettingsProfile::from_json(
        r#"{"driverConfig":{"keepOutputOnExit":true},"resetsConfig":{"saveMountingReset":false,"mountingMethod":"POSE"}}"#,
    )
    .unwrap();
    let hip_id = HardwareTrackerId::HidRadio {
        wireless_addr: [0x51, 0x52, 0x53, 0x54, 0x55, 0x56],
    };
    let chest_id = HardwareTrackerId::HidRadio {
        wireless_addr: [0x61, 0x62, 0x63, 0x64, 0x65, 0x66],
    };
    let mut devices = dangofbt_state::DevicesConfig::default();
    devices.set_assignment(&hip_id, Some(Bone::Hip));
    devices.set_assignment(&chest_id, Some(Bone::UpperChest));
    let snapshot = dangofbt_state::PersistentSnapshot::from_profiles(
        dangofbt_domain::Revision(1),
        Default::default(),
        settings,
        Default::default(),
        devices,
    );

    let mut trackers = std::collections::BTreeMap::new();
    trackers.insert(
        hip_id.to_string(),
        crate::SessionHandoffTracker {
            body_part: Bone::Hip,
            attitude_alignment: [0.0, 0.0, 0.0, 1.0],
            heading_correction: [0.0, 0.0, 0.0, 1.0],
            heading_alignment: None,
            mounting_method: Some(dangofbt_state::MountingMethod::Manual),
            joint_axes: Default::default(),
            last_boot_nonce: None,
        },
    );
    trackers.insert(
        chest_id.to_string(),
        crate::SessionHandoffTracker {
            body_part: Bone::UpperChest,
            attitude_alignment: [0.0, 0.0, 0.0, 1.0],
            heading_correction: [0.0, 0.0, 0.0, 1.0],
            heading_alignment: Some([0.0, 0.0, 0.0, 1.0]),
            mounting_method: Some(dangofbt_state::MountingMethod::Pose),
            joint_axes: Default::default(),
            last_boot_nonce: None,
        },
    );
    let handoff = crate::SessionHandoff {
        version: crate::SESSION_HANDOFF_VERSION,
        saved_at_unix_ms: 1_700_000_000_000,
        floor_level_m: Some(-0.25),
        floor_eye_height_m: None,
        trackers,
    };

    let mut core = TrackingCore::with_snapshot(
        SkeletonSolver::new([BoneState::DEFAULT; BONE_COUNT]),
        &snapshot,
    );
    core.install_pending_handoff(handoff, ms(0));
    // Floor level must NOT be applied before any handoff tracker actually claims.
    assert!(
        core.floor_level().0.abs() < 1e-6,
        "floor_level must stay at default 0.0 until a pending handoff tracker claims"
    );

    // Connect chest_id -> claims handoff -> floor_level_m (-0.25) is now applied!
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(32, 4);
    let ch_chest = channel(1, 0);
    admit(&mut ring, 0, open(ch_chest, TransportOrigin::HidLegacy));
    admit(&mut ring, 0, registered(ch_chest, chest_id.clone(), None));
    core.advance(ring.seal(ms(0)), &mut out);
    assert!(
        (core.floor_level().0 - (-0.25)).abs() < 1e-5,
        "floor_level should apply once first handoff tracker claims"
    );
    // Disconnect chest_id and edit its mounting while offline -> must invalidate pending/active handoff!
    let chest_key = core
        .project_overview()
        .trackers
        .iter()
        .find(|row| row.identity == TrackerIdentity::Persistent(chest_id.clone()))
        .unwrap()
        .key;
    admit(&mut ring, 10, close(ch_chest));
    admit(
        &mut ring,
        20,
        command(
            1,
            Command::ManualMounting {
                tracker: chest_key,
                mounting: Rotation::from_axis_angle(Vector::Y, std::f32::consts::FRAC_PI_2),
            },
        ),
    );
    core.advance(ring.seal(ms(20)), &mut out);
    assert!(
        core.export_session_handoff(1_700_000_001_000).is_none(),
        "offline manual mounting edit must invalidate persisted handoff entry"
    );

    // Connect hip_id with saved Manual mounting_method -> must keep both FullReset and
    // MountingCalibration clear even under global mountingMethod=POSE.
    let ch_hip = channel(2, 0);
    admit(&mut ring, 30, open(ch_hip, TransportOrigin::HidLegacy));
    admit(&mut ring, 30, registered(ch_hip, hip_id, None));
    core.advance(ring.seal(ms(30)), &mut out);
    let checklist = core.checklist_snapshot();
    assert_eq!(
        checklist.pending_bits & dangofbt_state::ChecklistStep::FullReset.bit(),
        0,
        "restored Manual-mounted tracker should keep FullReset clear"
    );
    assert_eq!(
        checklist.pending_bits & dangofbt_state::ChecklistStep::MountingCalibration.bit(),
        0,
        "restored Manual-mounted tracker should keep MountingCalibration clear"
    );
}

#[test]
fn wom_wake_new_boot_nonce_preserves_calibration_and_foot_mounting() {
    use dangofbt_domain::{
        ActiveStatus, TrackerEventSource, TrackerFirmwareEvent, TrackerFirmwareEventKind,
        TrackerPowerPhase, TrackerRestDetail, TrackerRestState, TrackerStatus,
    };

    let settings = SettingsProfile::from_json(
        r#"{"driverConfig":{"keepOutputOnExit":true},"resetsConfig":{"saveMountingReset":false,"mountingMethod":"POSE"}}"#,
    )
    .unwrap();
    let initial = dangofbt_state::PersistentSnapshot::from_profiles(
        dangofbt_domain::Revision(0),
        Default::default(),
        settings,
        Default::default(),
        Default::default(),
    );
    let mut core = TrackingCore::with_snapshot(
        SkeletonSolver::new([BoneState::DEFAULT; BONE_COUNT]),
        &initial,
    );
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(128, 16);
    let ch_head = channel(1, 0);
    let ch_hip = channel(2, 0);
    let ch_foot = channel(3, 0);
    let hip_id = HardwareTrackerId::HidRadio {
        wireless_addr: [0x21, 0x22, 0x23, 0x24, 0x25, 0x26],
    };
    let foot_id = HardwareTrackerId::HidRadio {
        wireless_addr: [0x31, 0x32, 0x33, 0x34, 0x35, 0x36],
    };

    admit(&mut ring, 0, open(ch_head, TransportOrigin::Driver));
    admit(&mut ring, 0, open(ch_hip, TransportOrigin::HidLegacy));
    admit(&mut ring, 0, open(ch_foot, TransportOrigin::HidLegacy));
    admit(
        &mut ring,
        0,
        WorldInput::Ingress(IngressEvent::TrackerRegistered {
            channel: ch_head,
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
    admit(&mut ring, 0, registered(ch_hip, hip_id.clone(), None));
    admit(&mut ring, 0, registered(ch_foot, foot_id.clone(), None));
    core.advance(ring.seal(ms(0)), &mut out);

    let find_key = |core: &TrackingCore, id: &HardwareTrackerId| {
        core.project_overview()
            .trackers
            .iter()
            .find(|row| row.identity == TrackerIdentity::Persistent(id.clone()))
            .unwrap()
            .key
    };
    let hip_key = find_key(&core, &hip_id);
    let foot_key = find_key(&core, &foot_id);
    let epoch = core.project_overview().profile_epoch;
    admit(
        &mut ring,
        10,
        command(
            1,
            Command::AssignTracker {
                tracker: hip_key,
                epoch,
                bone: Some(Bone::Hip),
            },
        ),
    );
    core.advance(ring.seal(ms(10)), &mut out);
    let epoch = core.project_overview().profile_epoch;
    admit(
        &mut ring,
        20,
        command(
            2,
            Command::AssignTracker {
                tracker: foot_key,
                epoch,
                bone: Some(Bone::LeftFoot),
            },
        ),
    );
    core.advance(ring.seal(ms(20)), &mut out);

    let raw_sample = |ch, at_ms: u64, q: [f32; 4], pos: Option<[f32; 3]>| {
        WorldInput::Ingress(IngressEvent::Sample {
            channel: ch,
            sample: RawSample {
                captured_at: CaptureTime(ms(at_ms)),
                pose_time: PoseTime(ms(at_ms)),
                rotation: Some(RawRotation::from_wire_xyzw(q)),
                position: pos.map(|[x, y, z]| dangofbt_domain::Point::new(x, y, z)),
                accel_mps2: None,
                mag_ut: None,
            },
        })
    };
    let tracker_event = |ch, at_ms: u64, nonce: u32, seq: u16, kind: TrackerFirmwareEventKind| {
        WorldInput::Ingress(IngressEvent::TrackerEvent {
            channel: ch,
            captured_at: CaptureTime(ms(at_ms)),
            event: TrackerFirmwareEvent {
                source: TrackerEventSource::Tracker,
                boot_nonce: nonce,
                event_seq: seq,
                kind,
            },
        })
    };

    // Foot tracker strapped on instep: 180 deg yaw + 55 deg pitch tilt.
    let foot_mount =
        Rotation::<WorldSpace, WorldSpace>::from_axis_angle(Vector::Y, std::f32::consts::PI)
            * Rotation::<WorldSpace, WorldSpace>::from_axis_angle(Vector::X, 55.0_f32.to_radians());
    let hip_standing = Rotation::<WorldSpace, WorldSpace>::IDENTITY;

    admit(
        &mut ring,
        40,
        raw_sample(ch_head, 40, [0.0, 0.0, 0.0, 1.0], Some([0.0, 1.7, 0.0])),
    );
    admit(
        &mut ring,
        40,
        raw_sample(ch_hip, 40, hip_standing.xyzw(), None),
    );
    admit(
        &mut ring,
        40,
        raw_sample(ch_foot, 40, foot_mount.xyzw(), None),
    );
    admit(
        &mut ring,
        40,
        tracker_event(
            ch_foot,
            40,
            0x1111_2222,
            1,
            TrackerFirmwareEventKind::TrackerRest {
                state: TrackerRestState::NotRest,
                detail: TrackerRestDetail::Observed,
            },
        ),
    );
    admit(&mut ring, 40, command(3, Command::Reset(ResetKind::Full)));
    core.advance(ring.seal(ms(40)), &mut out);

    // Ski-pose mounting calibration for Hip + LeftFoot (forward lean is -X in Y-up RH).
    let ski_pitch = Rotation::<WorldSpace, WorldSpace>::from_axis_angle(Vector::X, -0.45);
    let foot_ski = ski_pitch * foot_mount;
    admit(
        &mut ring,
        60,
        raw_sample(ch_hip, 60, (ski_pitch * hip_standing).xyzw(), None),
    );
    admit(
        &mut ring,
        60,
        raw_sample(ch_foot, 60, foot_ski.xyzw(), None),
    );
    admit(
        &mut ring,
        60,
        command(4, Command::Reset(ResetKind::MountingPose { parts: None })),
    );
    admit(
        &mut ring,
        70,
        command(
            5,
            Command::Reset(ResetKind::MountingPose {
                parts: Some(vec![Bone::LeftFoot].into_boxed_slice()),
            }),
        ),
    );
    admit(
        &mut ring,
        80,
        raw_sample(ch_hip, 80, hip_standing.xyzw(), None),
    );
    admit(
        &mut ring,
        80,
        raw_sample(ch_foot, 80, foot_mount.xyzw(), None),
    );
    core.advance(ring.seal(ms(80)), &mut out);

    let foot_rot_before = core
        .project_overview()
        .trackers
        .iter()
        .find(|row| row.key == foot_key)
        .unwrap()
        .rotation_deg
        .unwrap();
    for angle in foot_rot_before {
        assert!(
            angle.abs() < 1.0,
            "foot should be flat before WOM sleep, got {foot_rot_before:?}"
        );
    }

    // Enter announced WOM sleep (WillWom + WakeOnMotion deadline, then go silent past HID_TIMEOUT).
    admit(
        &mut ring,
        1_000,
        WorldInput::Ingress(IngressEvent::WakeOnMotion {
            channel: ch_foot,
            captured_at: CaptureTime(ms(1_000)),
            deadline: Some(ms(6_000)),
        }),
    );
    admit(
        &mut ring,
        1_000,
        tracker_event(
            ch_foot,
            1_000,
            0x1111_2222,
            2,
            TrackerFirmwareEventKind::Power(TrackerPowerPhase::WillWom { forced: false }),
        ),
    );
    admit(
        &mut ring,
        5_900,
        raw_sample(ch_foot, 5_900, foot_mount.xyzw(), None),
    );
    core.advance(ring.seal(ms(5_900)), &mut out);
    // Advance past HID_TIMEOUT (2s) so the tracker enters ActiveStatus::Sleeping.
    core.advance(ring.seal(ms(8_500)), &mut out);
    let foot_sleeping = core
        .project_overview()
        .trackers
        .iter()
        .find(|row| row.key == foot_key)
        .unwrap()
        .status;
    assert_eq!(foot_sleeping, TrackerStatus::Active(ActiveStatus::Sleeping));

    // Real firmware wake sequence:
    // 1) Motion sample arrives first (~30 ms after wake), clearing Sleeping -> Ok.
    admit(
        &mut ring,
        60_030,
        raw_sample(ch_foot, 60_030, foot_mount.xyzw(), None),
    );
    core.advance(ring.seal(ms(60_030)), &mut out);
    // 2) TrackerRest arrives (~80 ms) carrying a NEW random boot_nonce minted in .bss.
    admit(
        &mut ring,
        60_080,
        tracker_event(
            ch_foot,
            60_080,
            0xCAFE_BABE,
            1,
            TrackerFirmwareEventKind::TrackerRest {
                state: TrackerRestState::NotRest,
                detail: TrackerRestDetail::Observed,
            },
        ),
    );
    core.advance(ring.seal(ms(60_080)), &mut out);
    // 3) POWER_WAKE arrives +3 s later (TRACKER_EVENT_BOOT_DELAY_MS) with the new boot_nonce.
    admit(
        &mut ring,
        63_080,
        tracker_event(
            ch_foot,
            63_080,
            0xCAFE_BABE,
            2,
            TrackerFirmwareEventKind::Power(TrackerPowerPhase::Wake),
        ),
    );
    admit(
        &mut ring,
        63_100,
        raw_sample(ch_foot, 63_100, foot_mount.xyzw(), None),
    );
    core.advance(ring.seal(ms(63_100)), &mut out);

    let checklist = core.checklist_snapshot();
    assert_eq!(
        checklist.pending_bits & dangofbt_state::ChecklistStep::FullReset.bit(),
        0,
        "announced WOM wake with new boot_nonce must not require FullReset"
    );
    assert_eq!(
        checklist.pending_bits & dangofbt_state::ChecklistStep::FeetMountingCalibration.bit(),
        0,
        "announced WOM wake must preserve foot mounting calibration"
    );
    let foot_rot_after = core
        .project_overview()
        .trackers
        .iter()
        .find(|row| row.key == foot_key)
        .unwrap()
        .rotation_deg
        .unwrap();
    for angle in foot_rot_after {
        assert!(
            angle.abs() < 1.0,
            "foot must remain flat after WOM wake (no shin fold), got {foot_rot_after:?}"
        );
    }
    let handoff = core
        .export_session_handoff(1_700_000_000_000)
        .expect("handoff must stay valid across WOM wake");
    assert_eq!(
        handoff
            .trackers
            .get(&foot_id.to_string())
            .and_then(|entry| entry.last_boot_nonce),
        Some(0xCAFE_BABE),
        "handoff must adopt the new post-WOM boot_nonce"
    );

    // An in-session cold Boot still requires FullReset, but must keep gravity-referenced
    // attitude_alignment intact so the foot does not fold against the shin while awaiting reset.
    admit(
        &mut ring,
        65_000,
        tracker_event(
            ch_foot,
            65_000,
            0xDEAD_BEEF,
            1,
            TrackerFirmwareEventKind::Power(TrackerPowerPhase::Boot),
        ),
    );
    admit(
        &mut ring,
        65_020,
        raw_sample(ch_foot, 65_020, foot_mount.xyzw(), None),
    );
    core.advance(ring.seal(ms(65_020)), &mut out);
    assert_ne!(
        core.checklist_snapshot().pending_bits & dangofbt_state::ChecklistStep::FullReset.bit(),
        0,
        "cold Power(Boot) must require FullReset"
    );
    let foot_rot_after_boot = core
        .project_overview()
        .trackers
        .iter()
        .find(|row| row.key == foot_key)
        .unwrap()
        .rotation_deg
        .unwrap();
    assert!(
        foot_rot_after_boot[0].abs() < 1.0 && foot_rot_after_boot[2].abs() < 1.0,
        "in-session cold Boot must keep pitch/roll attitude intact instead of folding foot, got {foot_rot_after_boot:?}"
    );
}

#[test]
fn unannounced_timeout_wom_wake_pending_nonce_and_shutdown_invalidation() {
    use dangofbt_domain::{
        ActiveStatus, TrackerEventSource, TrackerFirmwareEvent, TrackerFirmwareEventKind,
        TrackerPowerPhase, TrackerRestDetail, TrackerRestState, TrackerStatus,
    };

    let settings = SettingsProfile::from_json(
        r#"{"driverConfig":{"keepOutputOnExit":true},"resetsConfig":{"saveMountingReset":false,"mountingMethod":"POSE"}}"#,
    )
    .unwrap();
    let initial = dangofbt_state::PersistentSnapshot::from_profiles(
        dangofbt_domain::Revision(0),
        Default::default(),
        settings,
        Default::default(),
        Default::default(),
    );
    let mut core = TrackingCore::with_snapshot(
        SkeletonSolver::new([BoneState::DEFAULT; BONE_COUNT]),
        &initial,
    );
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(128, 16);
    let ch_head = channel(1, 0);
    let ch_hip = channel(2, 0);
    let hip_id = HardwareTrackerId::HidRadio {
        wireless_addr: [0x41, 0x42, 0x43, 0x44, 0x45, 0x46],
    };

    admit(&mut ring, 0, open(ch_head, TransportOrigin::Driver));
    admit(&mut ring, 0, open(ch_hip, TransportOrigin::HidLegacy));
    admit(
        &mut ring,
        0,
        registered(
            ch_head,
            HardwareTrackerId::Driver {
                hardware_id: "hmd".into(),
            },
            Some(Bone::Head),
        ),
    );
    admit(&mut ring, 0, registered(ch_hip, hip_id.clone(), None));
    core.advance(ring.seal(ms(0)), &mut out);

    let hip_key = core
        .project_overview()
        .trackers
        .iter()
        .find(|row| row.identity == TrackerIdentity::Persistent(hip_id.clone()))
        .unwrap()
        .key;
    let epoch = core.project_overview().profile_epoch;
    admit(
        &mut ring,
        10,
        command(
            1,
            Command::AssignTracker {
                tracker: hip_key,
                epoch,
                bone: Some(Bone::Hip),
            },
        ),
    );
    let tracker_event = |ch, at_ms: u64, nonce: u32, seq: u16, kind: TrackerFirmwareEventKind| {
        WorldInput::Ingress(IngressEvent::TrackerEvent {
            channel: ch,
            captured_at: CaptureTime(ms(at_ms)),
            event: TrackerFirmwareEvent {
                source: TrackerEventSource::Tracker,
                boot_nonce: nonce,
                event_seq: seq,
                kind,
            },
        })
    };
    admit(&mut ring, 20, sample(ch_head, 20, 0.0));
    admit(&mut ring, 20, sample(ch_hip, 20, 0.0));
    admit(
        &mut ring,
        20,
        tracker_event(
            ch_hip,
            20,
            0x1000_0001,
            1,
            TrackerFirmwareEventKind::TrackerRest {
                state: TrackerRestState::NotRest,
                detail: TrackerRestDetail::Observed,
            },
        ),
    );
    admit(&mut ring, 20, command(2, Command::Reset(ResetKind::Full)));
    core.advance(ring.seal(ms(20)), &mut out);

    // Case 1: WillWom lost over RF -> tracker goes TimedOut -> wakes with sample + TrackerRest(new_nonce)
    // -> handoff withholds pending tracker -> +3s Power(Wake) confirms WOM wake and restores export.
    core.advance(ring.seal(ms(3_000)), &mut out);
    assert_eq!(
        core.project_overview()
            .trackers
            .iter()
            .find(|r| r.key == hip_key)
            .unwrap()
            .status,
        TrackerStatus::Active(ActiveStatus::TimedOut)
    );
    admit(&mut ring, 10_000, sample(ch_hip, 10_000, 0.0));
    admit(
        &mut ring,
        10_050,
        tracker_event(
            ch_hip,
            10_050,
            0x2000_0002,
            1,
            TrackerFirmwareEventKind::TrackerRest {
                state: TrackerRestState::NotRest,
                detail: TrackerRestDetail::Observed,
            },
        ),
    );
    core.advance(ring.seal(ms(10_050)), &mut out);
    assert_eq!(
        core.checklist_snapshot().pending_bits & dangofbt_state::ChecklistStep::FullReset.bit(),
        0,
        "pending unannounced wake should not eagerly invalidate before Power(Wake)"
    );
    assert!(
        core.export_session_handoff(1_700_000_000_000).is_none(),
        "handoff must omit tracker while its unannounced boot_nonce is unconfirmed"
    );
    admit(
        &mut ring,
        13_050,
        tracker_event(
            ch_hip,
            13_050,
            0x2000_0002,
            2,
            TrackerFirmwareEventKind::Power(TrackerPowerPhase::Wake),
        ),
    );
    core.advance(ring.seal(ms(13_050)), &mut out);
    assert_eq!(
        core.checklist_snapshot().pending_bits & dangofbt_state::ChecklistStep::FullReset.bit(),
        0
    );
    assert_eq!(
        core.export_session_handoff(1_700_000_001_000)
            .unwrap()
            .trackers
            .get(&hip_id.to_string())
            .and_then(|e| e.last_boot_nonce),
        Some(0x2000_0002)
    );

    // Case 2: TimedOut -> TrackerRest(new_nonce) -> no Power(Wake) within 5s -> expires and invalidates.
    core.advance(ring.seal(ms(16_000)), &mut out);
    admit(&mut ring, 20_000, sample(ch_hip, 20_000, 0.0));
    admit(
        &mut ring,
        20_050,
        tracker_event(
            ch_hip,
            20_050,
            0x3000_0003,
            1,
            TrackerFirmwareEventKind::TrackerRest {
                state: TrackerRestState::NotRest,
                detail: TrackerRestDetail::Observed,
            },
        ),
    );
    core.advance(ring.seal(ms(20_050)), &mut out);
    assert_eq!(
        core.checklist_snapshot().pending_bits & dangofbt_state::ChecklistStep::FullReset.bit(),
        0
    );
    core.advance(ring.seal(ms(25_100)), &mut out);
    assert_ne!(
        core.checklist_snapshot().pending_bits & dangofbt_state::ChecklistStep::FullReset.bit(),
        0,
        "unconfirmed new boot_nonce must invalidate after the 5s wake window expires"
    );

    // Re-calibrate, then verify Case 3: WillShutdown + TimedOut + Power(Wake) (button off/on) invalidates.
    admit(&mut ring, 26_000, sample(ch_head, 26_000, 0.0));
    admit(&mut ring, 26_000, sample(ch_hip, 26_000, 0.0));
    admit(
        &mut ring,
        26_000,
        command(3, Command::Reset(ResetKind::Full)),
    );
    core.advance(ring.seal(ms(26_000)), &mut out);
    assert_eq!(
        core.checklist_snapshot().pending_bits & dangofbt_state::ChecklistStep::FullReset.bit(),
        0
    );
    admit(
        &mut ring,
        27_000,
        tracker_event(
            ch_hip,
            27_000,
            0x3000_0003,
            2,
            TrackerFirmwareEventKind::Power(TrackerPowerPhase::WillShutdown),
        ),
    );
    core.advance(ring.seal(ms(27_000)), &mut out);
    core.advance(ring.seal(ms(30_000)), &mut out);
    admit(
        &mut ring,
        35_000,
        tracker_event(
            ch_hip,
            35_000,
            0x4000_0004,
            1,
            TrackerFirmwareEventKind::Power(TrackerPowerPhase::Wake),
        ),
    );
    core.advance(ring.seal(ms(35_000)), &mut out);
    assert_ne!(
        core.checklist_snapshot().pending_bits & dangofbt_state::ChecklistStep::FullReset.bit(),
        0,
        "Power(Wake) after WillShutdown (button power-off/on) must invalidate calibration"
    );
}
