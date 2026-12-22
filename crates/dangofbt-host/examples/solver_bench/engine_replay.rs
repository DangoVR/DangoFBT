//! Solver-layer and Engine-layer (`TrackingCore` + `ReplayRunner`) benchmark runners.

use std::num::NonZeroU64;
use std::time::{Duration, Instant};

use dangofbt_domain::{
    BONE_COUNT, Bone, BoneState, CaptureTime, ChannelIndex, Command, FallbackFrameMeta,
    GameSupport, HardwareTrackerId, IngressEvent, LiveChannel, Metres, MonoTime, PoseFrame,
    PoseTime, RawRotation, ResetKind, Revision, Rotation, SensorSpace, SessionId,
    TrackerHardwareMeta, TrackerIdentity, TransportOrigin, Vector, WorldSpace,
};
use dangofbt_engine::{
    AdmissionRing, EngineEffect, EngineSink, ReplayJournal, ReplayRunner, TrackingCore, WorldInput,
};
use dangofbt_solver::{SkeletonOptions, SkeletonSolver};
use dangofbt_state::{
    DevicesConfig, GlobalConfig, PersistentSnapshot, SettingsProfile, UserProfile,
};

use super::metrics::{MetricAccumulator, RunMetrics};
use super::perturb::{
    PerturbConfig, PerturbProfile, RigKind, Rng, gt_world_accel, perturb_rotation,
};
use super::scenarios::{DT_S, SAMPLE_HZ, ScenarioData};

fn mono_ns(ns: u64) -> MonoTime {
    MonoTime::from_elapsed(Duration::from_nanos(ns))
}

/// Runs the isolated `SkeletonSolver` 500 Hz pipeline with zero solver-to-GT leakage.
pub(crate) fn run_solver_layer(
    data: &ScenarioData,
    rig: RigKind,
    profile: PerturbProfile,
    seed: u64,
    options: SkeletonOptions,
) -> RunMetrics {
    let cfg = PerturbConfig::for_profile(profile);
    let solver_props = cfg.solver_proportions(data.wearer);
    let mut rng = Rng::new(seed ^ (data.id as u64).wrapping_mul(0x9E37_79B9) ^ (rig as u64));

    // Never pass GT frame 0 into `SkeletonSolver::new()` — avoids initial geometry/position leakage.
    let mut solver = SkeletonSolver::new([BoneState::DEFAULT; BONE_COUNT]);
    solver.options = options;
    solver.set_proportions(solver_props);

    let imu_bones = rig.imu_bones();
    let mut mount_errs = [[0.0_f32; 3]; BONE_COUNT];
    let mut drift_signs = [1.0_f32; BONE_COUNT];
    for &b in imu_bones {
        let m = cfg.mounting_err_deg.to_radians();
        mount_errs[b.index()] = [m * rng.normal(), m * rng.normal(), m * rng.normal()];
        drift_signs[b.index()] = if rng.uniform01() < 0.5 { -1.0 } else { 1.0 };
    }

    let imu_period_steps = (SAMPLE_HZ / cfg.imu_rate_hz.max(1)).max(1);
    let mut hmd_phase_acc = 0usize;
    // Per-bone staggered phase offsets so wireless packets arrive asynchronously across bones.
    let mut bone_phase = [0usize; BONE_COUNT];
    for (idx, &b) in imu_bones.iter().enumerate() {
        bone_phase[b.index()] = idx % imu_period_steps;
    }

    let mut acc = MetricAccumulator::new(solver_props, data.floor_y);
    let mut floor_initialized = false;
    let hmd_skew_steps = ((cfg.hmd_skew_ms as f32 * 0.001) / DT_S).round() as isize;
    let mut hmd_jump_offset = Vector::<WorldSpace>::ZERO;

    for (step, gt) in data.frames.iter().enumerate() {
        let t_s = step as f32 * DT_S;
        let at = PoseTime(mono_ns(gt.time_ns));

        // Optional adversarial HMD relocalization jump mid-sequence.
        if cfg.hmd_jump_m > 0.0 && step == 2500 {
            hmd_jump_offset = Vector::new(cfg.hmd_jump_m, 0.0, 0.0);
        }

        // Exact fractional-rate HMD sample delivery (e.g., true 90 Hz on 500 Hz grid).
        let hmd_due = if step == 0 {
            true
        } else {
            hmd_phase_acc += cfg.hmd_rate_hz;
            if hmd_phase_acc >= SAMPLE_HZ {
                hmd_phase_acc -= SAMPLE_HZ;
                true
            } else {
                false
            }
        };
        if hmd_due {
            let src_idx =
                (step as isize - hmd_skew_steps).clamp(0, data.frames.len() as isize - 1) as usize;
            let hmd_gt = &data.frames[src_idx];
            // Backward-only arrival latency jitter so PoseTime never leaps ahead of current tick `at`.
            let delay_ns = (cfg.arrival_jitter_ms * 1_000_000.0 * rng.uniform01())
                .clamp(0.0, 6_000_000.0) as u64;
            let sample_at = PoseTime(mono_ns(gt.time_ns.saturating_sub(delay_ns)));
            solver.set_rotation(Bone::Head, sample_at, hmd_gt.bone_rot[Bone::Head.index()]);
            solver.set_position(Bone::Head, hmd_gt.head_pos + hmd_jump_offset);
        }

        // IMU tracker sample delivery with async phasing, jitter, noise, drift, drops, and dropout burst.
        for &bone in imu_bones {
            let bi = bone.index();
            if step != 0 && (step + bone_phase[bi]) % imu_period_steps != 0 {
                continue;
            }
            // Single-foot dropout burst on RightFoot or RightLowerLeg.
            let is_dropout_bone = if rig.has_foot_imus() {
                bone == Bone::RightFoot
            } else {
                bone == Bone::RightLowerLeg
            };
            if is_dropout_bone
                && cfg.dropout_dur_s > 0.0
                && t_s >= cfg.dropout_start_s
                && t_s < cfg.dropout_start_s + cfg.dropout_dur_s
            {
                continue;
            }
            if step > 0 && cfg.drop_prob > 0.0 && rng.uniform01() < cfg.drop_prob {
                continue;
            }
            let rot = perturb_rotation(
                gt.bone_rot[bi],
                t_s,
                bi,
                &cfg,
                mount_errs[bi],
                drift_signs[bi],
                &mut rng,
            );
            let mut world_acc = gt_world_accel(&data.frames, step, bone);
            if cfg.accel_noise_mps2 > 0.0 {
                world_acc = world_acc
                    + Vector::new(
                        cfg.accel_noise_mps2 * rng.normal(),
                        cfg.accel_noise_mps2 * rng.normal(),
                        cfg.accel_noise_mps2 * rng.normal(),
                    );
            }
            let delay_ns = (cfg.arrival_jitter_ms * 1_000_000.0 * rng.uniform01())
                .clamp(0.0, 8_000_000.0) as u64;
            let sample_at = PoseTime(mono_ns(gt.time_ns.saturating_sub(delay_ns)));
            solver.set_rotation(bone, sample_at, rot);
            solver.set_acceleration(bone, world_acc);
        }

        if !floor_initialized {
            if cfg.abs_floor_err_m != 0.0 {
                solver.set_floor_level(Metres(data.floor_y + cfg.abs_floor_err_m));
            } else {
                // Correlated inferred floor derived from standing HMD height - solver eye_height.
                solver.reset_floor_level();
            }
            floor_initialized = true;
        }

        let t0 = Instant::now();
        let solved = *solver.step(at, Duration::from_secs_f32(DT_S));
        let solve_us = t0.elapsed().as_secs_f64() as f32 * 1e6;
        let support = solver.game_support();
        acc.observe(gt, &solved, support, DT_S, solve_us);
    }

    acc.finish(data.id.name(), rig.name(), profile.name(), "solver")
}

#[derive(Default)]
struct BenchEngineSink {
    poses: Vec<(PoseFrame, [GameSupport; 2])>,
    skipped_slots: u64,
}

impl EngineSink for BenchEngineSink {
    fn on_pose_solved_with_fallback(&mut self, frame: &PoseFrame, meta: &FallbackFrameMeta) {
        self.poses.push((*frame, meta.game_support));
    }

    fn on_pose_solved(&mut self, frame: &PoseFrame) {
        self.poses.push((*frame, [GameSupport::default(); 2]));
    }

    fn on_effect(&mut self, effect: EngineEffect) {
        if let EngineEffect::PoseSlotsSkipped { count, .. } = effect {
            self.skipped_slots = self.skipped_slots.saturating_add(count as u64);
        }
    }
}

/// Runs full Engine-layer (`TrackingCore` + `ReplayJournal` + `ReplayRunner`) replay with
/// Continuous Calibration enabled, exercising `CaptureTime`/`PoseTime`, 500 Hz grid scheduling,
/// `MAX_TICK_LATENESS`, and 50 Hz `step_heading_slot`.
pub(crate) fn run_engine_layer(
    data: &ScenarioData,
    rig: RigKind,
    profile: PerturbProfile,
    seed: u64,
    continuous_calibration: bool,
) -> RunMetrics {
    let cfg = PerturbConfig::for_profile(profile);
    let solver_props = cfg.solver_proportions(data.wearer);
    let mut rng = Rng::new(seed ^ 0xE161_0E00 ^ (data.id as u64) ^ (rig as u64));

    let mut user = UserProfile::default();
    let _ = user.save_eye_height(
        solver_props.eye_height().0,
        dangofbt_domain::EyeHeightSource::Manual,
    );
    let _ = user.set_proportions_iter(
        [
            ("NECK", solver_props.neck),
            ("UPPER_CHEST", solver_props.upper_chest),
            ("LOWER_CHEST", solver_props.lower_chest),
            ("UPPER_WAIST", solver_props.upper_waist),
            ("LOWER_WAIST", solver_props.lower_waist),
            ("HIP", solver_props.hip),
            ("HIPS_WIDTH", solver_props.hips_width),
            ("UPPER_LEG", solver_props.upper_leg),
            ("LOWER_LEG", solver_props.lower_leg),
            ("FOOT_DISTANCE", solver_props.foot_distance),
            ("FOOT_LENGTH", solver_props.foot_length),
            ("FOOT_SHIFT", solver_props.foot_shift),
            ("SHOULDERS_DISTANCE", solver_props.shoulders_distance),
            ("SHOULDERS_WIDTH", solver_props.shoulders_width),
            ("UPPER_ARM", solver_props.upper_arm),
            ("LOWER_ARM", solver_props.lower_arm),
            ("HAND", solver_props.hand),
        ],
        false,
    );
    let mut settings = SettingsProfile::default();
    settings.set_continuous_calibration_enabled(continuous_calibration);

    let snapshot = PersistentSnapshot::from_profiles(
        Revision(1),
        GlobalConfig::default(),
        settings,
        user,
        DevicesConfig::default(),
    );

    let solver = SkeletonSolver::new([BoneState::DEFAULT; BONE_COUNT]);
    let core = TrackingCore::with_snapshot(solver, &snapshot);

    // Build sealed `ReplayJournal` first so Engine replay is 100% deterministic & replayable.
    let mut journal = ReplayJournal::default();
    let mut ring = AdmissionRing::new(512, 16);
    let hmd_ch = LiveChannel {
        session: SessionId(NonZeroU64::new(1).unwrap()),
        channel: ChannelIndex(0),
    };
    let hid_session = SessionId(NonZeroU64::new(2).unwrap());
    let imu_bones = rig.imu_bones();

    // Register HMD and IMU trackers at t = 0.
    let t0 = MonoTime::ZERO;
    let _ = ring.admit(
        t0,
        WorldInput::Ingress(IngressEvent::SessionOpened {
            session: hmd_ch.session,
            origin: TransportOrigin::Driver,
        }),
    );
    let _ = ring.admit(
        t0,
        WorldInput::Ingress(IngressEvent::TrackerRegistered {
            channel: hmd_ch,
            identity: TrackerIdentity::Persistent(HardwareTrackerId::Driver {
                hardware_id: "bench-hmd".into(),
            }),
            meta: TrackerHardwareMeta {
                intended_role: Some(Bone::Head),
                reliable_reference: true,
                ..TrackerHardwareMeta::default()
            },
        }),
    );
    let _ = ring.admit(
        t0,
        WorldInput::Ingress(IngressEvent::SessionOpened {
            session: hid_session,
            origin: TransportOrigin::HidV3,
        }),
    );

    // Generate persistent per-sensor mounting biases BEFORE t=0 Full Reset so calibration
    // and replay share the exact same physical sensor model (zero ideal-calibration leakage).
    let mut mount_errs = [[0.0_f32; 3]; BONE_COUNT];
    let mut drift_signs = [1.0_f32; BONE_COUNT];
    for &b in imu_bones {
        let m = cfg.mounting_err_deg.to_radians();
        mount_errs[b.index()] = [m * rng.normal(), m * rng.normal(), m * rng.normal()];
        drift_signs[b.index()] = if rng.uniform01() < 0.5 { -1.0 } else { 1.0 };
    }

    let mut imu_channels = Vec::with_capacity(imu_bones.len());
    for (i, &bone) in imu_bones.iter().enumerate() {
        let ch = LiveChannel {
            session: hid_session,
            channel: ChannelIndex(i as u16),
        };
        let id = HardwareTrackerId::HidRadioV3 {
            hardware_id: [i as u8 + 1; 8],
        };
        let _ = ring.admit(
            t0,
            WorldInput::Ingress(IngressEvent::TrackerRegistered {
                channel: ch,
                identity: TrackerIdentity::Persistent(id.clone()),
                meta: TrackerHardwareMeta {
                    intended_role: Some(bone),
                    ..TrackerHardwareMeta::default()
                },
            }),
        );
        // Feed t=0 sample through the same mounting error model before Full Reset.
        let gt0 = &data.frames[0];
        let bi = bone.index();
        let rot0 = perturb_rotation(
            gt0.bone_rot[bi],
            0.0,
            bi,
            &cfg,
            mount_errs[bi],
            drift_signs[bi],
            &mut rng,
        );
        let _ = ring.admit(
            t0,
            WorldInput::Ingress(IngressEvent::Sample {
                channel: ch,
                sample: dangofbt_domain::RawSample {
                    captured_at: CaptureTime(t0),
                    pose_time: PoseTime(t0),
                    rotation: Some(RawRotation::from_wire_xyzw(rot0.xyzw())),
                    position: None,
                    accel_mps2: Some(Vector::ZERO),
                    mag_ut: None,
                },
            }),
        );
        imu_channels.push((bone, ch, id));
    }
    let gt0 = &data.frames[0];
    let _ = ring.admit(
        t0,
        WorldInput::Ingress(IngressEvent::Sample {
            channel: hmd_ch,
            sample: dangofbt_domain::RawSample {
                captured_at: CaptureTime(t0),
                pose_time: PoseTime(t0),
                rotation: Some(RawRotation::from_wire_xyzw(
                    gt0.bone_rot[Bone::Head.index()].xyzw(),
                )),
                position: Some(gt0.head_pos),
                accel_mps2: None,
                mag_ut: None,
            },
        }),
    );

    let mut setup_core = core;
    let mut setup_sink = BenchEngineSink::default();
    let sealed0 = ring.seal(t0);
    setup_core.advance(sealed0, &mut setup_sink);

    // Assign trackers and trigger Full Reset at t = 2 ms.
    let ov = setup_core.project_overview();
    let t_assign = mono_ns(2_000_000);
    for (idx, (bone, _ch, id)) in imu_channels.iter().enumerate() {
        if let Some(row) = ov
            .trackers
            .iter()
            .find(|r| r.identity == TrackerIdentity::Persistent(id.clone()))
        {
            let _ = ring.admit(
                t_assign,
                WorldInput::Command {
                    ticket_id: NonZeroU64::new(100 + idx as u64).unwrap(),
                    command: Command::AssignTracker {
                        tracker: row.key,
                        epoch: ov.profile_epoch,
                        bone: Some(*bone),
                    },
                },
            );
            let _ = ring.admit(
                t_assign,
                WorldInput::Command {
                    ticket_id: NonZeroU64::new(200 + idx as u64).unwrap(),
                    command: Command::ManualMounting {
                        tracker: row.key,
                        mounting: Rotation::IDENTITY,
                    },
                },
            );
        }
    }
    let _ = ring.admit(
        t_assign,
        WorldInput::Command {
            ticket_id: NonZeroU64::new(300).unwrap(),
            command: Command::Reset(ResetKind::Full),
        },
    );
    setup_core.advance(ring.seal(t_assign), &mut setup_sink);

    let imu_period = (SAMPLE_HZ / cfg.imu_rate_hz.max(1)).max(1);
    let mut hmd_phase_acc = 0usize;
    let hmd_skew_steps = ((cfg.hmd_skew_ms as f32 * 0.001) / DT_S).round() as isize;
    // Align time_base_ns to 2 ms so step=1 lands directly on the 4 ms slot (zero skipped startup slot).
    let time_base_ns = 2_000_000_u64;
    let mut hmd_jump_offset = Vector::<WorldSpace>::ZERO;

    for (step, gt) in data.frames.iter().enumerate().skip(1) {
        let t_s = step as f32 * DT_S;
        let horizon_ns = time_base_ns + gt.time_ns;
        let at = mono_ns(horizon_ns);

        if cfg.hmd_jump_m > 0.0 && step == 2500 {
            hmd_jump_offset = Vector::new(cfg.hmd_jump_m, 0.0, 0.0);
        }

        hmd_phase_acc += cfg.hmd_rate_hz;
        if hmd_phase_acc >= SAMPLE_HZ {
            hmd_phase_acc -= SAMPLE_HZ;
            let src_idx =
                (step as isize - hmd_skew_steps).clamp(0, data.frames.len() as isize - 1) as usize;
            let hmd_gt = &data.frames[src_idx];
            let delay_ns = (cfg.arrival_jitter_ms * 1_000_000.0 * rng.uniform01())
                .clamp(0.0, 6_000_000.0) as u64;
            let pose_at = mono_ns(horizon_ns.saturating_sub(delay_ns));
            let _ = ring.admit(
                at,
                WorldInput::Ingress(IngressEvent::Sample {
                    channel: hmd_ch,
                    sample: dangofbt_domain::RawSample {
                        captured_at: CaptureTime(pose_at),
                        pose_time: PoseTime(pose_at),
                        rotation: Some(RawRotation::from_wire_xyzw(
                            hmd_gt.bone_rot[Bone::Head.index()].xyzw(),
                        )),
                        position: Some(hmd_gt.head_pos + hmd_jump_offset),
                        accel_mps2: None,
                        mag_ut: None,
                    },
                }),
            );
        }

        for &(bone, ch, _) in &imu_channels {
            let bi = bone.index();
            if !(step + (bi % imu_period)).is_multiple_of(imu_period) {
                continue;
            }
            let is_dropout_bone = if rig.has_foot_imus() {
                bone == Bone::RightFoot
            } else {
                bone == Bone::RightLowerLeg
            };
            if is_dropout_bone
                && cfg.dropout_dur_s > 0.0
                && t_s >= cfg.dropout_start_s
                && t_s < cfg.dropout_start_s + cfg.dropout_dur_s
            {
                continue;
            }
            if cfg.drop_prob > 0.0 && rng.uniform01() < cfg.drop_prob {
                continue;
            }
            let rot = perturb_rotation(
                gt.bone_rot[bi],
                t_s,
                bi,
                &cfg,
                mount_errs[bi],
                drift_signs[bi],
                &mut rng,
            );
            let mut world_acc = gt_world_accel(&data.frames, step, bone);
            if cfg.accel_noise_mps2 > 0.0 {
                world_acc = world_acc
                    + Vector::new(
                        cfg.accel_noise_mps2 * rng.normal(),
                        cfg.accel_noise_mps2 * rng.normal(),
                        cfg.accel_noise_mps2 * rng.normal(),
                    );
            }
            let sensor_acc: Vector<SensorSpace> =
                rot.inverse().rotate_vector(world_acc).into_space();
            let delay_ns = (cfg.arrival_jitter_ms * 1_000_000.0 * rng.uniform01())
                .clamp(0.0, 8_000_000.0) as u64;
            let pose_at = mono_ns(horizon_ns.saturating_sub(delay_ns));
            let _ = ring.admit(
                at,
                WorldInput::Ingress(IngressEvent::Sample {
                    channel: ch,
                    sample: dangofbt_domain::RawSample {
                        captured_at: CaptureTime(pose_at),
                        pose_time: PoseTime(pose_at),
                        rotation: Some(RawRotation::from_wire_xyzw(rot.xyzw())),
                        position: None,
                        accel_mps2: Some(sensor_acc),
                        mag_ut: None,
                    },
                }),
            );
        }

        let sealed = ring.seal(at);
        journal.record(&sealed);
    }

    let mut runner = ReplayRunner::new(setup_core);
    let mut sink = BenchEngineSink::default();
    let mut acc = MetricAccumulator::new(solver_props, data.floor_y);
    let mut gt_idx = 1usize;

    for batch in journal.batches() {
        sink.poses.clear();
        let t0 = Instant::now();
        runner.advance(batch, &mut sink);
        let elapsed_us = t0.elapsed().as_secs_f64() as f32 * 1e6;
        let per_pose_us = elapsed_us / (sink.poses.len().max(1) as f32);
        for &(pose, support) in &sink.poses {
            let rel_ns = pose
                .solved_at
                .0
                .as_duration()
                .as_nanos()
                .saturating_sub(u128::from(time_base_ns)) as u64;
            while gt_idx + 1 < data.frames.len() && data.frames[gt_idx].time_ns < rel_ns {
                gt_idx += 1;
            }
            acc.observe(
                &data.frames[gt_idx],
                &pose.bones,
                support,
                DT_S,
                per_pose_us,
            );
        }
    }
    acc.skipped_slots = sink.skipped_slots;
    acc.finish(data.id.name(), rig.name(), profile.name(), "engine")
}
