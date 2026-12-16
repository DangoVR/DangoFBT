use std::fmt::Write;
use std::time::Duration;

use dangofbt_domain::{
    BONE_COUNT, Bone, BoneSpace, BoneState, FallbackArmAnchor, FallbackChainTier, MonoTime, Point,
    PoseTime, Rotation, SkeletonProportions, WorldSpace,
};
use dangofbt_openvr_driver::{
    ControllerCandidate, DriverCore, NativePoseSample, core::TRACKING_RESULT_RUNNING_OK,
    fallback::compute_two_imu_anchored_pose, math::*, short_occlusion::*,
};
use dangofbt_protocol::solarxr::{
    self, BoneMask, DriverExtensions, DriverMessage, DriverOutgoing, FallbackAvailability,
    FallbackEligibilityUpdateData, FallbackHookStatus, HandshakeStatus, ReducedHandEligibility,
    SkeletonSyncMeta,
};
use dangofbt_solver::SkeletonSolver;

const D: Vec3 = [0.02, -0.04, -0.10];
const TICK: u64 = 10_000_000;
const HISTORY: usize = 20;
const BASE: SkeletonProportions = SkeletonProportions::DEFAULT;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Motion {
    Sweep,
    Reach,
    Reversal,
    HeadTurn,
    Pronation,
    Long,
    Short,
    Split,
    Wide,
    Regrip,
    Decay,
}

#[derive(Clone, Copy)]
struct Sensors {
    head: Quat,
    root: Vec3,
    chest: Quat,
    upper: Quat,
    lower: Quat,
    hand: Quat,
}

fn sensors(motion: Motion, t: f64) -> Sensors {
    let swing = (2.8 * t).sin();
    let still = matches!(motion, Motion::HeadTurn | Motion::Pronation | Motion::Decay);
    let turn = if still { 0.0 } else { 0.18 * swing };
    let chest = quat_y(turn);
    let head = if motion == Motion::HeadTurn {
        quat_y((t / 0.4).clamp(0., 1.) * 60_f64.to_radians())
    } else {
        chest
    };
    let root = [0.12 * turn, 1.68 + 0.03 * turn, 0.05 * turn];
    let upper = if motion == Motion::Decay {
        QUAT_IDENTITY
    } else {
        quat_mul(
            chest,
            quat_exp_so3([-0.68 - 1.8 * turn, 0.0, 0.16 - 2.3 * turn]),
        )
    };
    let (flex, twist) = match motion {
        Motion::Reach | Motion::Split => (1.48 + 0.94 * (2.5 * t).sin(), 0.55 * swing),
        Motion::Reversal => (1.6 - 1.9 * (t - 0.05).abs(), 0.18 * swing),
        Motion::Pronation => (1.0, (t / 0.5).clamp(0., 1.) * std::f64::consts::FRAC_PI_2),
        Motion::HeadTurn => (0.8, 0.0),
        Motion::Decay => (
            1.0 + if t <= 0.0 {
                1.5 * t
            } else {
                0.15 * (1.0 - (-t / 0.1).exp())
            },
            0.0,
        ),
        _ => (0.23 + 0.10 * (4.8 * t).sin(), 0.08 * swing),
    };
    let lower = quat_mul(upper, quat_exp_so3([0.0, 0.0, -flex]));
    let hand = quat_mul(lower, quat_y(twist));
    Sensors {
        head,
        root,
        chest,
        upper,
        lower,
        hand,
    }
}

fn rotation([w, x, y, z]: Quat) -> Rotation<BoneSpace, WorldSpace> {
    Rotation::try_from_xyzw([x, y, z, w].map(|v| v as f32)).unwrap()
}
fn quat([x, y, z, w]: [f32; 4]) -> Quat {
    quat_normalize([w, x, y, z].map(f64::from)).unwrap()
}
fn solver(motion: Motion) -> SkeletonSolver {
    let mut s = SkeletonSolver::new([BoneState::DEFAULT; BONE_COUNT]);
    s.options.floor_clip = false;
    s.options.skating_correction = false;
    s.options.foot_plant = false;
    s.options.toe_snap = false;
    let mut p = BASE;
    match motion {
        Motion::Long => {
            p.upper_arm += 0.04;
            p.lower_arm += 0.04;
        }
        Motion::Short => {
            p.upper_arm -= 0.04;
            p.lower_arm -= 0.04;
        }
        Motion::Split => {
            p.upper_arm += 0.05;
            p.lower_arm -= 0.05;
        }
        Motion::Wide => p.shoulders_width += 0.08,
        _ => {}
    }
    s.set_proportions(p);
    s
}

#[derive(Clone, Copy)]
struct Frame {
    arm: FallbackArmAnchor,
    hand: Quat,
}
impl Frame {
    fn wrist(self) -> Vec3 {
        self.arm.wrist_pos.map(f64::from)
    }
    fn forearm(self) -> Quat {
        quat(self.arm.lower_arm_rot_xyzw)
    }
    fn upper(self) -> Quat {
        quat(self.arm.upper_arm_rot_xyzw)
    }
    fn elbow(self) -> Vec3 {
        self.arm.elbow_pos.map(f64::from)
    }
}

fn solve(
    s: &mut SkeletonSolver,
    i: usize,
    obs: Sensors,
    imus: usize,
    chest: bool,
    controller: Option<RigidPose>,
) -> Frame {
    let at = PoseTime(MonoTime::from_elapsed(Duration::from_nanos(
        i as u64 * TICK,
    )));
    s.set_rotation(Bone::Head, at, rotation(obs.head));
    let [x, y, z] = obs.root.map(|v| v as f32);
    s.set_position(Bone::Head, Point::new(x, y, z));
    if chest {
        s.set_rotation(Bone::UpperChest, at, rotation(obs.chest));
    }
    if imus >= 1 {
        s.set_rotation(Bone::RightUpperArm, at, rotation(obs.upper));
    }
    if imus >= 2 {
        s.set_rotation(Bone::RightLowerArm, at, rotation(obs.lower));
    }
    if imus >= 3 {
        s.set_hand_imu_rotation(1, at, rotation(obs.hand));
    }
    s.set_hand_controller_active(1, controller.is_some());
    if let Some(c) = controller {
        let [x, y, z] = c.pos.map(|v| v as f32);
        s.set_position(Bone::RightHand, Point::new(x, y, z));
        s.set_rotation(Bone::RightHand, at, rotation(c.rot));
    } else {
        s.clear_position(Bone::RightHand);
        assert!(!s.has_active_input(Bone::RightHand).1);
    }
    s.step(at, Duration::from_nanos(TICK));
    let arm = s.last_fallback_arms()[1].unwrap();
    assert_eq!(arm.direct_obs_mask & 7, (1 << imus) - 1);
    Frame {
        arm,
        hand: quat(s.last_fallback_hands()[1].unwrap().rotation.xyzw()),
    }
}

struct Trial {
    motion: Motion,
    chest: bool,
    observations: Vec<Sensors>,
    truth: Vec<RigidPose>,
}
impl Trial {
    fn new(motion: Motion, chest: bool, ticks: usize) -> Self {
        let mut reference = solver(Motion::Sweep);
        reference.options.enforce_constraints = false;
        let mut observations = Vec::new();
        let mut truth = Vec::new();
        for i in 0..=HISTORY + ticks + 1 {
            let t = (i as f64 - HISTORY as f64) * 0.01;
            let obs = sensors(motion, t);
            let at = PoseTime(MonoTime::from_elapsed(Duration::from_nanos(
                i as u64 * TICK,
            )));
            reference.set_rotation(Bone::RightShoulder, at, rotation(obs.chest));
            let physical = solve(&mut reference, i, obs, 3, true, None);
            let lever = if motion == Motion::Regrip && t > 0.1 {
                [0.04, -0.04, -0.07]
            } else {
                D
            };
            truth.push(RigidPose {
                pos: vec3_add(physical.wrist(), quat_rotate(physical.hand, lever)),
                rot: physical.hand,
            });
            observations.push(obs);
        }
        Self {
            motion,
            chest,
            observations,
            truth,
        }
    }

    fn masked(&self, imus: usize, native: &[RigidPose]) -> Vec<Frame> {
        let mut s = solver(self.motion);
        self.observations
            .iter()
            .enumerate()
            .map(|(i, &obs)| {
                let visible = (i <= HISTORY).then(|| native[i]);
                solve(&mut s, i, obs, imus, self.chest, visible)
            })
            .collect()
    }

    fn hinge(&self, frames: &[Frame], tau_s: f64) -> OneImuHingePredictor {
        let history: [_; HISTORY + 1] = std::array::from_fn(|i| OneImuHistorySample {
            time_ns: i as u64 * TICK,
            elbow_pos: frames[i].elbow(),
            upper_arm_rot: frames[i].upper(),
            controller_pose: self.truth[i],
            forearm_length_m: frames[i].arm.lower_arm_length_m.into(),
        });
        OneImuHingeState::init(&history, D, tau_s).unwrap()
    }
}

fn error(a: Vec3, b: Vec3) -> f64 {
    vec3_norm(vec3_sub(a, b))
}

#[test]
fn short_occlusion_held_out_decay() {
    let trial = Trial::new(Motion::Decay, true, 20);
    let arm = trial.masked(1, &trial.truth);
    let residual = |tau| {
        let state = trial.hinge(&arm, tau);
        assert!(!state.abstained_rate);
        (HISTORY + 1..=HISTORY + 20)
            .map(|i| {
                let pred = state.predict(
                    i as u64 * TICK,
                    arm[i].elbow(),
                    arm[i].upper(),
                    Some(trial.truth[i].rot),
                );
                error(pred.pos, trial.truth[i].pos)
            })
            .sum::<f64>()
            / 20.
    };
    let candidates =
        [0.04, DEFAULT_FLEXION_DECAY_TAU_S, 0.10, 0.16].map(|tau| (tau, residual(tau)));
    println!("Held-out synthetic decay (tau seconds, mean error m): {candidates:?}");
    assert!(candidates[2].1 < 1e-5 && candidates[0].1 > 0.005 && candidates[3].1 > 0.005);
}

fn send(core: &mut DriverCore, message: DriverMessage<'_>) {
    core.handle_server_bundle(&solarxr::encode_driver_messages(&[DriverOutgoing {
        reply_to: None,
        message,
    }]));
}

fn driver() -> DriverCore {
    let mut core = DriverCore::new();
    core.on_steamvr_ready();
    send(&mut core, DriverMessage::HandshakeAvailable);
    send(
        &mut core,
        DriverMessage::HandshakeResponse {
            status: HandshakeStatus::Accepted,
            extensions: DriverExtensions::slimevr_rust(
                solarxr::DRIVER_EXT_FALLBACK_V1 | solarxr::DRIVER_EXT_FALLBACK_SHORT_OCCLUSION,
            ),
        },
    );
    assert!(core.fallback().is_short_occlusion_negotiated());
    core.set_current_universe(0, Default::default());
    core.update_controller_candidates(&[ControllerCandidate {
        side: 1,
        device_index: 2,
        serial: "CTRL-R".into(),
        connected: true,
    }]);
    send(
        &mut core,
        DriverMessage::FallbackEligibilityUpdate(FallbackEligibilityUpdateData {
            revision: 1,
            effective_from_pose_sequence: 1,
            calibration_generation: 1,
            binding_revision: 1,
            tracking_paused: false,
            fallback_enabled: true,
            pose_deadzone_m: 0.2,
            interpolation: false,
            interpolation_range_m: 0.5,
            left: Default::default(),
            right: Default::default(),
            left_reduced: None,
            right_reduced: Some(ReducedHandEligibility {
                chain_tier: FallbackChainTier::TwoImuArm,
                availability: FallbackAvailability::Ready,
                source_epoch: 1,
                has_torso_observation: true,
            }),
        }),
    );
    core
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Fault {
    TotalSilence,
    ExplicitInvalid { live: bool },
    HeldPosLiveRot,
}

#[test]
fn short_occlusion_transport() {
    use Fault::*;
    for fault in [
        TotalSilence,
        ExplicitInvalid { live: false },
        ExplicitInvalid { live: true },
        HeldPosLiveRot,
    ] {
        let motion = if fault == HeldPosLiveRot {
            Motion::Pronation
        } else {
            Motion::Reach
        };
        let trial = Trial::new(motion, true, 60);
        let mut core = driver();
        let mut metrics = MetricsSummary::default();
        let mut first = None;
        let mut recovered = None;
        let mut last_rot = None;
        let frames = trial.masked(2, &trial.truth);
        for (i, frame) in frames.iter().enumerate() {
            let seq = i as u64 + 1;
            let now = 1_000_000_000 + seq * TICK;
            send(
                &mut core,
                DriverMessage::SkeletonUpdate {
                    pose: None,
                    mask: BoneMask::all(),
                    sync: Some(SkeletonSyncMeta {
                        pose_sequence: seq,
                        solved_at_ns: now,
                        calibration_generation: 1,
                        fallback_revision: 1,
                    }),
                    fallback_hands: [None; 2],
                    fallback_arms: [None, Some(&frame.arm)],
                },
            );
            let k = i.saturating_sub(HISTORY);
            let gap = k > 0 && k <= if fault == HeldPosLiveRot { 50 } else { 25 };
            let mut pose = trial.truth[i];
            let invalid = gap && matches!(fault, ExplicitInvalid { .. });
            if gap {
                pose.pos = trial.truth[HISTORY].pos;
                if fault == (ExplicitInvalid { live: false }) {
                    pose.rot = [0.; 4];
                }
            }
            let native = NativePoseSample {
                device_index: 2,
                seq,
                rx_ns: now,
                pose: FullDriverPose {
                    device_is_connected: true,
                    pose_is_valid: !invalid,
                    tracking_result: TRACKING_RESULT_RUNNING_OK,
                    pos: pose.pos,
                    rot_wxyz: pose.rot,
                    ..Default::default()
                },
            };
            let callbacks = if gap && fault == TotalSilence {
                &[][..]
            } else {
                std::slice::from_ref(&native)
            };
            let (submissions, _) = core.step_fallback(now, FallbackHookStatus::Active, callbacks);
            if i < 3 {
                core.fallback_mut().observe_self_check(1, pose);
            }
            let suppress = core.fallback_hook_sync().suppress_native[1];
            if !gap && i <= HISTORY || fault == HeldPosLiveRot {
                metrics.false_takeovers += usize::from(suppress || !submissions.is_empty());
            } else if gap {
                if suppress {
                    first.get_or_insert(k);
                    assert!(submissions[0].pose.pose_is_valid);
                    metrics.samples += 1;
                } else {
                    metrics.abstentions += 1;
                }
                if let ExplicitInvalid { live } = fault {
                    let credible = native.pose.decode_components(now).orientation_raw;
                    assert_eq!(credible.is_some(), live);
                    let start = frames[HISTORY];
                    let predicted = compute_two_imu_anchored_pose(
                        trial.truth[HISTORY],
                        start.wrist(),
                        start.forearm(),
                        D,
                        frame.wrist(),
                        frame.forearm(),
                        credible,
                    )
                    .unwrap();
                    last_rot = Some(quat_angle(predicted.rot, trial.truth[i].rot).to_degrees());
                }
            } else if !suppress {
                recovered.get_or_insert(k);
            }
        }
        assert_eq!(metrics.false_takeovers, 0);
        if fault != HeldPosLiveRot {
            assert_eq!(first, Some(if fault == TotalSilence { 8 } else { 1 }));
            assert!(
                matches!(recovered, Some(30..=32)),
                "{fault:?} {recovered:?}"
            );
            assert_eq!(metrics.samples + metrics.abstentions, 25);
        }
        if let ExplicitInvalid { live } = fault {
            let deg = last_rot.unwrap();
            assert!(if live { deg < 0.001 } else { deg > 10.0 });
        }
        println!(
            "{fault:?}: takeover ms {:?}, native return ms after relock {:?}, covered {}, abstained {}, false takeovers {}, estimator exit angle ° {last_rot:?}",
            first.map(|n| n * 10),
            recovered.map(|n| (n - 26) * 10),
            metrics.samples,
            metrics.abstentions,
            metrics.false_takeovers
        );
    }
}

#[test]
fn short_occlusion_mask_precedes_solve() {
    let trial = Trial::new(Motion::Reach, true, 50);
    let mut frozen = trial.truth.clone();
    frozen[HISTORY + 1..].fill(trial.truth[HISTORY]);
    assert!(error(frozen[HISTORY + 50].pos, trial.truth[HISTORY + 50].pos) > 0.15);
    for imus in 0..=3 {
        let moving = trial.masked(imus, &trial.truth);
        let held = trial.masked(imus, &frozen);
        for (a, b) in moving.iter().zip(&held).skip(HISTORY + 1) {
            let bits = |v: FallbackArmAnchor| {
                v.shoulder_pos
                    .into_iter()
                    .chain(v.elbow_pos)
                    .chain(v.wrist_pos)
                    .chain(v.upper_arm_rot_xyzw)
                    .chain(v.lower_arm_rot_xyzw)
                    .chain([v.upper_arm_length_m, v.lower_arm_length_m])
                    .map(f32::to_bits)
            };
            assert!(bits(a.arm).eq(bits(b.arm)));
            assert_eq!(
                (a.arm.direct_obs_mask, a.arm.max_arm_obs_age_ms),
                (b.arm.direct_obs_mask, b.arm.max_arm_obs_age_ms)
            );
        }
    }
}

fn score(truth: &[RigidPose], predicted: &[RigidPose], budget: usize) -> MetricsSummary {
    let samples = predicted.len();
    let mut pos = Vec::with_capacity(samples);
    let mut ang = Vec::with_capacity(samples);
    for (k, pred) in predicted.iter().enumerate() {
        let actual = truth[HISTORY + 1 + k];
        pos.push(error(pred.pos, actual.pos));
        ang.push(quat_angle(pred.rot, actual.rot).to_degrees());
    }
    pos.sort_unstable_by(f64::total_cmp);
    ang.sort_unstable_by(f64::total_cmp);
    MetricsSummary {
        samples,
        median_pos_err_m: percentile(&pos, 0.5).unwrap(),
        p95_pos_err_m: percentile(&pos, 0.95).unwrap(),
        median_ang_err_deg: percentile(&ang, 0.5).unwrap(),
        p95_ang_err_deg: percentile(&ang, 0.95).unwrap(),
        max_entry_jump_m: error(predicted[0].pos, truth[HISTORY].pos),
        max_exit_jump_m: error(predicted[samples - 1].pos, truth[HISTORY + samples + 1].pos),
        coverage_frac: budget.min(samples) as f64 / samples as f64,
        abstentions: samples.saturating_sub(budget),
        ..Default::default()
    }
}

#[test]
fn short_occlusion_replay() {
    use Motion::*;
    let mut torso = [0.0; 2];
    let mut table = String::from(
        "Full-window errors (including beyond budget); coverage and abstentions count in/out-of-budget frames.\n\n|Motion|ms|Estimator|Median cm|P95 cm|Median °|P95 °|Entry cm|Exit cm|Coverage %|Abstain|N|\n|---|---:|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|\n",
    );
    for (motion, chest) in [
        (Sweep, true),
        (Reach, true),
        (Reversal, true),
        (HeadTurn, true),
        (HeadTurn, false),
        (Long, true),
        (Short, true),
        (Split, true),
        (Wide, true),
        (Regrip, true),
        (Pronation, true),
    ] {
        let durations: &[usize] = match motion {
            Sweep | Reach => &[10, 25, 30, 50, 100],
            Reversal => &[10, 25, 50],
            Pronation => &[50],
            _ => &[25, 50],
        };
        let ticks = *durations.last().unwrap();
        let trial = Trial::new(motion, chest, ticks);
        let frames: [_; 4] = std::array::from_fn(|n| trial.masked(n, &trial.truth));
        let anchor = trial.truth[HISTORY];
        let prev = trial.truth[HISTORY - 1];
        let vel = vec3_scale(vec3_sub(anchor.pos, prev.pos), 100.0);
        let omega = vec3_scale(
            quat_log_so3(quat_mul(anchor.rot, quat_inv(prev.rot))),
            100.0,
        );
        let hinge = trial.hinge(&frames[1], DEFAULT_FLEXION_DECAY_TAU_S);
        let start = frames[2][HISTORY];
        let mut estimates = std::array::from_fn::<_, 8, _>(|_| Vec::with_capacity(ticks));
        for k in 1..=ticks {
            let i = HISTORY + k;
            let one = frames[1][i];
            let two = frames[2][i];
            let three = frames[3][i];
            let live = Some(trial.truth[i].rot);
            let predict = |rot| hinge.predict(i as u64 * TICK, one.elbow(), one.upper(), rot);
            let anchored = |d, rot| {
                compute_two_imu_anchored_pose(
                    anchor,
                    start.wrist(),
                    start.forearm(),
                    d,
                    two.wrist(),
                    two.forearm(),
                    rot,
                )
                .unwrap()
            };
            let full = RigidPose {
                pos: vec3_add(three.wrist(), quat_rotate(three.hand, D)),
                rot: three.hand,
            };
            let predictions = [
                predict_hold(anchor),
                predict_damped_velocity(anchor, vel, omega, k as f64 * 0.01, 0.1),
                predict(None),
                predict(live),
                anchored([0.; 3], None),
                anchored(D, None),
                anchored(D, live),
                full,
            ];
            if motion == Pronation {
                let wrist = vec3_sub(predictions[3].pos, quat_rotate(predictions[3].rot, D));
                assert!(error(wrist, vec3_sub(anchor.pos, quat_rotate(anchor.rot, D))) < 1e-6);
            }
            for (trajectory, pose) in estimates.iter_mut().zip(predictions) {
                trajectory.push(pose);
            }
        }
        for (j, &n) in durations.iter().enumerate() {
            let metrics: [_; 8] = std::array::from_fn(|idx| {
                let name = [
                    "Hold",
                    "DampedVelocity",
                    "1 Hinge",
                    "1 LiveRot",
                    "2 d=0",
                    "2 Anchored",
                    "2 LiveRot",
                    "3 Absolute FK",
                ][idx];
                let budget = match idx {
                    2 | 3 => (ONE_IMU_DEFAULT_BUDGET_S * 100.) as usize,
                    4..=6 => {
                        if chest {
                            50
                        } else {
                            25
                        }
                    }
                    _ => n,
                };
                let m = score(&trial.truth, &estimates[idx][..n], budget);
                writeln!(
                    table,
                    "|{motion:?}{}|{}|{name}|{:.3}|{:.3}|{:.3}|{:.3}|{:.3}|{:.3}|{:.1}|{}|{}|",
                    if chest { "" } else { " no chest" },
                    n * 10,
                    m.median_pos_err_m * 100.,
                    m.p95_pos_err_m * 100.,
                    m.median_ang_err_deg,
                    m.p95_ang_err_deg,
                    m.max_entry_jump_m * 100.,
                    m.max_exit_jump_m * 100.,
                    m.coverage_frac * 100.,
                    m.abstentions,
                    m.samples
                )
                .unwrap();
                m
            });
            let a = metrics[5];
            if matches!(motion, Sweep | Reach) && matches!(n, 25 | 50) {
                for b in &metrics[..2] {
                    assert!(
                        a.median_pos_err_m < b.median_pos_err_m * 0.6
                            && a.p95_pos_err_m < b.p95_pos_err_m * 0.6,
                        "{motion:?} {n}: {a:?} vs {b:?}"
                    );
                }
            }
            if motion == Long {
                let fk = metrics[7];
                assert!(
                    a.max_entry_jump_m < fk.max_entry_jump_m * 0.3
                        && a.median_pos_err_m < fk.median_pos_err_m * 0.5
                );
            }
            if motion == HeadTurn {
                if chest {
                    torso[j] = a.p95_pos_err_m;
                } else {
                    assert!(a.p95_pos_err_m > torso[j] + 0.05);
                }
            }
            if motion == Pronation {
                assert!(metrics[3].p95_ang_err_deg < 0.001 && a.p95_ang_err_deg > 80.0);
            }
        }
    }
    print!("{table}");
}
