use super::*;
use dangofbt_solver::AutoBoneRecordingSubPhase;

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
            origin: dangofbt_domain::EphemeralOrigin::Vmc,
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
    setup_autobone_bones(
        origin_head,
        origin_body,
        [
            Bone::Head,
            Bone::Hip,
            Bone::LeftUpperLeg,
            Bone::LeftLowerLeg,
            Bone::RightUpperLeg,
            Bone::RightLowerLeg,
        ],
    )
}

fn setup_autobone_bones<const N: usize>(
    origin_head: TransportOrigin,
    origin_body: TransportOrigin,
    bones: [Bone; N],
) -> (TrackingCore, AdmissionRing, Collect, [LiveChannel; N]) {
    let mut core = engine();
    let mut ring = AdmissionRing::new(256, 32);
    let mut out = Collect::default();
    let channels = std::array::from_fn(|i| channel(10 + i as u64, 0));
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
                        position: (idx == 0).then_some(dangofbt_domain::Point::new(0.0, 1.65, 0.0)),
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
    let squat = if (4.0..12.0).contains(&t_sec) || (24.5..32.5).contains(&t_sec) {
        let start = if t_sec < 12.0 { 4.0 } else { 24.5 };
        ((t_sec - start) * std::f32::consts::FRAC_PI_4).sin().abs()
    } else {
        0.0
    };
    feed_autobone_squat(ring, t_ms, channels, emit_imu, squat);
}

fn feed_autobone_squat(
    ring: &mut AdmissionRing,
    t_ms: u64,
    channels: &[LiveChannel; 6],
    emit_imu: bool,
    squat: f32,
) {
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
                position: Some(dangofbt_domain::Point::new(0.0, head_y, 0.0)),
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
    base: dangofbt_domain::SkeletonProportions,
) -> dangofbt_solver::AutoBoneResult {
    let applied = dangofbt_solver::AutoBoneAppliedValues {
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
        |bone_key, previous_metres, estimated_metres| dangofbt_solver::AutoBoneBoneEstimate {
            bone_key,
            previous_metres,
            estimated_metres,
            support: dangofbt_solver::BoneSupport::DataDriven,
        };
    dangofbt_solver::AutoBoneResult {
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
        contact_uncertain: true,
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
fn autobone_pause_preserves_frames_and_excludes_the_gap_from_elapsed_time() {
    let (mut core, mut ring, mut out, channels) =
        setup_autobone_rig(TransportOrigin::Driver, TransportOrigin::Udp);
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
    for t in (300..1300).step_by(20) {
        feed_autobone_squat(&mut ring, t, &channels, true, 0.0);
        core.advance(ring.seal(ms(t)), &mut out);
    }
    let job = core.calibration_status().autobone.job_id.unwrap();
    let pause = |job, paused| Command::SetCalibrationPaused {
        epoch,
        target: dangofbt_domain::CalibrationTarget::AutoBone(job),
        paused,
    };
    let stale = dangofbt_domain::JobId(NonZeroU64::new(job.0.get() + 1).unwrap());
    admit(&mut ring, 1290, command(2, pause(stale, true)));
    core.advance(ring.seal(ms(1290)), &mut out);
    assert!(!core.calibration_status().measurement_paused);
    admit(&mut ring, 1300, command(3, pause(job, true)));
    core.advance(ring.seal(ms(1300)), &mut out);
    let frozen = core.calibration_status().autobone.recording.unwrap();
    assert!(frozen.usable_frames > 0);
    for t in (1800..=61_300).step_by(500) {
        feed_autobone_squat(&mut ring, t, &channels, true, 1.0);
        core.advance(ring.seal(ms(t)), &mut out);
    }
    assert!(core.calibration_status().measurement_paused);
    assert!(!core.project_overview().tracking_paused);
    assert_eq!(
        core.calibration_status().autobone.recording.as_ref(),
        Some(&frozen)
    );
    admit(&mut ring, 61_320, command(4, pause(job, false)));
    for t in (61_320..=61_780).step_by(20) {
        feed_autobone_squat(&mut ring, t, &channels, true, 1.0);
        core.advance(ring.seal(ms(t)), &mut out);
    }
    let status = core.calibration_status();
    assert!(!status.measurement_paused);
    assert_eq!(status.autobone.job_id, Some(job));
    let resumed = status.autobone.recording.unwrap();
    assert_eq!(resumed.usable_frames, frozen.usable_frames + 21);
    assert!((resumed.elapsed_secs - frozen.elapsed_secs - 0.4).abs() < 1e-5);
    assert_eq!(resumed.sub_phase, AutoBoneRecordingSubPhase::StartNeutral);
    admit(&mut ring, 61_800, command(5, pause(job, true)));
    admit(
        &mut ring,
        61_801,
        command(6, Command::AutoBone(AutoBoneCommand::Cancel { job })),
    );
    core.advance(ring.seal(ms(61_801)), &mut out);
    assert!(!core.calibration_status().measurement_paused);
    assert_eq!(
        core.calibration_status().autobone.phase,
        crate::AutoBonePhase::Idle
    );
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
    for t in (302..=41_000).step_by(2) {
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
    let rec = started_rec.expect("40s recording should drain and emit StartAutoBoneJob");
    assert_eq!(rec.dropped_unsynced_slots, 0);
    assert_eq!(rec.frames.len(), 2_000);
    for (idx, frame) in rec.frames.iter().enumerate() {
        let phase = match idx {
            0..200 => AutoBoneRecordingSubPhase::StartNeutral,
            200..1800 => AutoBoneRecordingSubPhase::Moving,
            _ => AutoBoneRecordingSubPhase::EndNeutral,
        };
        assert_eq!(frame.sub_phase, phase);
    }
    // Warmup lag means first recorded PoseTime equals start timestamp (300 ms).
    assert_eq!(rec.frames[0].pose_time, PoseTime(ms(300)));
    let job = core.calibration_status().autobone.job_id.unwrap();
    admit(
        &mut ring,
        41_001,
        command(
            2,
            Command::SetCalibrationPaused {
                epoch,
                target: dangofbt_domain::CalibrationTarget::AutoBone(job),
                paused: true,
            },
        ),
    );
    core.advance(ring.seal(ms(41_001)), &mut out);
    assert!(
        out.effects
            .iter()
            .any(|effect| matches!(effect, EngineEffect::CommandReply {
        ticket_id, result: Err(CommandError::Precondition(_))
    } if ticket_id.get() == 2))
    );
    assert!(!core.calibration_status().measurement_paused);
    assert_eq!(
        core.calibration_status().autobone.phase,
        crate::AutoBonePhase::Processing
    );
}

#[test]
fn autobone_ab_interleaving_ignores_late_a_completion() {
    let (mut core, mut ring, mut out, channels) =
        setup_autobone_rig(TransportOrigin::Driver, TransportOrigin::Udp);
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
    let job_a = core.calibration_status().autobone.job_id.unwrap();
    for t in (302..=24_360).step_by(2) {
        feed_autobone_motion_step(&mut ring, t, &channels, t % 20 == 0);
        if t % 20 == 0 {
            core.advance(ring.seal(ms(t)), &mut out);
        }
        if t == 14_000 {
            let status = core.calibration_status().autobone.recording.unwrap();
            assert!(status.hmd_excursion_m > 0.16 && status.knee_excursion_deg > 22.0);
            assert!(!status.can_finish_early, "torso cues still in progress");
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
        24_380,
        command(
            2,
            Command::AutoBone(AutoBoneCommand::FinishRecording { job: job_a }),
        ),
    );
    let mut job_a_started = false;
    for t in (24_380..=29_000).step_by(20) {
        feed_autobone_squat(&mut ring, t, &channels, true, 0.0);
        out.effects.clear();
        core.advance(ring.seal(ms(t)), &mut out);
        if t == 24_380 {
            let status = core.calibration_status().autobone.recording.unwrap();
            assert_eq!(status.sub_phase, AutoBoneRecordingSubPhase::EndNeutral);
            assert!((status.total_secs - status.elapsed_secs - 4.0).abs() < 0.01);
            assert!(!status.can_finish_early);
        }
        if let Some(recording) = out.effects.iter().find_map(|effect| match effect {
            EngineEffect::StartAutoBoneJob { recording, job, .. } if *job == job_a => {
                Some(recording)
            }
            _ => None,
        }) {
            let end_count = recording
                .frames
                .iter()
                .filter(|frame| frame.sub_phase == AutoBoneRecordingSubPhase::EndNeutral)
                .count();
            assert_eq!(end_count, 200);
            job_a_started = true;
            break;
        }
    }
    assert!(job_a_started);

    // Cancel job A while Processing -> Idle
    out.effects.clear();
    admit(
        &mut ring,
        29_020,
        command(3, Command::AutoBone(AutoBoneCommand::Cancel { job: job_a })),
    );
    core.advance(ring.seal(ms(29_020)), &mut out);
    assert!(out.effects.iter().any(|e| matches!(
        e,
        EngineEffect::CancelAutoBoneJob { job } if *job == job_a
    )));
    assert_eq!(
        core.calibration_status().autobone.phase,
        crate::AutoBonePhase::Idle
    );

    // Refresh samples and start job B cleanly
    for t in (29_022..=29_200).step_by(2) {
        feed_autobone_motion_step(&mut ring, t, &channels, t % 20 == 0);
        if t % 20 == 0 {
            core.advance(ring.seal(ms(t)), &mut out);
        }
    }
    admit(
        &mut ring,
        29_220,
        command(
            4,
            Command::AutoBone(AutoBoneCommand::StartRecording {
                preserve_user_height: true,
                epoch,
            }),
        ),
    );
    core.advance(ring.seal(ms(29_220)), &mut out);
    let job_b = core.calibration_status().autobone.job_id.unwrap();
    assert_ne!(job_a, job_b);

    let mut job_b_started = false;
    for t in (29_222..=70_000).step_by(2) {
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
        70_020,
        WorldInput::AsyncCompleted(crate::AsyncOutcome::AutoBoneFinished {
            job: job_a,
            epoch,
            result: Ok(Box::new(res_a.clone())),
        }),
    );
    core.advance(ring.seal(ms(70_020)), &mut out);
    assert_eq!(
        core.calibration_status().autobone.phase,
        crate::AutoBonePhase::Processing
    );
    assert_eq!(core.calibration_status().autobone.job_id, Some(job_b));

    admit(
        &mut ring,
        70_040,
        WorldInput::AsyncCompleted(crate::AsyncOutcome::AutoBoneFinished {
            job: job_b,
            epoch,
            result: Ok(Box::new(res_a)),
        }),
    );
    core.advance(ring.seal(ms(70_040)), &mut out);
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

    admit(&mut ring, 265, command(99, Command::Reset(ResetKind::Full)));
    core.advance(ring.seal(ms(265)), &mut out);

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
     -> (dangofbt_domain::JobId, u64) {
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
        let mut t_end = t_start + 41_000;
        for t in ((t_start + 2)..=(t_start + 41_000)).step_by(2) {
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
    assert!(
        core.calibration_status()
            .autobone
            .result
            .unwrap()
            .contact_uncertain
    );
    assert_eq!(core.skeleton_proportions(), base);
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
    assert!((core.floor_level().0 + after.eye_height().0 - 1.65).abs() < 1e-5);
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
        Some(dangofbt_solver::AutoBoneFailure::InterruptedByReset)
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
        Some(dangofbt_solver::AutoBoneFailure::InterruptedByPause)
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
                    position: Some(dangofbt_domain::Point::new(0.0, 1.65, 0.0)),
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
                    position: Some(dangofbt_domain::Point::new(0.0, 1.65, 0.0)),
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
fn autobone_fits_planted_hid_rig_after_a_gap_and_discards_only_invalid_foot_holds() {
    use dangofbt_domain::{BoneSpace, Point};
    use dangofbt_solver::{SkeletonOptions, impute_autobone_frame, run_autobone};

    let bones = [
        Bone::Head,
        Bone::UpperChest,
        Bone::Hip,
        Bone::LeftUpperLeg,
        Bone::LeftLowerLeg,
        Bone::LeftFoot,
        Bone::RightUpperLeg,
        Bone::RightLowerLeg,
        Bone::RightFoot,
    ];
    let (mut core, mut ring, mut out, channels) =
        setup_autobone_bones(TransportOrigin::Driver, TransportOrigin::HidV3, bones);
    let p = core.skeleton_proportions();
    let overview = core.project_overview();
    let epoch = overview.profile_epoch;
    let mounts = bones.map(|bone| {
        let yaw = match bone {
            Bone::Head | Bone::Hip => 0.0,
            Bone::LeftLowerLeg => 2.3,
            Bone::RightLowerLeg => -2.3,
            _ => std::f32::consts::PI,
        };
        Rotation::<BoneSpace, BoneSpace>::from_axis_angle(Vector::Y, yaw)
    });
    for (idx, &bone) in bones.iter().enumerate().skip(1) {
        let row = overview
            .trackers
            .iter()
            .find(|row| row.assigned_bone == Some(bone))
            .unwrap();
        admit(
            &mut ring,
            280,
            command(
                100 + idx as u64,
                Command::ManualMountingAtEpoch {
                    tracker: row.key,
                    epoch,
                    mounting: mounts[idx].into_space(),
                    fixed: true,
                },
            ),
        );
    }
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
    admit(
        &mut ring,
        300,
        WorldInput::Ingress(IngressEvent::ContinuityGap {
            session: channels[3].session,
            channel: Some(channels[3]),
            dropped_packets: std::num::NonZeroU16::MIN,
        }),
    );
    core.advance(ring.seal(ms(300)), &mut out);

    let indices = bones.map(|bone| dangofbt_solver::autobone_bone_index(bone).unwrap());
    let pitch = |angle| Rotation::<BoneSpace, WorldSpace>::from_euler_yxz(angle, 0.0, 0.0);
    for dt in (20..=40_060_u64).step_by(20) {
        let t = 300 + dt;
        let seconds = dt as f32 / 1_000.0;
        let squat = if (4.0..12.0).contains(&seconds) || (24.0..32.0).contains(&seconds) {
            (seconds * std::f32::consts::FRAC_PI_4).sin().powi(2)
        } else {
            0.0
        };
        let turn = if (12.0..24.0).contains(&seconds) {
            (seconds * std::f32::consts::PI / 6.0).sin()
        } else {
            0.0
        };
        let mut raw = [None; 13];
        raw[0] = Some(Rotation::IDENTITY);
        raw[2] = Some(Rotation::from_euler_yxz(
            -0.22 * turn.abs(),
            0.3 * turn,
            0.0,
        ));
        raw[6] = Some(Rotation::IDENTITY);
        raw[7] = Some(pitch(0.98 * squat));
        raw[8] = Some(pitch(-0.47 * squat));
        raw[9] = Some(pitch(if dt == 3_000 { 0.08 } else { 0.0 }));
        raw[10] = raw[7];
        raw[11] = raw[8];
        raw[12] = Some(Rotation::IDENTITY);

        // Place the headset above a fixed ankle using the same leg and spine directions as FK.
        let r = impute_autobone_frame(&raw, &SkeletonOptions::default());
        let mut hp = Point::new(0.0, p.foot_distance, 0.0);
        for (idx, length) in [
            (1, p.neck),
            (2, p.upper_chest),
            (3, p.lower_chest),
            (4, p.upper_waist),
            (5, p.lower_waist),
            (6, p.hip),
            (7, p.upper_leg),
            (8, p.lower_leg),
        ] {
            hp = hp + r[idx].rotate_vector(Vector::Y.scale(length));
        }
        hp = hp + r[8].rotate_vector(Vector::Z.scale(p.foot_shift));

        for ((&channel, idx), mount) in channels.iter().zip(indices).zip(mounts) {
            if idx == 7 && dt < 1_080 {
                continue;
            }
            if matches!(idx, 9 | 12) && !dt.is_multiple_of(1_000) {
                continue;
            }
            // Encode the bone rotation in the assigned tracker's mounting frame.
            let sensor =
                mount * raw[idx].unwrap().into_space::<BoneSpace, BoneSpace>() * mount.inverse();
            admit(
                &mut ring,
                t,
                WorldInput::Ingress(IngressEvent::Sample {
                    channel,
                    sample: RawSample {
                        captured_at: CaptureTime(ms(t)),
                        pose_time: PoseTime(ms(t)),
                        rotation: Some(RawRotation::from_wire_xyzw(sensor.xyzw())),
                        position: (idx == 0).then_some(hp),
                        accel_mps2: Some(Vector::ZERO),
                        mag_ut: None,
                    },
                }),
            );
        }
        out.effects.clear();
        core.advance(ring.seal(ms(t)), &mut out);
    }

    let (recording, options) = out
        .effects
        .iter()
        .find_map(|eff| match eff {
            EngineEffect::StartAutoBoneJob {
                recording, options, ..
            } => Some((recording, *options)),
            _ => None,
        })
        .expect("the active thigh resumes after one heartbeat");
    assert!(recording.frames[0].pose_time >= PoseTime(ms(1_380)));
    let frame = recording
        .frames
        .iter()
        .find(|f| f.pose_time == PoseTime(ms(2_800)))
        .unwrap();
    assert!(frame.pre_impute_foot_rotations[0].is_none());
    assert!(frame.pre_impute_foot_rotations[1].is_some());
    assert_eq!(frame.fresh_sensor_mask & (1 << 9), 0);
    let squat = recording
        .frames
        .iter()
        .find(|f| f.pose_time == PoseTime(ms(6_300)))
        .unwrap();
    assert!(squat.rotations[7].angle_between(pitch(0.98)) < 0.01);
    assert!(squat.rotations[8].angle_between(pitch(-0.47)) < 0.01);
    let cancel = std::sync::atomic::AtomicBool::new(false);
    let result = run_autobone(recording, options, &cancel, |_| {})
        .expect("a planted squat and torso turn should fit with both foot sensors");
    assert!(result.ankle_slide_rms_after_m < 0.02);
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
    for t in (302..=41_000).step_by(2) {
        let elapsed_ms = t - 300;
        let is_moving = (4_000..=36_000).contains(&elapsed_ms);
        if is_moving {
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
                        position: Some(dangofbt_domain::Point::new(0.0, 1.65, 0.0)),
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
        Some(dangofbt_solver::AutoBoneFailure::MissingTrackers)
    );
    let has_start_neutral = rec
        .frames
        .iter()
        .any(|f| f.sub_phase == dangofbt_solver::AutoBoneRecordingSubPhase::StartNeutral);
    let has_end_neutral = rec
        .frames
        .iter()
        .any(|f| f.sub_phase == dangofbt_solver::AutoBoneRecordingSubPhase::EndNeutral);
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
                    position: Some(dangofbt_domain::Point::new(0.0, 1.65, 0.0)),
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
fn autobone_unlocks_early_finish_at_16s_when_torso_pitch_and_knees_covered() {
    let (mut core, mut ring, mut out, channels) =
        setup_autobone_rig(TransportOrigin::Driver, TransportOrigin::Udp);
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
    for t in (302..=16_800).step_by(2) {
        let t_sec = (t as f32 - 300.0) / 1000.0;
        let squat = if (4.0..10.0).contains(&t_sec) {
            ((t_sec - 4.0) * std::f32::consts::FRAC_PI_3).sin().abs()
        } else {
            0.0
        };
        let lean = if (10.5..14.5).contains(&t_sec) {
            ((t_sec - 10.5) * std::f32::consts::FRAC_PI_4).sin().abs()
        } else {
            0.0
        };
        let head_y = 1.65 - 0.25 * squat - 0.10 * lean;
        let head_rot = RawRotation::from_wire_xyzw([0.0, 0.0, 0.0, 1.0]);
        admit(
            &mut ring,
            t,
            WorldInput::Ingress(IngressEvent::Sample {
                channel: channels[0],
                sample: RawSample {
                    captured_at: CaptureTime(ms(t)),
                    pose_time: PoseTime(ms(t)),
                    rotation: Some(head_rot),
                    position: Some(dangofbt_domain::Point::new(0.0, head_y, 0.0)),
                    accel_mps2: None,
                    mag_ut: None,
                },
            }),
        );
        if t % 20 == 0 {
            let chest = Rotation::<WorldSpace, WorldSpace>::from_euler_yxz(
                30_f32.to_radians() * lean,
                0.0,
                0.0,
            );
            let thigh = Rotation::<WorldSpace, WorldSpace>::from_euler_yxz(0.60 * squat, 0.0, 0.0);
            let shin = Rotation::<WorldSpace, WorldSpace>::from_euler_yxz(-0.70 * squat, 0.0, 0.0);
            let rots = [
                head_rot,
                RawRotation::from_wire_xyzw(chest.xyzw()),
                RawRotation::from_wire_xyzw(thigh.xyzw()),
                RawRotation::from_wire_xyzw(shin.xyzw()),
                RawRotation::from_wire_xyzw(thigh.xyzw()),
                RawRotation::from_wire_xyzw(shin.xyzw()),
            ];
            for (idx, &ch) in channels.iter().enumerate().skip(1) {
                admit(
                    &mut ring,
                    t,
                    WorldInput::Ingress(IngressEvent::Sample {
                        channel: ch,
                        sample: RawSample {
                            captured_at: CaptureTime(ms(t)),
                            pose_time: PoseTime(ms(t)),
                            rotation: Some(rots[idx]),
                            position: None,
                            accel_mps2: None,
                            mag_ut: None,
                        },
                    }),
                );
            }
            core.advance(ring.seal(ms(t)), &mut out);
        }
        if t == 15_000 {
            let status = core.calibration_status().autobone.recording.unwrap();
            assert!(!status.can_finish_early, "must remain locked before 16 s");
        }
    }
    let rec = core.calibration_status().autobone.recording.unwrap();
    assert!(
        rec.torso_pitch_excursion_deg >= 20.0,
        "expected >= 20 deg torso pitch, got {}",
        rec.torso_pitch_excursion_deg
    );
    assert!(
        rec.can_finish_early,
        "expected fast early finish to unlock at 16 s once HMD + knee + torso pitch covered"
    );
}

#[test]
fn autobone_stays_locked_at_16s_without_torso_lean_and_unlocks_at_24s() {
    let (mut core, mut ring, mut out, channels) =
        setup_autobone_rig(TransportOrigin::Driver, TransportOrigin::Udp);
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
    for t in (302..=24_400).step_by(2) {
        feed_autobone_motion_step(&mut ring, t, &channels, t % 20 == 0);
        if t % 20 == 0 {
            core.advance(ring.seal(ms(t)), &mut out);
        }
        if t == 20_000 {
            let status = core.calibration_status().autobone.recording.unwrap();
            assert!(status.torso_pitch_excursion_deg < 20.0);
            assert!(
                !status.can_finish_early,
                "16-24s fast early finish must stay locked without torso lean"
            );
        }
    }
    let rec = core.calibration_status().autobone.recording.unwrap();
    assert!(
        rec.can_finish_early,
        "24s fallback early finish must unlock once HMD and knee excursion are covered"
    );
}
