//! Pure-Rust OpenVR Controller Tracking Fallback state machine, rigid-body calibration,
//! moving-target handover, optical-liveness recovery proof, and source-based feeder isolation.

use std::collections::VecDeque;

use slimevr_protocol::solarxr::{
    FallbackActiveMode, FallbackAvailability, FallbackEligibilityUpdateData, FallbackHandReason,
    FallbackHandState, FallbackHookStatus, FallbackStatusUpdateData, HandRuntimeStatus,
    ReducedHandEligibility,
};

use crate::core::{
    FeederPoseSample, TRACKING_RESULT_FALLBACK_ROTATION_ONLY, TRACKING_RESULT_RUNNING_OK,
    TRACKING_RESULT_RUNNING_OUT_OF_RANGE,
};
use crate::math::{
    DecodedRawPose, FullDriverPose, Quat, RigidPose, UniverseTranslation, Vec3, quat_angle,
    quat_canonical_hemisphere, quat_dot, quat_exp_so3, quat_inv, quat_log_so3, quat_mul,
    quat_normalize, quat_rotate, vec3_add, vec3_clamp_norm, vec3_cross, vec3_norm, vec3_scale,
    vec3_sub,
};
use slimevr_domain::{FALLBACK_OBS_LOWER_ARM, FALLBACK_OBS_UPPER_ARM, FallbackChainTier};

const STALL_TIMEOUT_NS: u64 = 80_000_000; // 80 ms
const DIVERGENCE_CONFIRM_NS: u64 = 30_000_000; // 30 ms
const SYNTHETIC_MAX_AGE_NS: u64 = 100_000_000; // 100 ms
// Budget starts at the last synchronized healthy pair, not at stall detection.
const TWO_IMU_BUDGET_WITH_TORSO_NS: u64 = 500_000_000;
const TWO_IMU_BUDGET_HEAD_ONLY_NS: u64 = 250_000_000;
// Only recent, closely timed controller/wrist pairs can establish the grip reference.
const HEALTHY_ANCHOR_HISTORY_CAP: usize = 32;
const HEALTHY_ANCHOR_MAX_AGE_NS: u64 = 250_000_000;
const ANCHOR_PAIR_MAX_DT_NS: u64 = 50_000_000;
const ARM_BITS: u8 = FALLBACK_OBS_UPPER_ARM | FALLBACK_OBS_LOWER_ARM;
const RECOVERY_MIN_FRAMES: u8 = 4;
const RECOVERY_MIN_SPAN_NS: u64 = 40_000_000; // 40 ms
const RECOVERY_MAX_GAP_NS: u64 = 25_000_000; // 25 ms
const RECOVERY_LIVENESS_LATCH_NS: u64 = 500_000_000; // 500 ms
const LIVENESS_SUBWINDOWS_NS: [u64; 4] = [
    40_000_000,  // 40 ms (fast >= 0.375 m/s)
    80_000_000,  // 80 ms (>= 0.19 m/s)
    160_000_000, // 160 ms (slow casual >= 0.095 m/s)
    320_000_000, // 320 ms (gentle >= 0.05 m/s)
];
const LIVENESS_HISTORY_CAP: usize = 128;
const LIVENESS_MIN_SAMPLE_STEP_NS: u64 = 8_000_000; // 8 ms stride -> 128 slots span >= 1.0 s even at 500..1000 Hz
const LIVENESS_MIN_DISP_M: f64 = 0.015; // 1.5 cm optical displacement above stationary noise floor
const LIVENESS_MIN_SYNTH_DISP_M: f64 = 0.005; // 0.5 cm synthetic FK floor (supports up to 3..4x short arm config)
const LIVENESS_MIN_COS_SIM: f64 = 0.70; // <= 45 deg directional alignment
const LIVENESS_MIN_SCALE_RATIO: f64 = 0.25;
const LIVENESS_MAX_SCALE_RATIO: f64 = 4.0;
const CALIBRATION_MIN_SAMPLES: usize = 3;
const CALIBRATION_MIN_SPAN_NS: u64 = 50_000_000;
const CALIBRATION_MAX_PAIR_DT_NS: u64 = 50_000_000; // 50 ms
const CALIBRATION_MAX_DISPERSION_POS_M: f64 = 0.02;
const CALIBRATION_MAX_DISPERSION_RAD: f64 = 5.0_f64 * std::f64::consts::PI / 180.0;
const CALIBRATION_MAX_OFFSET_M: f64 = 0.50;
const SELF_CHECK_REQUIRED_SAMPLES: u8 = 3;
const SELF_CHECK_MAX_MISMATCHES: u8 = 3;
const SELF_CHECK_POS_EPS_M: f64 = 0.015;
const SELF_CHECK_ROT_EPS_RAD: f64 = 3.0_f64 * std::f64::consts::PI / 180.0;
const MAX_HANDOVER_SPEED_MPS: f64 = 3.0;
const MAX_HANDOVER_ANG_SPEED_RADPS: f64 = 8.0;
const MIN_HANDOVER_SECS: f64 = 0.08;
const MAX_HANDOVER_SECS: f64 = 0.25;
const MAX_LINEAR_VEL_MPS: f64 = 12.0;
const MAX_ANGULAR_VEL_RADPS: f64 = 40.0;
const STATUS_HEARTBEAT_NS: u64 = 500_000_000; // 2 Hz

/// Returns the shared OS monotonic timestamp in nanoseconds (`CLOCK_MONOTONIC` on Unix,
/// `QueryPerformanceCounter` scaled to nanoseconds on Windows).
#[must_use]
pub fn os_monotonic_ns() -> u64 {
    #[cfg(unix)]
    {
        #[repr(C)]
        struct Timespec {
            tv_sec: i64,
            tv_nsec: i64,
        }
        #[cfg(any(target_os = "macos", target_os = "ios"))]
        const CLOCK_ID: i32 = 6;
        #[cfg(not(any(target_os = "macos", target_os = "ios")))]
        const CLOCK_ID: i32 = 1;

        unsafe extern "C" {
            fn clock_gettime(clk_id: i32, tp: *mut Timespec) -> i32;
        }
        let mut ts = Timespec {
            tv_sec: 0,
            tv_nsec: 0,
        };
        // SAFETY: `ts` is a valid aligned stack `timespec` struct matching the platform ABI.
        let rc = unsafe { clock_gettime(CLOCK_ID, &raw mut ts) };
        if rc == 0 && ts.tv_sec >= 0 && ts.tv_nsec >= 0 {
            return (ts.tv_sec as u64)
                .saturating_mul(1_000_000_000)
                .saturating_add(ts.tv_nsec as u64);
        }
        0
    }
    #[cfg(windows)]
    {
        unsafe extern "system" {
            fn QueryPerformanceCounter(lp_performance_count: *mut i64) -> i32;
            fn QueryPerformanceFrequency(lp_frequency: *mut i64) -> i32;
        }
        let mut counter = 0i64;
        let mut freq = 0i64;
        // SAFETY: Both pointers reference valid aligned stack `i64` variables.
        let ok_c = unsafe { QueryPerformanceCounter(&raw mut counter) };
        // SAFETY: Same as above.
        let ok_f = unsafe { QueryPerformanceFrequency(&raw mut freq) };
        if ok_c != 0 && ok_f != 0 && counter >= 0 && freq > 0 {
            return ((counter as u128).saturating_mul(1_000_000_000) / (freq as u128)) as u64;
        }
        0
    }
    #[cfg(not(any(unix, windows)))]
    {
        0
    }
}

/// Submission encoding strategy for synthetic controller poses.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum SubmissionStrategy {
    /// Strategy A (default): Standing-space submission (`W = U`, `H = I`, `shouldApplyHeadModel = false`).
    #[default]
    StandingSpace,
    /// Strategy B (opt-in runtime profile): preserve validated native `(W, H)` with exact inverse.
    PreserveNativeFrame,
}

/// Active OpenVR controller candidate selected during `RunFrame`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ControllerCandidate {
    /// `0` = Left, `1` = Right.
    pub side: usize,
    pub device_index: u32,
    pub serial: String,
    pub connected: bool,
}

/// Native pre-hook `DriverPose_t` sample captured in the mailbox.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NativePoseSample {
    pub device_index: u32,
    pub seq: u64,
    pub rx_ns: u64,
    pub pose: FullDriverPose,
}

/// Solved hand bone input delivered from `SkeletonUpdate`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HandBoneSample {
    pub pose: RigidPose,
    pub vel: Option<Vec3>,
    pub ang_vel: Option<Vec3>,
    pub pose_sequence: u64,
    pub calibration_generation: u64,
    pub solved_at_ns: u64,
    pub fallback_revision: u64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct ArmAnchorSample {
    pub shoulder_pos: Vec3,
    pub elbow_pos: Vec3,
    pub wrist_pos: Vec3,
    pub upper_arm_rot: Quat,
    pub lower_arm_rot: Quat,
    pub upper_arm_length_m: f64,
    pub lower_arm_length_m: f64,
    pub direct_obs_mask: u8,
    pub max_arm_obs_age_ms: u16,
    pub pose_sequence: u64,
    pub calibration_generation: u64,
    pub solved_at_ns: u64,
    pub fallback_revision: u64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct SynchronizedArmAnchor {
    pair_time_ns: u64,
    native_seq: u64,
    arm_seq: u64,
    native_standing: RigidPose,
    native_vel_standing: Vec3,
    native_ang_vel_standing: Vec3,
    wrist_pos: Vec3,
    elbow_pos: Vec3,
    shoulder_pos: Vec3,
    upper_arm_rot: Quat,
    lower_arm_rot: Quat,
    upper_arm_length_m: f64,
    lower_arm_length_m: f64,
    direct_obs_mask: u8,
}

#[derive(Debug, Clone)]
struct TwoImuOutageState {
    anchor_t0_ns: u64,
    deadline_ns: u64,
    c_t0: Vec3,
    w_t0: Vec3,
    q_c_ori0: Quat,
    q_f_ori0: Quat,
    grip_lever_local: Vec3,
    prev_synth_pose: Option<(u64, RigidPose)>,
    entry_reason: FallbackHandReason,
}

/// Carries a standing-space controller grip by wrist displacement and forearm rotation.
#[must_use]
pub fn compute_two_imu_anchored_pose(
    controller_t0: RigidPose,
    wrist_t0: Vec3,
    forearm_t0: Quat,
    grip_lever_local: Vec3,
    wrist: Vec3,
    forearm: Quat,
    live_native_rot: Option<Quat>,
) -> Option<RigidPose> {
    let rot =
        quat_normalize(live_native_rot.unwrap_or_else(|| {
            quat_mul(quat_mul(forearm, quat_inv(forearm_t0)), controller_t0.rot)
        }))?;
    let lever_delta = vec3_sub(
        quat_rotate(rot, grip_lever_local),
        quat_rotate(controller_t0.rot, grip_lever_local),
    );
    let pos = vec3_add(
        vec3_add(controller_t0.pos, vec3_sub(wrist, wrist_t0)),
        lever_delta,
    );
    Some(RigidPose { pos, rot })
}

struct SyntheticTarget {
    pose: RigidPose,
    vel: Option<Vec3>,
    ang_vel: Option<Vec3>,
    solved_at_ns: u64,
}

/// Pose submission produced by `FallbackEngine::step` for `RunFrame` to submit outside all locks.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ControllerPoseSubmission {
    pub device_index: u32,
    pub pose: FullDriverPose,
}

/// Source-based feeder sample derived from pre-hook native telemetry (never synthetic).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FeederNativeOverride {
    pub seq: u64,
    pub retrieved_at_ns: u64,
    pub device_is_connected: bool,
    pub pose_is_valid: bool,
    pub tracking_result: i32,
    pub pos_raw: [f32; 3],
    pub rot_raw_xyzw: [f32; 4],
    pub vel_raw: [f32; 3],
    pub ang_vel_raw: [f32; 3],
}

/// Moving-target decaying-error handover curve (`s = clamp((t - t0)/T, 0, 1)`).
#[derive(Debug, Clone, Copy, PartialEq)]
struct HandoverCurve {
    t0_ns: u64,
    duration_s: f64,
    c0: Vec3,
    phi0: Vec3,
}

impl HandoverCurve {
    fn start(
        t0_ns: u64,
        prev_pose: RigidPose,
        target_pose: RigidPose,
        interpolation_enabled: bool,
        max_range_m: f64,
    ) -> Option<Self> {
        if !interpolation_enabled {
            return None;
        }
        let c0 = vec3_sub(prev_pose.pos, target_pose.pos);
        let dist = vec3_norm(c0);
        if dist > max_range_m {
            return None;
        }
        let q_err = quat_mul(prev_pose.rot, quat_inv(target_pose.rot));
        let phi0 = quat_log_so3(q_err);
        let ang = vec3_norm(phi0);
        let duration_s = (1.5 * dist / MAX_HANDOVER_SPEED_MPS)
            .max(1.5 * ang / MAX_HANDOVER_ANG_SPEED_RADPS)
            .clamp(MIN_HANDOVER_SECS, MAX_HANDOVER_SECS);
        Some(Self {
            t0_ns,
            duration_s,
            c0,
            phi0,
        })
    }

    /// Evaluates `(pose, vel, ang_vel, finished)` along the moving target `target`.
    fn evaluate(
        &self,
        now_ns: u64,
        target_pose: RigidPose,
        target_vel: Option<Vec3>,
        target_ang_vel: Option<Vec3>,
    ) -> (RigidPose, Vec3, Vec3, bool) {
        let elapsed_s = now_ns.saturating_sub(self.t0_ns) as f64 * 1e-9;
        let s = (elapsed_s / self.duration_s).clamp(0.0, 1.0);
        let finished = s >= 1.0;
        let g = 1.0 - 3.0 * s * s + 2.0 * s * s * s;
        let g_dot = if finished {
            0.0
        } else {
            (-6.0 * s * (1.0 - s)) / self.duration_s
        };
        let e = quat_exp_so3(vec3_scale(self.phi0, g));
        let pos = vec3_add(target_pose.pos, vec3_scale(self.c0, g));
        let rot = quat_normalize(quat_mul(e, target_pose.rot)).unwrap_or(target_pose.rot);
        let vel = match target_vel {
            Some(v_l) => vec3_clamp_norm(
                vec3_add(v_l, vec3_scale(self.c0, g_dot)),
                MAX_LINEAR_VEL_MPS,
            ),
            None => [0.0; 3],
        };
        let ang_vel = match target_ang_vel {
            Some(w_l) => vec3_clamp_norm(
                vec3_add(vec3_scale(self.phi0, g_dot), quat_rotate(e, w_l)),
                MAX_ANGULAR_VEL_RADPS,
            ),
            None => [0.0; 3],
        };
        (RigidPose { pos, rot }, vel, ang_vel, finished)
    }
}

#[derive(Debug, Clone, Copy)]
struct CalibrationSample {
    offset: RigidPose,
    native_seq: u64,
    bone_seq: u64,
    pair_time_ns: u64,
}

#[derive(Debug, Clone, Default)]
struct HandState {
    candidate_index: Option<u32>,
    candidate_serial: Option<String>,
    candidate_connected: bool,
    state: FallbackHandState,
    reason: FallbackHandReason,
    raw_tainted: bool,
    last_override_native_seq: u64,
    self_check_verified_count: u8,
    self_check_mismatch_count: u8,
    self_check_verified: bool,
    self_check_last_seq: u64,
    last_native: Option<NativePoseSample>,
    last_native_decoded: Option<DecodedRawPose>,
    last_native_submitted_seq: u64,
    last_bone: Option<HandBoneSample>,
    last_arm_anchor: Option<ArmAnchorSample>,
    healthy_anchor_history: VecDeque<SynchronizedArmAnchor>,
    active_mode: FallbackActiveMode,
    reduced_source_epoch: u64,
    two_imu_outage: Option<TwoImuOutageState>,
    two_imu_outage_consumed: bool,
    calibration_samples: Vec<CalibrationSample>,
    calibrated_key: Option<(u64, u64, u64, u64)>,
    offset: Option<RigidPose>,
    override_needs_liveness: bool,
    override_frozen_diverged: bool,
    override_entry_native_ref_raw: Option<Vec3>,
    override_entry_synth_pos: Option<Vec3>,
    override_entry_divergence_m: f64,
    override_max_synth_excursion_m: f64,
    override_max_divergence_m: f64,
    last_fresh_native_synth_pos: Option<Vec3>,
    last_fresh_native_div_m: Option<f64>,
    divergence_since_ns: Option<u64>,
    frozen_watch_native_pos: Option<Vec3>,
    frozen_watch_synth_pos: Option<Vec3>,
    healthy_streak: u8,
    healthy_streak_start_ns: Option<u64>,
    healthy_streak_anchor_raw: Option<Vec3>,
    last_healthy_rx_ns: Option<u64>,
    liveness_history: VecDeque<(u64, Vec3, Vec3)>,
    recovery_proven_until_ns: Option<u64>,
    transition: Option<HandoverCurve>,
    last_emitted_standing: Option<RigidPose>,
    last_emitted_quat: Option<Quat>,
    last_divergence_m: Option<f32>,
    revocation_pending: bool,
}

impl HandState {
    fn intercepts_loss(&self) -> bool {
        self.state == FallbackHandState::Armed
            && self.offset.is_some()
            && self.active_mode != FallbackActiveMode::TwoImuAnchored
    }

    fn reduced_chain(
        &self,
        elig: &FallbackEligibilityUpdateData,
        side: usize,
    ) -> Option<ReducedHandEligibility> {
        let (full, reduced) = if side == 0 {
            (elig.left, elig.left_reduced)
        } else {
            (elig.right, elig.right_reduced)
        };
        if full.availability == FallbackAvailability::Ready
            && (self.offset.is_some() || full.calibration_ticket.is_some())
        {
            return None;
        }
        reduced.filter(|r| {
            r.chain_tier == FallbackChainTier::TwoImuArm
                && r.availability == FallbackAvailability::Ready
        })
    }

    fn pair_arm(&mut self, arm: ArmAnchorSample, universe: UniverseTranslation) {
        let (Some(native), Some(decoded)) = (self.last_native, self.last_native_decoded) else {
            return;
        };
        let Some(time) = native.pose.represented_time_ns(native.rx_ns) else {
            return;
        };
        if time.abs_diff(arm.solved_at_ns) > ANCHOR_PAIR_MAX_DT_NS
            || self.healthy_anchor_history.back().is_some_and(|prev| {
                native.seq <= prev.native_seq || arm.pose_sequence <= prev.arm_seq
            })
        {
            return;
        }
        if self.healthy_anchor_history.len() == HEALTHY_ANCHOR_HISTORY_CAP {
            self.healthy_anchor_history.pop_front();
        }
        self.healthy_anchor_history
            .push_back(SynchronizedArmAnchor {
                pair_time_ns: time.min(arm.solved_at_ns),
                native_seq: native.seq,
                arm_seq: arm.pose_sequence,
                native_standing: universe.raw_to_standing_pose(decoded.pose.pos, decoded.pose.rot),
                native_vel_standing: universe.raw_to_standing_vec(decoded.vel_raw),
                native_ang_vel_standing: universe.raw_to_standing_vec(decoded.ang_vel_raw),
                wrist_pos: arm.wrist_pos,
                elbow_pos: arm.elbow_pos,
                shoulder_pos: arm.shoulder_pos,
                upper_arm_rot: arm.upper_arm_rot,
                lower_arm_rot: arm.lower_arm_rot,
                upper_arm_length_m: arm.upper_arm_length_m,
                lower_arm_length_m: arm.lower_arm_length_m,
                direct_obs_mask: arm.direct_obs_mask,
            });
        self.two_imu_outage_consumed = false;
    }

    fn stop_two_imu(&mut self, reason: FallbackHandReason) {
        self.revocation_pending |= self.is_suppressing_native();
        self.two_imu_outage_consumed |= self.two_imu_outage.take().is_some()
            || matches!(
                reason,
                FallbackHandReason::BudgetExhausted | FallbackHandReason::NoController
            );
        self.healthy_anchor_history.clear();
        self.transition = None;
        self.active_mode = FallbackActiveMode::None;
        self.state = if reason == FallbackHandReason::NoController {
            FallbackHandState::Unavailable
        } else {
            FallbackHandState::Suspended
        };
        self.reason = reason;
    }

    fn step_two_imu(
        &mut self,
        now_ns: u64,
        universe: UniverseTranslation,
        elig: &FallbackEligibilityUpdateData,
        reduced: ReducedHandEligibility,
        new_native: bool,
        send_velocity: bool,
    ) -> Option<SyntheticTarget> {
        let Some(native) = self
            .last_native
            .filter(|n| n.pose.device_is_connected && self.candidate_connected)
        else {
            self.stop_two_imu(FallbackHandReason::NoController);
            return None;
        };
        if self
            .two_imu_outage
            .as_ref()
            .is_some_and(|o| now_ns >= o.deadline_ns)
        {
            self.stop_two_imu(FallbackHandReason::BudgetExhausted);
            return None;
        }
        let Some(arm) = self.last_arm_anchor.filter(|arm| {
            arm.fallback_revision == elig.revision
                && arm.calibration_generation == elig.calibration_generation
                && arm.pose_sequence >= elig.effective_from_pose_sequence
                && now_ns.saturating_sub(arm.solved_at_ns) <= SYNTHETIC_MAX_AGE_NS
                && arm.direct_obs_mask & ARM_BITS == ARM_BITS
        }) else {
            self.stop_two_imu(FallbackHandReason::SourceStale);
            return None;
        };
        let loss = if !native.pose.pose_is_valid
            || native.pose.tracking_result != TRACKING_RESULT_RUNNING_OK
        {
            Some(FallbackHandReason::TrackingLost)
        } else if now_ns.saturating_sub(native.rx_ns) >= STALL_TIMEOUT_NS {
            Some(FallbackHandReason::Stalled)
        } else {
            None
        };
        let entering = self.two_imu_outage.is_none();
        if entering {
            while self
                .healthy_anchor_history
                .front()
                .is_some_and(|p| now_ns.saturating_sub(p.pair_time_ns) > HEALTHY_ANCHOR_MAX_AGE_NS)
            {
                self.healthy_anchor_history.pop_front();
            }
            if loss.is_none() && native.seq > self.last_override_native_seq {
                self.pair_arm(arm, universe);
            }
            if self.two_imu_outage_consumed {
                self.stop_two_imu(FallbackHandReason::BudgetExhausted);
                return None;
            }
            let Some(pair) = self.healthy_anchor_history.back() else {
                self.state = FallbackHandState::Unavailable;
                self.reason = FallbackHandReason::SourceStale;
                self.active_mode = FallbackActiveMode::None;
                return None;
            };
            self.active_mode = FallbackActiveMode::TwoImuAnchored;
            self.state = FallbackHandState::Armed;
            self.reason = FallbackHandReason::None;
            let reason = loss?;
            let budget = if reduced.has_torso_observation {
                TWO_IMU_BUDGET_WITH_TORSO_NS
            } else {
                TWO_IMU_BUDGET_HEAD_ONLY_NS
            };
            let deadline_ns = pair.pair_time_ns.saturating_add(budget);
            if now_ns >= deadline_ns {
                self.stop_two_imu(FallbackHandReason::BudgetExhausted);
                return None;
            }
            let controller = pair.native_standing;
            self.two_imu_outage = Some(TwoImuOutageState {
                anchor_t0_ns: pair.pair_time_ns,
                deadline_ns,
                c_t0: controller.pos,
                w_t0: pair.wrist_pos,
                q_c_ori0: controller.rot,
                q_f_ori0: pair.lower_arm_rot,
                grip_lever_local: quat_rotate(
                    quat_inv(controller.rot),
                    vec3_sub(controller.pos, pair.wrist_pos),
                ),
                prev_synth_pose: None,
                entry_reason: reason,
            });
        }
        let outage = self.two_imu_outage.as_mut()?;
        let restart = self.state == FallbackHandState::Recovering && loss.is_some();
        if restart && let Some(prev) = self.last_emitted_standing {
            outage.c_t0 = prev.pos;
            outage.q_c_ori0 = prev.rot;
            outage.w_t0 = arm.wrist_pos;
            outage.q_f_ori0 = arm.lower_arm_rot;
            outage.prev_synth_pose = None;
        }
        let mut pose = compute_two_imu_anchored_pose(
            RigidPose {
                pos: outage.c_t0,
                rot: outage.q_c_ori0,
            },
            outage.w_t0,
            outage.q_f_ori0,
            outage.grip_lever_local,
            arm.wrist_pos,
            arm.lower_arm_rot,
            None,
        )?;
        if let Some(prev) = self.last_emitted_quat {
            pose.rot = quat_canonical_hemisphere(pose.rot, prev);
        }
        let mut target = SyntheticTarget {
            pose,
            vel: None,
            ang_vel: None,
            solved_at_ns: arm.solved_at_ns,
        };
        if send_velocity
            && let Some((t, prev)) = outage.prev_synth_pose
            && arm.solved_at_ns > t
        {
            let hz = 1e9 / (arm.solved_at_ns - t) as f64;
            target.vel = Some(vec3_clamp_norm(
                vec3_scale(vec3_sub(pose.pos, prev.pos), hz),
                MAX_LINEAR_VEL_MPS,
            ));
            let delta = quat_log_so3(quat_mul(pose.rot, quat_inv(prev.rot)));
            target.ang_vel = Some(vec3_clamp_norm(
                vec3_scale(delta, hz),
                MAX_ANGULAR_VEL_RADPS,
            ));
        }
        if arm.solved_at_ns >= outage.anchor_t0_ns {
            outage.prev_synth_pose = Some((arm.solved_at_ns, pose));
        }
        let blend = |target| {
            HandoverCurve::start(
                now_ns,
                self.last_emitted_standing.unwrap_or(target),
                target,
                elig.interpolation,
                f64::from(elig.interpolation_range_m),
            )
        };
        if entering || restart {
            self.transition = blend(pose);
            self.state = FallbackHandState::Overriding;
            self.reason = loss.unwrap_or(outage.entry_reason);
        }
        if loss.is_some() {
            self.healthy_streak = 0;
            self.healthy_streak_start_ns = None;
            self.last_healthy_rx_ns = None;
        } else if new_native && self.state == FallbackHandState::Overriding {
            if self
                .last_healthy_rx_ns
                .is_none_or(|prev| native.rx_ns.saturating_sub(prev) > RECOVERY_MAX_GAP_NS)
            {
                self.healthy_streak = 0;
                self.healthy_streak_start_ns = Some(native.rx_ns);
            }
            self.last_healthy_rx_ns = Some(native.rx_ns);
            self.healthy_streak = self.healthy_streak.saturating_add(1);
            if self.healthy_streak >= RECOVERY_MIN_FRAMES
                && self
                    .healthy_streak_start_ns
                    .is_some_and(|start| native.rx_ns.saturating_sub(start) >= RECOVERY_MIN_SPAN_NS)
                && let Some(decoded) = self.last_native_decoded
            {
                self.transition =
                    blend(universe.raw_to_standing_pose(decoded.pose.pos, decoded.pose.rot));
                self.state = FallbackHandState::Recovering;
                self.reason = FallbackHandReason::None;
            }
        }
        Some(target)
    }

    fn reset_calibration(&mut self) {
        self.offset = None;
        self.calibrated_key = None;
        self.reset_runtime_tracking();
    }

    fn reset_runtime_tracking(&mut self) {
        self.active_mode = FallbackActiveMode::None;
        self.healthy_anchor_history.clear();
        self.two_imu_outage = None;
        self.two_imu_outage_consumed = false;
        self.last_arm_anchor = None;
        self.calibration_samples.clear();
        self.override_needs_liveness = false;
        self.override_frozen_diverged = false;
        self.override_entry_native_ref_raw = None;
        self.override_entry_synth_pos = None;
        self.override_entry_divergence_m = 0.0;
        self.override_max_synth_excursion_m = 0.0;
        self.override_max_divergence_m = 0.0;
        self.last_fresh_native_synth_pos = None;
        self.last_fresh_native_div_m = None;
        self.divergence_since_ns = None;
        self.frozen_watch_native_pos = None;
        self.frozen_watch_synth_pos = None;
        self.healthy_streak = 0;
        self.healthy_streak_start_ns = None;
        self.healthy_streak_anchor_raw = None;
        self.last_healthy_rx_ns = None;
        self.liveness_history.clear();
        self.recovery_proven_until_ns = None;
        self.transition = None;
        self.last_divergence_m = None;
    }

    fn reset_self_check(&mut self) {
        self.self_check_verified_count = 0;
        self.self_check_mismatch_count = 0;
        self.self_check_verified = false;
        self.self_check_last_seq = 0;
    }

    fn is_suppressing_native(&self) -> bool {
        matches!(
            self.state,
            FallbackHandState::Overriding | FallbackHandState::Recovering
        )
    }

    fn compute_synthetic(
        &self,
        bone: &HandBoneSample,
    ) -> Option<(RigidPose, Option<Vec3>, Option<Vec3>)> {
        let off = self.offset?;
        let mut rot = quat_normalize(quat_mul(bone.pose.rot, off.rot))?;
        if let Some(prev) = self.last_emitted_quat {
            rot = quat_canonical_hemisphere(rot, prev);
        }
        let lever = quat_rotate(bone.pose.rot, off.pos);
        let pos = vec3_add(bone.pose.pos, lever);
        let (vel, ang_vel) = match (bone.vel, bone.ang_vel) {
            (Some(v_b), Some(w_b)) => {
                let v_c =
                    vec3_clamp_norm(vec3_add(v_b, vec3_cross(w_b, lever)), MAX_LINEAR_VEL_MPS);
                let w_c = vec3_clamp_norm(w_b, MAX_ANGULAR_VEL_RADPS);
                (Some(v_c), Some(w_c))
            }
            (Some(v_b), None) => (Some(vec3_clamp_norm(v_b, MAX_LINEAR_VEL_MPS)), None),
            (None, Some(w_b)) => (None, Some(vec3_clamp_norm(w_b, MAX_ANGULAR_VEL_RADPS))),
            (None, None) => (None, None),
        };
        Some((RigidPose { pos, rot }, vel, ang_vel))
    }
}

/// Complete pure-Rust controller tracking fallback engine.
#[derive(Debug)]
pub struct FallbackEngine {
    strategy: SubmissionStrategy,
    hook_status: FallbackHookStatus,
    negotiated: bool,
    short_occlusion_negotiated: bool,
    send_velocity: bool,
    binding_revision: u64,
    universe_generation: u64,
    universe: Option<UniverseTranslation>,
    eligibility: Option<FallbackEligibilityUpdateData>,
    hands: [HandState; 2],
    pending_revocations: [Option<ControllerPoseSubmission>; 2],
    last_status_report_ns: u64,
    status_dirty: bool,
}

impl Default for FallbackEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl FallbackEngine {
    #[must_use]
    pub fn new() -> Self {
        Self {
            strategy: SubmissionStrategy::StandingSpace,
            hook_status: FallbackHookStatus::Disabled,
            negotiated: false,
            short_occlusion_negotiated: false,
            send_velocity: false,
            binding_revision: 0,
            universe_generation: 0,
            universe: None,
            eligibility: None,
            hands: [HandState::default(), HandState::default()],
            pending_revocations: [None; 2],
            last_status_report_ns: 0,
            status_dirty: false,
        }
    }

    pub fn set_strategy(&mut self, strategy: SubmissionStrategy) {
        self.strategy = strategy;
    }

    pub fn set_negotiated(&mut self, negotiated: bool) {
        if self.negotiated != negotiated {
            self.negotiated = negotiated;
            if !negotiated {
                self.on_disconnected();
            }
            self.status_dirty = true;
        }
    }

    pub(crate) fn set_short_occlusion_negotiated(&mut self, enabled: bool) {
        if self.short_occlusion_negotiated && !enabled {
            for hand in &mut self.hands {
                if hand.active_mode == FallbackActiveMode::TwoImuAnchored {
                    hand.revocation_pending |= hand.is_suppressing_native();
                    hand.reset_runtime_tracking();
                    hand.state = FallbackHandState::Unavailable;
                }
            }
            self.status_dirty = true;
        }
        self.short_occlusion_negotiated = enabled;
    }

    #[must_use]
    pub const fn is_short_occlusion_negotiated(&self) -> bool {
        self.short_occlusion_negotiated
    }

    pub(crate) fn set_send_velocity(&mut self, enabled: bool) {
        self.send_velocity = enabled;
    }

    pub(crate) fn on_arm_anchor(&mut self, side: usize, sample: ArmAnchorSample) {
        if let Some(hand) = self.hands.get_mut(side)
            && hand
                .last_arm_anchor
                .is_none_or(|prev| sample.pose_sequence > prev.pose_sequence)
        {
            hand.last_arm_anchor = Some(sample);
        }
    }

    pub fn set_hook_status(&mut self, status: FallbackHookStatus) {
        if self.hook_status != status {
            self.hook_status = status;
            if status != FallbackHookStatus::Active {
                for hand in &mut self.hands {
                    if matches!(
                        hand.state,
                        FallbackHandState::Overriding | FallbackHandState::Recovering
                    ) {
                        hand.revocation_pending = true;
                    } else if !hand.revocation_pending {
                        hand.raw_tainted = false;
                    }
                    hand.reset_runtime_tracking();
                    hand.state = FallbackHandState::Unavailable;
                }
            }
            self.status_dirty = true;
        }
    }

    #[must_use]
    pub const fn hook_status(&self) -> FallbackHookStatus {
        self.hook_status
    }

    #[must_use]
    pub fn has_idle_fast_path(&self) -> bool {
        !self.is_fallback_enabled()
            && self.hook_status == FallbackHookStatus::Disabled
            && !self.status_dirty
            && !self.has_pending_revocations()
            && self.hands[0].candidate_index.is_none()
            && self.hands[1].candidate_index.is_none()
    }

    #[must_use]
    pub fn has_pending_revocations(&self) -> bool {
        self.pending_revocations.iter().any(Option::is_some)
            || self
                .hands
                .iter()
                .any(|h| h.revocation_pending || h.is_suppressing_native())
    }

    #[must_use]
    pub const fn is_fallback_enabled(&self) -> bool {
        self.negotiated
            && match self.eligibility {
                Some(elig) => elig.fallback_enabled,
                None => false,
            }
    }

    pub(crate) fn tracking_paused(&self) -> bool {
        self.is_fallback_enabled() && self.eligibility.is_some_and(|e| e.tracking_paused)
    }

    /// Suppresses virtual hand tracker registration/output for BOTH hands immediately whenever
    /// Controller Tracking Fallback is enabled so `human://LEFT_HAND` / `human://RIGHT_HAND`
    /// can never hijack physical controller roles or controls in SteamVR.
    #[must_use]
    pub fn is_virtual_hand_suppressed(&self, side: usize) -> bool {
        side < 2 && self.is_fallback_enabled()
    }

    /// Returns per-side flags indicating whether the C++ hook should suppress synchronous
    /// native pose forwarding (active during `Overriding` and `Recovering`).
    #[must_use]
    pub fn suppress_native_sides(&self) -> [bool; 2] {
        std::array::from_fn(|side| {
            let hand = &self.hands[side];
            self.pending_revocations[side].is_some()
                || hand.revocation_pending
                || hand.is_suppressing_native()
        })
    }

    /// Returns per-side flags indicating whether the C++ hook should immediately intercept
    /// native tracking-loss or disconnect frames on `Armed` hands before `RunFrame` runs.
    #[must_use]
    pub fn intercept_loss_sides(&self) -> [bool; 2] {
        std::array::from_fn(|side| self.hands[side].intercepts_loss())
    }

    #[must_use]
    pub fn managed_device_indices(&self) -> [Option<u32>; 2] {
        std::array::from_fn(|side| {
            self.pending_revocations[side]
                .map(|sub| sub.device_index)
                .or(self.hands[side].candidate_index)
        })
    }

    pub(crate) fn connected_controller_indices(&self) -> [Option<u32>; 2] {
        self.hands
            .each_ref()
            .map(|hand| hand.candidate_index.filter(|_| hand.candidate_connected))
    }

    #[must_use]
    pub fn is_slot_tainted_or_managed(&self, device_index: u32) -> bool {
        self.hands.iter().any(|h| {
            h.candidate_index == Some(device_index)
                && (h.raw_tainted || self.hook_status == FallbackHookStatus::Active)
        })
    }

    /// Updates standing universe transform; `None` marks space unknown and invalidates offsets.
    pub fn update_universe(&mut self, universe: Option<UniverseTranslation>) {
        if self.universe != universe {
            self.universe = universe;
            self.universe_generation = self.universe_generation.wrapping_add(1).max(1);
            for hand in &mut self.hands {
                if matches!(
                    hand.state,
                    FallbackHandState::Overriding | FallbackHandState::Recovering
                ) {
                    hand.revocation_pending = true;
                }
                hand.reset_calibration();
                hand.reset_self_check();
            }
            self.status_dirty = true;
        }
    }

    /// Clears fallback eligibility and revokes active overrides on server disconnect.
    /// Does NOT preserve external controller override across `keepOutputOnExit`.
    pub fn on_disconnected(&mut self) {
        self.short_occlusion_negotiated = false;
        self.send_velocity = false;
        self.eligibility = None;
        for hand in &mut self.hands {
            if matches!(
                hand.state,
                FallbackHandState::Overriding | FallbackHandState::Recovering
            ) {
                hand.revocation_pending = true;
            } else if !hand.revocation_pending {
                hand.raw_tainted = false;
            }
            hand.reset_calibration();
            hand.last_bone = None;
            hand.state = FallbackHandState::Unavailable;
            hand.reason = FallbackHandReason::None;
        }
        self.status_dirty = true;
    }

    /// Applies an authoritative `FallbackEligibilityUpdate` (kind 240) from the host.
    pub fn on_eligibility_update(&mut self, update: FallbackEligibilityUpdateData) {
        if let Some(prev) = self.eligibility
            && update.revision < prev.revision
        {
            return;
        }
        let thresholds_changed = self.eligibility.is_some_and(|prev| {
            prev.pose_deadzone_m != update.pose_deadzone_m
                || prev.interpolation_range_m != update.interpolation_range_m
        });
        let prev_hands = self.eligibility.map(|e| [e.left, e.right]);
        let new_hands = [update.left, update.right];
        for side in 0..2 {
            let source_changed =
                prev_hands.is_some_and(|p| p[side].source_epoch != new_hands[side].source_epoch);
            let hand = &mut self.hands[side];
            if thresholds_changed && hand.state == FallbackHandState::Armed {
                hand.divergence_since_ns = None;
                hand.frozen_watch_native_pos = None;
                hand.frozen_watch_synth_pos = None;
            }
            if prev_hands
                .is_some_and(|p| p[side].calibration_ticket != new_hands[side].calibration_ticket)
            {
                hand.calibration_samples.clear();
            }
            if source_changed || !update.fallback_enabled {
                hand.offset = None;
                hand.calibrated_key = None;
                hand.calibration_samples.clear();
            }
            let reduced = hand
                .reduced_chain(&update, side)
                .filter(|_| self.short_occlusion_negotiated);
            let epoch = reduced.map_or(0, |r| r.source_epoch);
            let switching = matches!(
                (hand.active_mode, reduced.is_some()),
                (FallbackActiveMode::TwoImuAnchored, false)
                    | (FallbackActiveMode::FullThreeImu, true)
            );
            let reduced_changed = reduced.is_some()
                && (epoch != hand.reduced_source_epoch
                    || self.eligibility.is_some_and(|prev| {
                        prev.calibration_generation != update.calibration_generation
                    }));
            hand.reduced_source_epoch = epoch;
            if !update.fallback_enabled
                || update.tracking_paused
                || switching
                || reduced_changed
                || (reduced.is_none()
                    && (source_changed
                        || new_hands[side].availability != FallbackAvailability::Ready))
            {
                hand.revocation_pending |= hand.is_suppressing_native();
                if !hand.revocation_pending {
                    hand.raw_tainted = false;
                }
                if hand.active_mode == FallbackActiveMode::TwoImuAnchored || reduced.is_some() {
                    hand.state = FallbackHandState::Unavailable;
                }
                hand.reset_runtime_tracking();
            }
        }
        self.eligibility = Some(update);
        self.status_dirty = true;
    }

    /// Consumes a solved hand bone sample from `SkeletonUpdate` (kind 9).
    pub fn on_hand_bone(&mut self, side: usize, sample: HandBoneSample) {
        let Some(hand) = self.hands.get_mut(side) else {
            return;
        };
        if hand
            .last_bone
            .is_some_and(|prev| sample.pose_sequence <= prev.pose_sequence)
        {
            return;
        }
        hand.last_bone = Some(sample);
    }

    /// Updates active physical controller candidates discovered during `RunFrame`.
    pub fn update_candidates(&mut self, candidates: &[ControllerCandidate]) {
        self.update_candidates_with_native(candidates, &[], 0);
    }

    /// Updates physical controller candidates while folding in any drained pre-hook native samples
    /// for outgoing slots so deactivation/removal never revokes a slot with a stale connected pose.
    pub fn update_candidates_with_native(
        &mut self,
        candidates: &[ControllerCandidate],
        pending_native: &[NativePoseSample],
        now_ns: u64,
    ) {
        let mut next: [Option<&ControllerCandidate>; 2] = [None, None];
        for cand in candidates {
            if let Some(slot) = next.get_mut(cand.side)
                && slot.is_none_or(|current| {
                    !current.connected
                        || (cand.connected
                            && self.hands[cand.side].candidate_index == Some(cand.device_index))
                })
            {
                *slot = Some(cand);
            }
        }
        let mut binding_changed = false;
        for (side, cand) in next.into_iter().enumerate() {
            let hand = &mut self.hands[side];
            let new_idx = cand.map(|c| c.device_index);
            let new_serial = cand.map(|c| c.serial.clone());
            let new_conn = cand.is_some_and(|c| c.connected);
            if hand.candidate_index != new_idx || hand.candidate_serial != new_serial {
                // Queue revocation for the OLD device_index BEFORE overwriting the binding so
                // removal never drops handback and replacement never revokes the wrong device.
                if (hand.is_suppressing_native() || hand.revocation_pending)
                    && let Some(old_idx) = hand.candidate_index
                {
                    let mut pending_for_old: Option<NativePoseSample> = None;
                    for &sample in pending_native {
                        if sample.device_index == old_idx {
                            let replace = match pending_for_old {
                                None => true,
                                Some(prev) => {
                                    !sample.pose.device_is_connected
                                        || (prev.pose.device_is_connected && sample.seq >= prev.seq)
                                }
                            };
                            if replace {
                                pending_for_old = Some(sample);
                            }
                        }
                    }
                    let latest = pending_for_old.or(hand.last_native);
                    let cand_still_connected = candidates
                        .iter()
                        .find(|c| c.device_index == old_idx)
                        .map(|c| c.connected);
                    let pose = if let Some(sample) = latest {
                        if !sample.pose.device_is_connected || cand_still_connected == Some(false) {
                            FullDriverPose {
                                device_is_connected: false,
                                pose_is_valid: false,
                                ..sample.pose
                            }
                        } else if sample.pose.pose_is_valid
                            && sample.pose.tracking_result == TRACKING_RESULT_RUNNING_OK
                            && (now_ns == 0
                                || now_ns.saturating_sub(sample.rx_ns) < STALL_TIMEOUT_NS)
                        {
                            if now_ns > 0 {
                                adjust_passthrough_time(sample.pose, sample.rx_ns, now_ns)
                            } else {
                                sample.pose
                            }
                        } else {
                            FullDriverPose {
                                tracking_result: TRACKING_RESULT_RUNNING_OUT_OF_RANGE,
                                pose_is_valid: false,
                                device_is_connected: cand_still_connected
                                    .unwrap_or(hand.candidate_connected),
                                ..FullDriverPose::default()
                            }
                        }
                    } else {
                        FullDriverPose {
                            tracking_result: TRACKING_RESULT_RUNNING_OUT_OF_RANGE,
                            pose_is_valid: false,
                            device_is_connected: cand_still_connected
                                .unwrap_or(hand.candidate_connected),
                            ..FullDriverPose::default()
                        }
                    };
                    self.pending_revocations[side] = Some(ControllerPoseSubmission {
                        device_index: old_idx,
                        pose,
                    });
                }
                hand.state = FallbackHandState::Unavailable;
                hand.reason = if new_idx.is_none() {
                    FallbackHandReason::NoController
                } else {
                    FallbackHandReason::None
                };
                hand.last_emitted_standing = None;
                hand.last_emitted_quat = None;
                hand.candidate_index = new_idx;
                hand.candidate_serial = new_serial;
                hand.candidate_connected = new_conn;
                hand.raw_tainted = false;
                hand.last_override_native_seq = 0;
                hand.revocation_pending = false;
                hand.last_native = None;
                hand.last_native_decoded = None;
                hand.last_native_submitted_seq = 0;
                hand.reset_calibration();
                hand.reset_self_check();
                binding_changed = true;
            } else {
                hand.candidate_connected = new_conn;
            }
        }
        if binding_changed {
            self.binding_revision = self.binding_revision.wrapping_add(1).max(1);
            self.status_dirty = true;
        }
    }

    /// Records a runtime self-check observation comparing an un-overridden native callback
    /// against `GetRawTrackedDevicePoses(0)` for the same device.
    pub fn observe_self_check(&mut self, side: usize, raw_pose: RigidPose) {
        let Some(hand) = self.hands.get_mut(side) else {
            return;
        };
        if hand.raw_tainted || hand.self_check_verified {
            return;
        }
        let Some(decoded) = hand.last_native_decoded else {
            return;
        };
        let Some(native) = hand.last_native else {
            return;
        };
        // Never count multiple 2 ms feeder polls against the same native callback sequence.
        if native.seq == hand.self_check_last_seq {
            return;
        }
        if !native.pose.device_is_connected
            || !native.pose.pose_is_valid
            || native.pose.tracking_result != TRACKING_RESULT_RUNNING_OK
        {
            return;
        }
        // Only evaluate low-motion windows so query timing jitter does not produce false mismatches.
        let speed = vec3_norm(decoded.vel_raw);
        let ang_speed = vec3_norm(decoded.ang_vel_raw);
        if speed > 0.25 || ang_speed > 0.8 {
            return;
        }
        hand.self_check_last_seq = native.seq;
        let pos_err = vec3_norm(vec3_sub(raw_pose.pos, decoded.pose.pos));
        let rot_err = quat_angle(raw_pose.rot, decoded.pose.rot);
        let pos_tol = SELF_CHECK_POS_EPS_M + speed * 0.015;
        let rot_tol = SELF_CHECK_ROT_EPS_RAD + ang_speed * 0.015;
        if pos_err <= pos_tol && rot_err <= rot_tol {
            hand.self_check_verified_count = hand.self_check_verified_count.saturating_add(1);
            hand.self_check_mismatch_count = 0;
            if hand.self_check_verified_count >= SELF_CHECK_REQUIRED_SAMPLES {
                hand.self_check_verified = true;
                self.status_dirty = true;
            }
        } else {
            hand.self_check_verified_count = 0;
            hand.self_check_mismatch_count = hand.self_check_mismatch_count.saturating_add(1);
            if hand.self_check_mismatch_count >= SELF_CHECK_MAX_MISMATCHES {
                hand.reason = FallbackHandReason::TransformMismatch;
                self.status_dirty = true;
            }
        }
    }

    /// Marks self-check verified directly (used in deterministic offline tests where raw matrix
    /// comparison has already been validated).
    #[cfg(test)]
    pub fn mark_self_check_verified_for_test(&mut self, side: usize) {
        self.hands[side].self_check_verified = true;
    }

    /// Ingests pre-hook native samples drained from the C++ mailbox, advances the per-hand
    /// state machines, and returns ordered pose submissions for `RunFrame` to invoke outside locks.
    pub fn step(
        &mut self,
        now_ns: u64,
        drained_native: &[NativePoseSample],
    ) -> Vec<ControllerPoseSubmission> {
        let mut new_samples: [Option<NativePoseSample>; 2] = [None, None];
        for &sample in drained_native {
            for side in 0..2 {
                if self.hands[side].candidate_index == Some(sample.device_index) {
                    // Priority: disconnect / invalid pose is never dropped behind an earlier normal pose.
                    let replace = match new_samples[side] {
                        None => true,
                        Some(prev) => {
                            !sample.pose.device_is_connected
                                || (prev.pose.device_is_connected && sample.seq >= prev.seq)
                        }
                    };
                    if replace {
                        new_samples[side] = Some(sample);
                    }
                }
            }
        }

        let mut submissions = Vec::new();
        for pending in &mut self.pending_revocations {
            if let Some(sub) = pending.take() {
                submissions.push(sub);
            }
        }
        for (side, sample) in new_samples.into_iter().enumerate() {
            if let Some(sub) = self.step_side(side, now_ns, sample) {
                submissions.push(sub);
            }
        }
        submissions
    }

    fn step_side(
        &mut self,
        side: usize,
        now_ns: u64,
        incoming: Option<NativePoseSample>,
    ) -> Option<ControllerPoseSubmission> {
        let prev_mode = self.hands[side].active_mode;
        let prev_state = self.hands[side].state;
        let prev_reason = self.hands[side].reason;
        let sub = self.step_side_inner(side, now_ns, incoming);
        if self.hands[side].state != prev_state
            || self.hands[side].reason != prev_reason
            || self.hands[side].active_mode != prev_mode
        {
            self.status_dirty = true;
        }
        sub
    }

    fn step_side_inner(
        &mut self,
        side: usize,
        now_ns: u64,
        incoming: Option<NativePoseSample>,
    ) -> Option<ControllerPoseSubmission> {
        let hand = &mut self.hands[side];
        let device_index = hand.candidate_index?;

        let was_armed_intercepting = hand.intercepts_loss();
        let new_native = incoming
            .is_some_and(|sample| hand.last_native.is_none_or(|prev| sample.seq > prev.seq));
        let mut incoming_loss_intercepted = false;

        if let Some(sample) = incoming {
            let prev_connected = hand.last_native.is_some_and(|n| n.pose.device_is_connected);
            let prev_decoded = hand.last_native_decoded;
            hand.last_native = Some(sample);
            hand.last_native_decoded = sample.pose.decode_raw_world();
            hand.candidate_connected = sample.pose.device_is_connected;

            let is_loss_frame = !sample.pose.device_is_connected
                || !sample.pose.pose_is_valid
                || sample.pose.tracking_result != TRACKING_RESULT_RUNNING_OK;
            if was_armed_intercepting && is_loss_frame {
                incoming_loss_intercepted = true;
            }

            // Detect discrete W/H step in native driver frame -> re-verify self-check & invalidate offset.
            if prev_connected
                && sample.pose.device_is_connected
                && let (Some(prev), Some(curr)) = (prev_decoded, hand.last_native_decoded)
            {
                let w_step = vec3_norm(vec3_sub(prev.t_w, curr.t_w)) > 1e-3
                    || quat_angle(prev.q_w, curr.q_w) > 1e-3;
                let h_step = vec3_norm(vec3_sub(prev.t_h, curr.t_h)) > 1e-3
                    || quat_angle(prev.q_h, curr.q_h) > 1e-3;
                if w_step || h_step {
                    hand.revocation_pending |= hand.is_suppressing_native();
                    hand.reset_calibration();
                    hand.reset_self_check();
                }
            }
        }

        let passthrough = |hand: &mut HandState, intercepted| {
            revoke_or_observe_passthrough(hand, device_index, now_ns, self.universe, intercepted)
        };

        // Check global enable / negotiation / hook / universe / eligibility gates.
        let Some(elig) = self.eligibility else {
            hand.revocation_pending |= hand.is_suppressing_native();
            hand.reset_runtime_tracking();
            hand.state = FallbackHandState::Unavailable;
            hand.reason = FallbackHandReason::None;
            return passthrough(hand, incoming_loss_intercepted);
        };
        let hand_elig = if side == 0 { elig.left } else { elig.right };
        let reduced = hand
            .reduced_chain(&elig, side)
            .filter(|_| self.short_occlusion_negotiated);
        if !self.negotiated
            || !elig.fallback_enabled
            || self.hook_status != FallbackHookStatus::Active
            || elig.tracking_paused
            || (hand_elig.availability != FallbackAvailability::Ready && reduced.is_none())
            || elig.binding_revision != self.binding_revision
        {
            hand.revocation_pending |= hand.is_suppressing_native();
            hand.reset_runtime_tracking();
            hand.state = if elig.tracking_paused {
                FallbackHandState::Suspended
            } else {
                FallbackHandState::Unavailable
            };
            hand.reason = FallbackHandReason::None;
            return passthrough(hand, incoming_loss_intercepted);
        }
        let Some(universe) = self.universe else {
            hand.revocation_pending |= hand.is_suppressing_native();
            hand.reset_runtime_tracking();
            hand.state = FallbackHandState::Unavailable;
            hand.reason = FallbackHandReason::SpaceUnknown;
            return passthrough(hand, incoming_loss_intercepted);
        };

        let native_sample = hand.last_native;
        let native_healthy_flags = native_sample.is_some_and(|n| {
            n.pose.device_is_connected
                && n.pose.pose_is_valid
                && n.pose.tracking_result == TRACKING_RESULT_RUNNING_OK
        });
        if (native_healthy_flags && hand.last_native_decoded.is_none())
            || (reduced.is_some()
                && native_sample
                    .is_some_and(|n| n.pose.device_is_connected && n.pose.has_transform_fault()))
        {
            hand.revocation_pending |= hand.is_suppressing_native();
            hand.reset_runtime_tracking();
            if native_sample.is_some_and(|n| n.pose.has_transform_fault()) {
                hand.reset_self_check();
            }
            hand.state = FallbackHandState::Checking;
            hand.reason = FallbackHandReason::TransformMismatch;
            return passthrough(hand, incoming_loss_intercepted);
        }

        // Self-check gate.
        if !hand.self_check_verified {
            hand.state = FallbackHandState::Checking;
            if hand.self_check_mismatch_count >= SELF_CHECK_MAX_MISMATCHES {
                hand.reason = FallbackHandReason::TransformMismatch;
            } else {
                hand.reason = FallbackHandReason::None;
            }
            return passthrough(hand, incoming_loss_intercepted);
        }

        if let Some(reduced) = reduced {
            let Some(target) = hand.step_two_imu(
                now_ns,
                universe,
                &elig,
                reduced,
                new_native,
                self.send_velocity,
            ) else {
                return passthrough(hand, incoming_loss_intercepted);
            };
            return Self::emit_target(
                hand,
                device_index,
                now_ns,
                universe,
                self.strategy,
                target,
                self.send_velocity,
            );
        }

        // Check fresh bone sample matching active eligibility revision.
        let fresh_bone = hand.last_bone.filter(|b| {
            b.fallback_revision == elig.revision
                && b.pose_sequence >= elig.effective_from_pose_sequence
                && now_ns.saturating_sub(b.solved_at_ns) <= SYNTHETIC_MAX_AGE_NS
        });

        // Attempt quasi-static calibration if a valid Full reset ticket is open.
        if let Some(ticket) = hand_elig.calibration_ticket
            && now_ns <= ticket.expires_at_ns
        {
            let key = (
                self.binding_revision,
                self.universe_generation,
                hand_elig.source_epoch,
                ticket.full_generation,
            );
            if hand.calibrated_key != Some(key) {
                if hand.offset.is_some() {
                    hand.revocation_pending |= hand.is_suppressing_native();
                    hand.reset_calibration();
                }
                hand.state = FallbackHandState::Pairing;
                hand.reason = FallbackHandReason::None;
                let samples = &mut hand.calibration_samples;
                if let Some(bone) = fresh_bone
                    && bone.calibration_generation == ticket.full_generation
                    && bone.solved_at_ns >= ticket.opened_at_ns
                    && let Some(native) = native_sample
                    && native_healthy_flags
                    && now_ns.saturating_sub(native.rx_ns) < STALL_TIMEOUT_NS
                    && let Some(native_rep_ns) = native.pose.represented_time_ns(native.rx_ns)
                    && native_rep_ns >= ticket.opened_at_ns
                    && let Some(decoded) = hand.last_native_decoded
                {
                    if samples.last().is_some_and(|last| {
                        native.seq <= last.native_seq || bone.pose_sequence <= last.bone_seq
                    }) {
                        return passthrough(hand, incoming_loss_intercepted);
                    }
                    let dt_ns = native_rep_ns.abs_diff(bone.solved_at_ns);
                    let speed = vec3_norm(decoded.vel_raw);
                    let ang_speed = vec3_norm(decoded.ang_vel_raw);
                    let dt_s = dt_ns as f64 * 1e-9;
                    let c_standing =
                        universe.raw_to_standing_pose(decoded.pose.pos, decoded.pose.rot);
                    if dt_ns <= CALIBRATION_MAX_PAIR_DT_NS
                        && speed <= 1.0
                        && ang_speed <= 4.0
                        && speed * dt_s <= 0.015
                        && ang_speed * dt_s <= 3.0_f64.to_radians()
                        && let Some(offset) = compute_rigid_offset(bone.pose, c_standing)
                        && vec3_norm(offset.pos) <= CALIBRATION_MAX_OFFSET_M
                    {
                        samples.push(CalibrationSample {
                            offset,
                            native_seq: native.seq,
                            bone_seq: bone.pose_sequence,
                            pair_time_ns: bone.solved_at_ns,
                        });
                        if samples.len() >= CALIBRATION_MIN_SAMPLES
                            && bone.solved_at_ns.saturating_sub(samples[0].pair_time_ns)
                                >= CALIBRATION_MIN_SPAN_NS
                        {
                            if let Some(avg_off) = validate_and_average_offsets(samples) {
                                hand.offset = Some(avg_off);
                                hand.calibrated_key = Some(key);
                                hand.reset_runtime_tracking();
                                hand.active_mode = FallbackActiveMode::FullThreeImu;
                                hand.frozen_watch_native_pos = Some(c_standing.pos);
                                hand.frozen_watch_synth_pos = Some(c_standing.pos);
                                hand.state = FallbackHandState::Armed;
                            } else {
                                samples.clear();
                            }
                        }
                    } else {
                        samples.clear();
                    }
                } else {
                    samples.clear();
                }
                return passthrough(hand, incoming_loss_intercepted);
            }
        }

        if hand.offset.is_none() {
            hand.state = if !hand.candidate_connected {
                hand.reason = FallbackHandReason::NoController;
                FallbackHandState::Unavailable
            } else {
                hand.reason = FallbackHandReason::None;
                FallbackHandState::NeedsFullReset
            };
            return passthrough(hand, incoming_loss_intercepted);
        }

        // If synthetic source went stale while overriding/recovering, revoke safely.
        let Some(bone) = fresh_bone else {
            if hand.is_suppressing_native() {
                hand.revocation_pending = true;
            }
            hand.reset_runtime_tracking();
            hand.state = FallbackHandState::Suspended;
            hand.reason = FallbackHandReason::SourceStale;
            return passthrough(hand, incoming_loss_intercepted);
        };

        let Some((synth_standing, synth_vel, synth_ang_vel)) = hand.compute_synthetic(&bone) else {
            return passthrough(hand, incoming_loss_intercepted);
        };

        hand.active_mode = FallbackActiveMode::FullThreeImu;
        let d_enter = f64::from(elig.pose_deadzone_m);
        let d_exit = (0.70 * d_enter).min(d_enter - 0.03).max(0.03);
        let max_range = f64::from(elig.interpolation_range_m);

        let native_stalled =
            native_sample.is_some_and(|n| now_ns.saturating_sub(n.rx_ns) >= STALL_TIMEOUT_NS);
        let native_standing = hand
            .last_native_decoded
            .map(|d| universe.raw_to_standing_pose(d.pose.pos, d.pose.rot));

        let divergence_m = native_standing.map(|n| vec3_norm(vec3_sub(synth_standing.pos, n.pos)));
        hand.last_divergence_m = divergence_m.map(|d| d as f32);

        // Update state machine: Armed <-> Overriding <-> Recovering.
        match hand.state {
            FallbackHandState::Armed
            | FallbackHandState::Suspended
            | FallbackHandState::Pairing
            | FallbackHandState::NeedsFullReset
            | FallbackHandState::Checking
            | FallbackHandState::Unavailable => {
                hand.state = FallbackHandState::Armed;
                hand.reason = FallbackHandReason::None;

                let hard_loss = native_sample.is_some() && !native_healthy_flags;
                let disconnected_loss = native_sample.is_some_and(|n| !n.pose.device_is_connected);

                // Track a standstill anchor on the native controller so static arm-length mismatch
                // never hijacks a live controller merely because the user paused hand movement.
                let mut native_frozen_while_synth_moved = false;
                if native_healthy_flags
                    && !native_stalled
                    && let Some(n_pose) = native_standing
                {
                    let native_moved = hand
                        .frozen_watch_native_pos
                        .is_none_or(|anchor_n| vec3_norm(vec3_sub(n_pose.pos, anchor_n)) > 0.02);
                    if native_moved {
                        hand.frozen_watch_native_pos = Some(n_pose.pos);
                        hand.frozen_watch_synth_pos = Some(synth_standing.pos);
                    } else if let Some(anchor_s) = hand.frozen_watch_synth_pos {
                        let synth_move_thresh = (0.5 * d_enter).max(0.08);
                        native_frozen_while_synth_moved =
                            vec3_norm(vec3_sub(synth_standing.pos, anchor_s)) >= synth_move_thresh;
                    }
                } else {
                    hand.frozen_watch_native_pos = None;
                    hand.frozen_watch_synth_pos = None;
                }

                let diverged_now = native_healthy_flags
                    && !native_stalled
                    && divergence_m.is_some_and(|d| d > d_enter);
                let mut diverged_confirmed = false;
                if diverged_now {
                    let since = *hand.divergence_since_ns.get_or_insert(now_ns);
                    if now_ns.saturating_sub(since) >= DIVERGENCE_CONFIRM_NS {
                        diverged_confirmed = true;
                    }
                } else {
                    hand.divergence_since_ns = None;
                }

                // Active-motion disagreement guard: if native is actively translating smoothly
                // rather than frozen, report diagnostic instead of stealing a live controller.
                let native_actively_moving = hand
                    .last_native_decoded
                    .is_some_and(|d| vec3_norm(d.vel_raw) > 0.35);
                let frozen_diverged = diverged_confirmed
                    && !native_actively_moving
                    && native_frozen_while_synth_moved;

                if hard_loss || native_stalled || frozen_diverged {
                    let prev_emitted = hand
                        .last_emitted_standing
                        .or(native_standing)
                        .unwrap_or(synth_standing);
                    hand.transition = HandoverCurve::start(
                        now_ns,
                        prev_emitted,
                        synth_standing,
                        elig.interpolation,
                        max_range,
                    );
                    hand.state = FallbackHandState::Overriding;
                    // Hard optical loss or explicit RF disconnect recovers cleanly on explicit
                    // reconnect without requiring extra liveness translation proof.
                    hand.override_needs_liveness =
                        !hard_loss && (native_stalled || frozen_diverged);
                    hand.override_frozen_diverged = !hard_loss && frozen_diverged;
                    let entry_synth = hand
                        .last_fresh_native_synth_pos
                        .unwrap_or(synth_standing.pos);
                    hand.override_entry_native_ref_raw =
                        hand.last_native_decoded.map(|d| d.ref_pos_raw);
                    hand.override_entry_synth_pos = Some(entry_synth);
                    hand.override_entry_divergence_m =
                        hand.last_fresh_native_div_m.or(divergence_m).unwrap_or(0.0);
                    hand.override_max_synth_excursion_m =
                        vec3_norm(vec3_sub(synth_standing.pos, entry_synth));
                    hand.override_max_divergence_m = divergence_m.unwrap_or(0.0);
                    hand.reason = if disconnected_loss || hard_loss {
                        FallbackHandReason::TrackingLost
                    } else if native_stalled {
                        FallbackHandReason::Stalled
                    } else {
                        FallbackHandReason::Diverged
                    };
                    hand.healthy_streak = 0;
                    hand.healthy_streak_start_ns = None;
                    hand.healthy_streak_anchor_raw = None;
                    hand.liveness_history.clear();
                    hand.recovery_proven_until_ns = None;
                } else {
                    if native_healthy_flags && !native_stalled {
                        hand.last_fresh_native_synth_pos = Some(synth_standing.pos);
                        hand.last_fresh_native_div_m = divergence_m;
                    }
                    if diverged_confirmed {
                        hand.reason = FallbackHandReason::NativeModelDisagreement;
                    }
                    return passthrough(hand, incoming_loss_intercepted);
                }
            }
            FallbackHandState::Overriding => {
                if let Some(d) = divergence_m {
                    hand.override_max_divergence_m = hand.override_max_divergence_m.max(d);
                }
                if let Some(s0) = hand.override_entry_synth_pos {
                    hand.override_max_synth_excursion_m = hand
                        .override_max_synth_excursion_m
                        .max(vec3_norm(vec3_sub(synth_standing.pos, s0)));
                }
                // An explicit disconnect arriving while already overriding via stall/divergence
                // clears the liveness requirement so subsequent reconnect recovers cleanly.
                if let Some(sample) = incoming {
                    if !sample.pose.device_is_connected {
                        hand.override_needs_liveness = false;
                        hand.override_frozen_diverged = false;
                        hand.reason = FallbackHandReason::TrackingLost;
                    }
                    if native_healthy_flags
                        && !native_stalled
                        && let Some(decoded) = hand.last_native_decoded
                    {
                        let gap_ok = hand.last_healthy_rx_ns.is_none_or(|prev| {
                            sample.rx_ns.saturating_sub(prev) <= RECOVERY_MAX_GAP_NS
                        });
                        if !gap_ok {
                            hand.recovery_proven_until_ns = None;
                            hand.healthy_streak = 0;
                            hand.healthy_streak_start_ns = None;
                            hand.healthy_streak_anchor_raw = None;
                            hand.liveness_history.clear();
                        }
                        hand.last_healthy_rx_ns = Some(sample.rx_ns);
                        hand.healthy_streak = hand.healthy_streak.saturating_add(1);
                        let start = *hand.healthy_streak_start_ns.get_or_insert(sample.rx_ns);
                        let streak_anchor_raw = *hand
                            .healthy_streak_anchor_raw
                            .get_or_insert(decoded.ref_pos_raw);

                        // Record reference-point positions in raw world (strips t_H so wrist rotation cannot spoof translation).
                        let synth_raw = universe.standing_to_raw_pose(synth_standing);
                        let synth_ref_raw = vec3_sub(
                            synth_raw.pos,
                            quat_rotate(
                                quat_mul(synth_raw.rot, quat_inv(decoded.q_h)),
                                decoded.t_h,
                            ),
                        );
                        let next_entry = (sample.rx_ns, decoded.ref_pos_raw, synth_ref_raw);
                        let hist_len = hand.liveness_history.len();
                        if hist_len >= 2
                            && sample
                                .rx_ns
                                .saturating_sub(hand.liveness_history[hist_len - 2].0)
                                < LIVENESS_MIN_SAMPLE_STEP_NS
                        {
                            hand.liveness_history[hist_len - 1] = next_entry;
                        } else {
                            hand.liveness_history.push_back(next_entry);
                            while hand.liveness_history.len() > LIVENESS_HISTORY_CAP {
                                hand.liveness_history.pop_front();
                            }
                        }

                        if prove_correlated_translation(&hand.liveness_history) {
                            hand.recovery_proven_until_ns =
                                Some(now_ns.saturating_add(RECOVERY_LIVENESS_LATCH_NS));
                        }

                        let proven_live = hand
                            .recovery_proven_until_ns
                            .is_some_and(|until| now_ns <= until);
                        let within_exit_deadzone = divergence_m.is_some_and(|d| d < d_exit);
                        let native_moved_since_entry =
                            hand.override_entry_native_ref_raw.is_some_and(|anchor| {
                                vec3_norm(vec3_sub(decoded.ref_pos_raw, anchor))
                                    >= LIVENESS_MIN_DISP_M
                            });
                        let native_unchanged_at_rest = hand.override_max_synth_excursion_m < 0.04
                            && hand.override_entry_native_ref_raw.is_some_and(|anchor| {
                                vec3_norm(vec3_sub(decoded.ref_pos_raw, anchor)) < 0.04
                            })
                            && divergence_m
                                .is_some_and(|d| d <= hand.override_entry_divergence_m + 0.03);
                        // Pure callback-stall entries (`!override_frozen_diverged`) recover cleanly
                        // at standstill when continuous healthy optical updates resume either within
                        // `d_exit` (provided the hand never diverged past `d_enter` or native moved)
                        // or at the exact pre-stall stationary geometry (even with static arm-length
                        // offset >= `d_exit`).
                        let stall_deadzone_recovery = hand.override_needs_liveness
                            && !hand.override_frozen_diverged
                            && ((within_exit_deadzone
                                && (hand.override_max_divergence_m <= d_enter
                                    || native_moved_since_entry))
                                || native_unchanged_at_rest);
                        let sustained_hard_loss_recovery = !hand.override_needs_liveness
                            && sample.rx_ns.saturating_sub(start) >= 120_000_000
                            && (vec3_norm(vec3_sub(decoded.ref_pos_raw, streak_anchor_raw))
                                >= 0.015
                                || hand.liveness_history.front().is_some_and(
                                    |&(_, n_first, _)| {
                                        vec3_norm(vec3_sub(decoded.ref_pos_raw, n_first)) >= 0.015
                                    },
                                ));
                        let can_recover = if hand.override_needs_liveness {
                            proven_live || stall_deadzone_recovery
                        } else {
                            within_exit_deadzone || proven_live || sustained_hard_loss_recovery
                        };

                        if hand.healthy_streak >= RECOVERY_MIN_FRAMES
                            && sample.rx_ns.saturating_sub(start) >= RECOVERY_MIN_SPAN_NS
                        {
                            if can_recover {
                                if let Some(target_n) = native_standing {
                                    let prev_emitted =
                                        hand.last_emitted_standing.unwrap_or(synth_standing);
                                    hand.transition = HandoverCurve::start(
                                        now_ns,
                                        prev_emitted,
                                        target_n,
                                        elig.interpolation,
                                        max_range,
                                    );
                                    hand.frozen_watch_native_pos = Some(target_n.pos);
                                    hand.frozen_watch_synth_pos = Some(synth_standing.pos);
                                    hand.state = FallbackHandState::Recovering;
                                    hand.reason = FallbackHandReason::None;
                                }
                            } else {
                                hand.reason = FallbackHandReason::AwaitingNativeMotion;
                            }
                        }
                    } else {
                        hand.healthy_streak = 0;
                        hand.healthy_streak_start_ns = None;
                        hand.healthy_streak_anchor_raw = None;
                        hand.last_healthy_rx_ns = None;
                        hand.liveness_history.clear();
                        hand.recovery_proven_until_ns = None;
                    }
                }
            }
            FallbackHandState::Recovering => {
                let degraded = !native_healthy_flags || native_stalled;
                if degraded {
                    let prev_emitted = hand.last_emitted_standing.unwrap_or(synth_standing);
                    hand.transition = HandoverCurve::start(
                        now_ns,
                        prev_emitted,
                        synth_standing,
                        elig.interpolation,
                        max_range,
                    );
                    hand.state = FallbackHandState::Overriding;
                    hand.override_needs_liveness = native_stalled;
                    hand.override_frozen_diverged = false;
                    hand.override_entry_native_ref_raw =
                        hand.last_native_decoded.map(|d| d.ref_pos_raw);
                    hand.override_entry_synth_pos = Some(synth_standing.pos);
                    hand.override_entry_divergence_m = divergence_m.unwrap_or(0.0);
                    hand.override_max_synth_excursion_m = 0.0;
                    hand.override_max_divergence_m = divergence_m.unwrap_or(0.0);
                    hand.reason = if native_stalled {
                        FallbackHandReason::Stalled
                    } else {
                        FallbackHandReason::TrackingLost
                    };
                    hand.healthy_streak = 0;
                    hand.healthy_streak_start_ns = None;
                    hand.healthy_streak_anchor_raw = None;
                    hand.liveness_history.clear();
                    hand.recovery_proven_until_ns = None;
                }
            }
        }

        if !hand.is_suppressing_native() {
            return passthrough(hand, incoming_loss_intercepted);
        }
        Self::emit_target(
            hand,
            device_index,
            now_ns,
            universe,
            self.strategy,
            SyntheticTarget {
                pose: synth_standing,
                vel: synth_vel,
                ang_vel: synth_ang_vel,
                solved_at_ns: bone.solved_at_ns,
            },
            true,
        )
    }

    fn emit_target(
        hand: &mut HandState,
        device_index: u32,
        now_ns: u64,
        universe: UniverseTranslation,
        strategy: SubmissionStrategy,
        target: SyntheticTarget,
        send_velocity: bool,
    ) -> Option<ControllerPoseSubmission> {
        let SyntheticTarget {
            pose: synth_standing,
            vel: synth_vel,
            ang_vel: synth_ang_vel,
            solved_at_ns,
        } = target;
        match hand.state {
            FallbackHandState::Overriding => {
                let (out_pose, out_vel, out_ang_vel) = if let Some(curve) = hand.transition {
                    let (p, v, w, done) =
                        curve.evaluate(now_ns, synth_standing, synth_vel, synth_ang_vel);
                    if done {
                        hand.transition = None;
                    }
                    (p, v, w)
                } else {
                    (
                        synth_standing,
                        synth_vel.unwrap_or([0.0; 3]),
                        synth_ang_vel.unwrap_or([0.0; 3]),
                    )
                };
                hand.last_emitted_standing = Some(out_pose);
                hand.last_emitted_quat = Some(out_pose.rot);
                hand.raw_tainted = true;
                if let Some(native) = hand.last_native {
                    hand.last_override_native_seq = hand.last_override_native_seq.max(native.seq);
                }
                hand.revocation_pending = false;
                let age_s = -((now_ns.saturating_sub(solved_at_ns) as f64) * 1e-9).min(0.05);
                let pose = encode_synthetic_pose(
                    strategy,
                    out_pose,
                    out_vel,
                    out_ang_vel,
                    universe,
                    hand.last_native_decoded,
                    age_s,
                    TRACKING_RESULT_RUNNING_OK,
                    true,
                    true,
                );
                Some(ControllerPoseSubmission { device_index, pose })
            }
            FallbackHandState::Recovering => {
                let native_decoded = hand.last_native_decoded?;
                let target_n =
                    universe.raw_to_standing_pose(native_decoded.pose.pos, native_decoded.pose.rot);
                let native_sample = hand.last_native?;
                let target_vel =
                    send_velocity.then(|| universe.raw_to_standing_vec(native_decoded.vel_raw));
                let target_ang_vel =
                    send_velocity.then(|| universe.raw_to_standing_vec(native_decoded.ang_vel_raw));
                if let Some(curve) = hand.transition {
                    let (p, v, w, done) =
                        curve.evaluate(now_ns, target_n, target_vel, target_ang_vel);
                    if !done {
                        hand.last_emitted_standing = Some(p);
                        hand.last_emitted_quat = Some(p.rot);
                        hand.raw_tainted = true;
                        hand.last_override_native_seq =
                            hand.last_override_native_seq.max(native_sample.seq);
                        let queue_delay_s =
                            now_ns.saturating_sub(native_sample.rx_ns) as f64 * 1e-9;
                        let blend_time_offset = (native_sample.pose.pose_time_offset
                            - queue_delay_s)
                            .clamp(-0.05, 0.05);
                        let pose = encode_synthetic_pose(
                            strategy,
                            p,
                            v,
                            w,
                            universe,
                            Some(native_decoded),
                            blend_time_offset,
                            TRACKING_RESULT_RUNNING_OK,
                            true,
                            true,
                        );
                        return Some(ControllerPoseSubmission { device_index, pose });
                    }
                    hand.transition = None;
                }
                // Transition complete: hand back a real native frame immediately before
                // RunFrame reopens synchronous native forwarding.
                hand.state = FallbackHandState::Armed;
                hand.reason = FallbackHandReason::None;
                hand.raw_tainted = false;
                if hand.two_imu_outage.take().is_some() {
                    hand.two_imu_outage_consumed = false;
                    hand.healthy_anchor_history.clear();
                    if let Some(arm) = hand.last_arm_anchor {
                        hand.pair_arm(arm, universe);
                    }
                } else {
                    hand.frozen_watch_native_pos = Some(target_n.pos);
                    hand.frozen_watch_synth_pos = Some(synth_standing.pos);
                    hand.last_fresh_native_synth_pos = Some(synth_standing.pos);
                    hand.last_fresh_native_div_m =
                        Some(vec3_norm(vec3_sub(synth_standing.pos, target_n.pos)));
                }
                hand.last_emitted_standing = Some(target_n);
                hand.last_emitted_quat = Some(target_n.rot);
                hand.last_native_submitted_seq = native_sample.seq;
                hand.last_override_native_seq =
                    hand.last_override_native_seq.max(native_sample.seq);
                Some(ControllerPoseSubmission {
                    device_index,
                    pose: adjust_passthrough_time(native_sample.pose, native_sample.rx_ns, now_ns),
                })
            }
            _ => None,
        }
    }

    /// Source-based feeder override for managed/tainted controller slots.
    ///
    /// Returns `Some(override)` when the feeder must NOT trust `GetRawTrackedDevicePoses`
    /// for `device_index` (always true once `raw_tainted` is set or while managed).
    #[must_use]
    pub fn feeder_native_override(
        &self,
        device_index: u32,
        now_ns: u64,
    ) -> Option<FeederNativeOverride> {
        let hand = self
            .hands
            .iter()
            .find(|h| h.candidate_index == Some(device_index))?;
        if !hand.raw_tainted
            && (self.hook_status != FallbackHookStatus::Active
                || !self.is_fallback_enabled()
                || !matches!(
                    hand.state,
                    FallbackHandState::Armed
                        | FallbackHandState::Overriding
                        | FallbackHandState::Recovering
                )
                || (!hand.is_suppressing_native() && hand.last_native.is_none()))
        {
            return None;
        }
        let Some(native) = hand.last_native else {
            return Some(FeederNativeOverride {
                seq: 0,
                retrieved_at_ns: 0,
                device_is_connected: hand.candidate_connected,
                pose_is_valid: false,
                tracking_result: TRACKING_RESULT_RUNNING_OUT_OF_RANGE,
                pos_raw: [0.0; 3],
                rot_raw_xyzw: [0.0, 0.0, 0.0, 1.0],
                vel_raw: [0.0; 3],
                ang_vel_raw: [0.0; 3],
            });
        };
        if !hand.candidate_connected || !native.pose.device_is_connected {
            return Some(FeederNativeOverride {
                seq: native.seq,
                retrieved_at_ns: native.rx_ns,
                device_is_connected: false,
                pose_is_valid: false,
                tracking_result: TRACKING_RESULT_RUNNING_OUT_OF_RANGE,
                pos_raw: [0.0; 3],
                rot_raw_xyzw: [0.0, 0.0, 0.0, 1.0],
                vel_raw: [0.0; 3],
                ang_vel_raw: [0.0; 3],
            });
        }
        let stalled = now_ns.saturating_sub(native.rx_ns) >= STALL_TIMEOUT_NS;
        let frozen_or_overriding = matches!(
            hand.state,
            FallbackHandState::Overriding | FallbackHandState::Recovering
        );
        let Some(decoded) = hand.last_native_decoded else {
            return Some(FeederNativeOverride {
                seq: native.seq,
                retrieved_at_ns: native.rx_ns,
                device_is_connected: true,
                pose_is_valid: false,
                tracking_result: TRACKING_RESULT_RUNNING_OUT_OF_RANGE,
                pos_raw: [0.0; 3],
                rot_raw_xyzw: [0.0, 0.0, 0.0, 1.0],
                vel_raw: [0.0; 3],
                ang_vel_raw: [0.0; 3],
            });
        };
        if stalled
            || frozen_or_overriding
            || !native.pose.pose_is_valid
            || native.pose.tracking_result != TRACKING_RESULT_RUNNING_OK
        {
            return Some(FeederNativeOverride {
                seq: native.seq,
                retrieved_at_ns: native.rx_ns,
                device_is_connected: true,
                pose_is_valid: false,
                tracking_result: TRACKING_RESULT_FALLBACK_ROTATION_ONLY,
                pos_raw: [0.0; 3],
                rot_raw_xyzw: [
                    decoded.pose.rot[1] as f32,
                    decoded.pose.rot[2] as f32,
                    decoded.pose.rot[3] as f32,
                    decoded.pose.rot[0] as f32,
                ],
                vel_raw: [0.0; 3],
                ang_vel_raw: [0.0; 3],
            });
        }
        Some(FeederNativeOverride {
            seq: native.seq,
            retrieved_at_ns: native.rx_ns,
            device_is_connected: true,
            pose_is_valid: true,
            tracking_result: TRACKING_RESULT_RUNNING_OK,
            pos_raw: [
                decoded.pose.pos[0] as f32,
                decoded.pose.pos[1] as f32,
                decoded.pose.pos[2] as f32,
            ],
            rot_raw_xyzw: [
                decoded.pose.rot[1] as f32,
                decoded.pose.rot[2] as f32,
                decoded.pose.rot[3] as f32,
                decoded.pose.rot[0] as f32,
            ],
            vel_raw: [
                decoded.vel_raw[0] as f32,
                decoded.vel_raw[1] as f32,
                decoded.vel_raw[2] as f32,
            ],
            ang_vel_raw: [
                decoded.ang_vel_raw[0] as f32,
                decoded.ang_vel_raw[1] as f32,
                decoded.ang_vel_raw[2] as f32,
            ],
        })
    }

    /// Returns a `FallbackStatusUpdateData` (kind 241) when state/binding changed or at 2 Hz
    /// while fallback is actively enabled.
    pub fn poll_status_report(&mut self, now_ns: u64) -> Option<FallbackStatusUpdateData<'_>> {
        if !self.negotiated {
            return None;
        }
        let due = self.status_dirty
            || (self.is_fallback_enabled()
                && now_ns.saturating_sub(self.last_status_report_ns) >= STATUS_HEARTBEAT_NS);
        if !due {
            return None;
        }
        self.status_dirty = false;
        self.last_status_report_ns = now_ns;
        let applied_revision = self.eligibility.map_or(0, |e| e.revision);
        Some(FallbackStatusUpdateData {
            binding_revision: self.binding_revision,
            applied_revision,
            hook_status: self.hook_status,
            left: HandRuntimeStatus {
                state: self.hands[0].state,
                reason: self.hands[0].reason,
                controller_hardware_id: self.hands[0].candidate_serial.as_deref(),
                virtual_hand_suppressed: self.is_virtual_hand_suppressed(0),
                divergence_m: self.hands[0].last_divergence_m,
                active_mode: if self.short_occlusion_negotiated {
                    self.hands[0].active_mode
                } else {
                    FallbackActiveMode::None
                },
            },
            right: HandRuntimeStatus {
                state: self.hands[1].state,
                reason: self.hands[1].reason,
                controller_hardware_id: self.hands[1].candidate_serial.as_deref(),
                virtual_hand_suppressed: self.is_virtual_hand_suppressed(1),
                divergence_m: self.hands[1].last_divergence_m,
                active_mode: if self.short_occlusion_negotiated {
                    self.hands[1].active_mode
                } else {
                    FallbackActiveMode::None
                },
            },
        })
    }

    /// Helper to feed raw pose samples from `GetRawTrackedDevicePoses` into self-check
    /// (only inspects un-tainted slots).
    pub fn observe_feeder_raw_poses(&mut self, samples: &[FeederPoseSample]) {
        for sample in samples {
            if !sample.device_is_connected
                || !sample.pose_is_valid
                || sample.tracking_result != TRACKING_RESULT_RUNNING_OK
            {
                continue;
            }
            for side in 0..2 {
                if self.hands[side].candidate_index == Some(sample.device_index)
                    && !self.hands[side].raw_tainted
                    && !self.hands[side].self_check_verified
                {
                    let pos = crate::math::matrix34_to_position(&sample.matrix_3x4);
                    let rot_xyzw = crate::math::matrix34_to_rotation_xyzw(&sample.matrix_3x4);
                    let raw = RigidPose {
                        pos: [f64::from(pos[0]), f64::from(pos[1]), f64::from(pos[2])],
                        rot: [
                            f64::from(rot_xyzw[3]),
                            f64::from(rot_xyzw[0]),
                            f64::from(rot_xyzw[1]),
                            f64::from(rot_xyzw[2]),
                        ],
                    };
                    self.observe_self_check(side, raw);
                }
            }
        }
    }
}

fn adjust_passthrough_time(mut pose: FullDriverPose, rx_ns: u64, submit_ns: u64) -> FullDriverPose {
    let queue_delay_s = submit_ns.saturating_sub(rx_ns) as f64 * 1e-9;
    pose.pose_time_offset -= queue_delay_s;
    pose
}

fn revoke_or_observe_passthrough(
    hand: &mut HandState,
    device_index: u32,
    now_ns: u64,
    universe: Option<UniverseTranslation>,
    forward_intercepted: bool,
) -> Option<ControllerPoseSubmission> {
    if hand.revocation_pending {
        hand.revocation_pending = false;
        hand.raw_tainted = false;
        // If a fresh native sample exists on this binding (including an explicit disconnect),
        // hand it back immediately; otherwise emit one invalid-pose frame preserving connection.
        if let Some(sample) = hand.last_native
            && (!sample.pose.device_is_connected
                || (sample.pose.pose_is_valid
                    && sample.pose.tracking_result == TRACKING_RESULT_RUNNING_OK
                    && now_ns.saturating_sub(sample.rx_ns) < STALL_TIMEOUT_NS))
        {
            hand.last_native_submitted_seq = sample.seq;
            hand.last_override_native_seq = hand.last_override_native_seq.max(sample.seq);
            return Some(ControllerPoseSubmission {
                device_index,
                pose: adjust_passthrough_time(sample.pose, sample.rx_ns, now_ns),
            });
        }
        let pose = FullDriverPose {
            tracking_result: TRACKING_RESULT_RUNNING_OUT_OF_RANGE,
            pose_is_valid: false,
            device_is_connected: hand.candidate_connected,
            ..FullDriverPose::default()
        };
        return Some(ControllerPoseSubmission { device_index, pose });
    }
    let sample = hand.last_native?;
    if sample.seq > hand.last_override_native_seq
        && sample.pose.device_is_connected
        && sample.pose.pose_is_valid
        && sample.pose.tracking_result == TRACKING_RESULT_RUNNING_OK
    {
        hand.raw_tainted = false;
    }
    if sample.seq <= hand.last_native_submitted_seq {
        return None;
    }
    hand.last_native_submitted_seq = sample.seq;
    if let (Some(decoded), Some(uni)) = (hand.last_native_decoded, universe) {
        let standing = uni.raw_to_standing_pose(decoded.pose.pos, decoded.pose.rot);
        hand.last_emitted_standing = Some(standing);
        hand.last_emitted_quat = Some(standing.rot);
    }
    if forward_intercepted {
        Some(ControllerPoseSubmission {
            device_index,
            pose: adjust_passthrough_time(sample.pose, sample.rx_ns, now_ns),
        })
    } else {
        None
    }
}

fn compute_rigid_offset(bone: RigidPose, controller: RigidPose) -> Option<RigidPose> {
    let q_b = quat_normalize(bone.rot)?;
    let q_c = quat_normalize(controller.rot)?;
    let q_b_inv = quat_inv(q_b);
    let q_off = quat_normalize(quat_mul(q_b_inv, q_c))?;
    let p_off = quat_rotate(q_b_inv, vec3_sub(controller.pos, bone.pos));
    Some(RigidPose {
        pos: p_off,
        rot: q_off,
    })
}

fn validate_and_average_offsets(samples: &[CalibrationSample]) -> Option<RigidPose> {
    let first = samples.first()?.offset;
    let mut sum_pos = [0.0; 3];
    let mut sum_quat = [0.0; 4];
    for sample in samples {
        let s = sample.offset;
        if vec3_norm(vec3_sub(s.pos, first.pos)) > CALIBRATION_MAX_DISPERSION_POS_M {
            return None;
        }
        if quat_angle(s.rot, first.rot) > CALIBRATION_MAX_DISPERSION_RAD {
            return None;
        }
        sum_pos = vec3_add(sum_pos, s.pos);
        let q = if quat_dot(s.rot, first.rot) < 0.0 {
            [-s.rot[0], -s.rot[1], -s.rot[2], -s.rot[3]]
        } else {
            s.rot
        };
        for i in 0..4 {
            sum_quat[i] += q[i];
        }
    }
    let inv_n = 1.0 / (samples.len() as f64);
    let avg_pos = vec3_scale(sum_pos, inv_n);
    let avg_rot = quat_normalize(sum_quat)?;
    Some(RigidPose {
        pos: avg_pos,
        rot: avg_rot,
    })
}

/// Proves optical translation liveness over >= 2 consecutive sub-windows of reference-point motion
/// across fast (`40 ms`) through slow casual (`320 ms`) hand movement timescales.
fn prove_correlated_translation(history: &VecDeque<(u64, Vec3, Vec3)>) -> bool {
    if history.len() < 3 {
        return false;
    }
    let Some(&(t_end, n_end, f_end)) = history.back() else {
        return false;
    };

    let check_window = |dn: Vec3, df: Vec3| -> bool {
        let len_n = vec3_norm(dn);
        let len_f = vec3_norm(df);
        if len_n < LIVENESS_MIN_DISP_M || len_f < LIVENESS_MIN_SYNTH_DISP_M {
            return false;
        }
        // Directional alignment (`<= 45 deg`) + bounded bidirectional scale ratio (`0.25..=4.0`)
        // proves coherent 3D optical translation even when configured arm length is far shorter
        // or longer than physical shoulder-to-controller reach.
        let cos_sim = (dn[0] * df[0] + dn[1] * df[1] + dn[2] * df[2]) / (len_n * len_f);
        let ratio = len_n / len_f;
        cos_sim >= LIVENESS_MIN_COS_SIM
            && (LIVENESS_MIN_SCALE_RATIO..=LIVENESS_MAX_SCALE_RATIO).contains(&ratio)
    };

    for subwindow_ns in LIVENESS_SUBWINDOWS_NS {
        let Some(start_target) = t_end.checked_sub(subwindow_ns.saturating_mul(2)) else {
            continue;
        };
        let mid_target = t_end - subwindow_ns;
        let mid = history
            .iter()
            .rev()
            .find(|&&(t, _, _)| t <= mid_target)
            .copied();
        let start = history
            .iter()
            .rev()
            .find(|&&(t, _, _)| t <= start_target)
            .copied();
        if let (Some((t_mid, n_mid, f_mid)), Some((t_start, n_start, f_start))) = (mid, start)
            && t_mid > t_start
            && t_end > t_mid
            && check_window(vec3_sub(n_mid, n_start), vec3_sub(f_mid, f_start))
            && check_window(vec3_sub(n_end, n_mid), vec3_sub(f_end, f_mid))
        {
            return true;
        }
    }
    false
}

#[allow(
    clippy::too_many_arguments,
    reason = "Encodes full OpenVR DriverPose_t kinematic and status fields without intermediate heap allocation"
)]
fn encode_synthetic_pose(
    strategy: SubmissionStrategy,
    standing_pose: RigidPose,
    standing_vel: Vec3,
    standing_ang_vel: Vec3,
    universe: UniverseTranslation,
    native_decoded: Option<DecodedRawPose>,
    pose_time_offset: f64,
    tracking_result: i32,
    pose_is_valid: bool,
    device_is_connected: bool,
) -> FullDriverPose {
    if strategy == SubmissionStrategy::PreserveNativeFrame
        && let Some(dec) = native_decoded
    {
        let raw_pose = universe.standing_to_raw_pose(standing_pose);
        let raw_vel = universe.standing_to_raw_vec(standing_vel);
        let raw_ang_vel = universe.standing_to_raw_vec(standing_ang_vel);
        if let Some(encoded) = FullDriverPose::encode_native_frame_strategy_b(
            raw_pose,
            raw_vel,
            raw_ang_vel,
            dec.q_w,
            dec.t_w,
            dec.q_h,
            dec.t_h,
            pose_time_offset,
            tracking_result,
            pose_is_valid,
            device_is_connected,
        ) {
            return encoded;
        }
    }
    FullDriverPose::encode_standing_strategy_a(
        standing_pose,
        standing_vel,
        standing_ang_vel,
        universe,
        pose_time_offset,
        tracking_result,
        pose_is_valid,
        device_is_connected,
    )
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use crate::math::QUAT_IDENTITY;
    use slimevr_protocol::solarxr::{FallbackCalibrationTicket, HandFallbackEligibility};
    use std::f64::consts::FRAC_PI_2;

    fn quat_axis_angle(axis: Vec3, angle: f64) -> Quat {
        let half = angle * 0.5;
        let s = half.sin();
        [half.cos(), axis[0] * s, axis[1] * s, axis[2] * s]
    }

    pub(crate) fn ready_eligibility(
        rev: u64,
        full_gen: u64,
        opened_ns: u64,
    ) -> FallbackEligibilityUpdateData {
        let ticket = FallbackCalibrationTicket {
            full_generation: full_gen,
            opened_at_ns: opened_ns,
            expires_at_ns: opened_ns + 3_000_000_000,
        };
        FallbackEligibilityUpdateData {
            revision: rev,
            effective_from_pose_sequence: 1,
            calibration_generation: full_gen,
            binding_revision: 1,
            tracking_paused: false,
            fallback_enabled: true,
            pose_deadzone_m: 0.20,
            interpolation: true,
            interpolation_range_m: 0.50,
            left: HandFallbackEligibility {
                source_epoch: 1,
                availability: FallbackAvailability::Ready,
                calibration_ticket: Some(ticket),
            },
            right: HandFallbackEligibility {
                source_epoch: 1,
                availability: FallbackAvailability::MissingHandImu,
                calibration_ticket: None,
            },
            left_reduced: None,
            right_reduced: None,
        }
    }

    fn native_pose_standing(
        pos: Vec3,
        rot: Quat,
        vel: Vec3,
        ang_vel: Vec3,
        uni: UniverseTranslation,
    ) -> FullDriverPose {
        FullDriverPose::encode_standing_strategy_a(
            RigidPose { pos, rot },
            vel,
            ang_vel,
            uni,
            0.0,
            TRACKING_RESULT_RUNNING_OK,
            true,
            true,
        )
    }

    const OPEN: u64 = 1_000_000_000;

    pub(crate) fn candidate(side: usize, device_index: u32) -> ControllerCandidate {
        ControllerCandidate {
            side,
            device_index,
            serial: format!("CTRL-{device_index}"),
            connected: true,
        }
    }

    pub(crate) fn left_state(engine: &FallbackEngine) -> FallbackHandState {
        engine.hands[0].state
    }

    pub(crate) fn pairing_engine(open: u64) -> FallbackEngine {
        let mut engine = FallbackEngine::new();
        engine.set_negotiated(true);
        engine.set_hook_status(FallbackHookStatus::Active);
        engine.update_universe(Some(UniverseTranslation::default()));
        engine.update_candidates(&[candidate(0, 1)]);
        engine.mark_self_check_verified_for_test(0);
        engine.on_eligibility_update(ready_eligibility(1, 1, open));
        engine
    }

    pub(crate) fn native(seq: u64, rx_ns: u64) -> NativePoseSample {
        NativePoseSample {
            device_index: 1,
            seq,
            rx_ns,
            pose: FullDriverPose {
                device_is_connected: true,
                pose_is_valid: true,
                tracking_result: TRACKING_RESULT_RUNNING_OK,
                ..FullDriverPose::default()
            },
        }
    }

    pub(crate) fn bone(pose_sequence: u64, solved_at_ns: u64) -> HandBoneSample {
        HandBoneSample {
            pose: RigidPose {
                pos: [0.0; 3],
                rot: QUAT_IDENTITY,
            },
            vel: None,
            ang_vel: None,
            pose_sequence,
            solved_at_ns,
            calibration_generation: 1,
            fallback_revision: 1,
        }
    }

    fn arm(t: u64) -> ArmAnchorSample {
        ArmAnchorSample {
            shoulder_pos: [-0.1, 0.55, 0.0],
            elbow_pos: [-0.1, 0.25, 0.0],
            wrist_pos: [-0.1, 0.0, 0.0],
            upper_arm_rot: QUAT_IDENTITY,
            lower_arm_rot: QUAT_IDENTITY,
            upper_arm_length_m: 0.3,
            lower_arm_length_m: 0.25,
            direct_obs_mask: ARM_BITS,
            max_arm_obs_age_ms: 0,
            pose_sequence: t,
            calibration_generation: 1,
            solved_at_ns: t,
            fallback_revision: 2,
        }
    }

    fn reduced_engine(negotiated: bool, torso: bool, interpolate: bool) -> FallbackEngine {
        let mut engine = pairing_engine(OPEN);
        engine.set_short_occlusion_negotiated(negotiated);
        let mut elig = ready_eligibility(2, 1, OPEN);
        elig.left = elig.right;
        elig.interpolation = interpolate;
        elig.left_reduced = Some(ReducedHandEligibility {
            chain_tier: FallbackChainTier::TwoImuArm,
            availability: FallbackAvailability::Ready,
            source_epoch: 3,
            has_torso_observation: torso,
        });
        engine.on_eligibility_update(elig);
        engine.on_arm_anchor(0, arm(OPEN));
        engine.step(OPEN, &[native(1, OPEN)]);
        assert!(!engine.intercept_loss_sides()[0]);
        engine
    }

    fn lost(t: u64) -> NativePoseSample {
        let mut sample = native(t, t);
        sample.pose.pose_is_valid = false;
        sample
    }

    #[test]
    fn two_imu_anchored_tracks_wrist_displacement_and_forearm_rotation_on_explicit_loss() {
        let mut engine = reduced_engine(true, true, false);
        engine.set_send_velocity(true);
        let t = OPEN + 10_000_000;
        let mut moved = arm(t);
        moved.wrist_pos[1] = 0.2;
        moved.lower_arm_rot = quat_axis_angle([0.0, 0.0, 1.0], FRAC_PI_2);
        engine.on_arm_anchor(0, moved);
        let first = engine.step(t, &[lost(t)])[0].pose;
        assert!(vec3_norm(vec3_sub(first.pos, [-0.1, 0.3, 0.0])) < 1e-9);
        assert!(quat_angle(first.rot_wxyz, moved.lower_arm_rot) < 1e-6);
        assert_eq!(first.vel, [0.0; 3]);
        assert_eq!(engine.hands[0].reason, FallbackHandReason::TrackingLost);
        let t = t + 10_000_000;
        engine.on_arm_anchor(0, arm(t));
        let second = engine.step(t, &[])[0].pose;
        assert!((vec3_norm(second.vel) - MAX_LINEAR_VEL_MPS).abs() < 1e-9);
        assert!((vec3_norm(second.ang_vel) - MAX_ANGULAR_VEL_RADPS).abs() < 1e-9);
        engine.set_send_velocity(false);
        let t = t + 10_000_000;
        engine.on_arm_anchor(
            0,
            ArmAnchorSample {
                wrist_pos: moved.wrist_pos,
                ..arm(t)
            },
        );
        assert_eq!(engine.step(t, &[])[0].pose.vel, [0.0; 3]);

        let live = compute_two_imu_anchored_pose(
            RigidPose {
                pos: [0.0; 3],
                rot: QUAT_IDENTITY,
            },
            arm(OPEN).wrist_pos,
            QUAT_IDENTITY,
            [0.1, 0.0, 0.0],
            moved.wrist_pos,
            moved.lower_arm_rot,
            Some(QUAT_IDENTITY),
        )
        .unwrap();
        assert_eq!(live.pos, [0.0, 0.2, 0.0]);
        assert_eq!(live.rot, QUAT_IDENTITY);
    }

    #[test]
    fn two_imu_stall_anchors_at_pre_loss_t0_and_enforces_torso_vs_head_only_budgets() {
        for (torso, budget) in [(true, 500_000_000), (false, 250_000_000)] {
            let mut engine = reduced_engine(true, torso, true);
            for t in [OPEN + STALL_TIMEOUT_NS, OPEN + budget - 1] {
                engine.on_arm_anchor(0, arm(t));
                assert!(engine.step(t, &[])[0].pose.pose_is_valid);
                assert_eq!(engine.hands[0].reason, FallbackHandReason::Stalled);
            }
            let end = OPEN + budget;
            assert!(!engine.step(end, &[])[0].pose.pose_is_valid);
            let status = engine.poll_status_report(end).unwrap().left;
            assert_eq!(status.reason, FallbackHandReason::BudgetExhausted);
            assert_eq!(status.active_mode, FallbackActiveMode::None);
            engine.on_arm_anchor(0, arm(end + 1));
            assert!(engine.step(end + 1, &[]).is_empty());
            assert!(!engine.suppress_native_sides()[0]);
            engine.step(end + 2, &[native(2, end + 2)]);
            assert_eq!(engine.hands[0].state, FallbackHandState::Armed);
        }
    }

    #[test]
    fn two_imu_releases_immediately_on_physical_disconnect() {
        let mut engine = reduced_engine(true, true, true);
        let t = OPEN + 10_000_000;
        assert!(engine.step(t, &[lost(t)])[0].pose.pose_is_valid);
        let mut disconnected = lost(t + 1);
        disconnected.pose.device_is_connected = false;
        assert!(
            !engine.step(t + 1, &[disconnected])[0]
                .pose
                .device_is_connected
        );
        assert!(!engine.suppress_native_sides()[0]);
        assert!(engine.step(t + 2, &[lost(t + 2)]).is_empty());
        assert_eq!(engine.hands[0].active_mode, FallbackActiveMode::None);
        let mut engine = reduced_engine(true, true, true);
        assert!(engine.step(t + 1, &[disconnected]).is_empty());
        assert!(!engine.suppress_native_sides()[0]);
    }

    #[test]
    fn two_imu_ignores_silent_running_ok_divergence() {
        let mut engine = reduced_engine(true, true, true);
        for i in 1..=60 {
            let t = OPEN + i * 10_000_000;
            let mut moved = arm(t);
            moved.wrist_pos[0] += i as f64 * 0.02;
            engine.on_arm_anchor(0, moved);
            assert!(engine.step(t, &[native(i + 1, t)]).is_empty());
            assert_eq!(engine.hands[0].state, FallbackHandState::Armed);
        }
        assert_eq!(
            engine.hands[0].active_mode,
            FallbackActiveMode::TwoImuAnchored
        );
    }

    #[test]
    fn two_imu_rejects_imputed_arm_anchor_missing_lower_arm_bit() {
        let mut engine = reduced_engine(true, false, true);
        let t = OPEN + 10_000_000;
        engine.step(t, &[lost(t)]);
        engine.on_arm_anchor(
            0,
            ArmAnchorSample {
                direct_obs_mask: FALLBACK_OBS_UPPER_ARM,
                ..arm(t + 1)
            },
        );
        assert!(!engine.step(t + 1, &[])[0].pose.pose_is_valid);
        assert_eq!(engine.hands[0].reason, FallbackHandReason::SourceStale);
        engine.on_arm_anchor(0, arm(t + 2));
        assert!(engine.step(t + 2, &[]).is_empty());
    }

    #[test]
    fn two_imu_recovers_smoothly_and_allows_second_occlusion_after_fresh_anchor() {
        let mut engine = reduced_engine(true, true, true);
        let t = OPEN + 10_000_000;
        engine.step(t, &[lost(t)]);
        for i in 1..=10 {
            let now = t + i * 15_000_000;
            let mut good = native(now, now);
            good.pose.pos[0] = 0.10 + i as f64 * 0.001;
            engine.on_arm_anchor(0, arm(now));
            let pose = engine.step(now, &[good])[0].pose;
            if i < 4 {
                assert_eq!(engine.hands[0].state, FallbackHandState::Overriding);
            } else if i == 4 {
                assert_eq!(engine.hands[0].state, FallbackHandState::Recovering);
                assert!(pose.pos[0].abs() < 1e-9);
            } else if i < 10 {
                assert!(pose.pos[0] > 0.0 && pose.pos[0] < good.pose.pos[0]);
            } else {
                assert_eq!(pose.pos, good.pose.pos);
                assert_eq!(engine.hands[0].state, FallbackHandState::Armed);
                assert!(!engine.hands[0].raw_tainted);
                assert!(engine.step(now + 1, &[lost(now + 1)])[0].pose.pose_is_valid);
                assert_eq!(
                    engine.hands[0]
                        .two_imu_outage
                        .as_ref()
                        .unwrap()
                        .anchor_t0_ns,
                    now
                );
            }
        }
    }

    #[test]
    fn two_imu_recovery_relapse_does_not_extend_deadline_or_survive_source_change() {
        let mut engine = reduced_engine(true, false, true);
        engine.step(OPEN + 1, &[lost(OPEN + 1)]);
        for i in 1..=4 {
            let t = OPEN + i * 15_000_000;
            engine.on_arm_anchor(0, arm(t));
            engine.step(t, &[native(t, t)]);
        }
        assert_eq!(engine.hands[0].state, FallbackHandState::Recovering);
        let t = OPEN + 70_000_000;
        engine.step(t, &[lost(t)]);
        assert_eq!(engine.hands[0].state, FallbackHandState::Overriding);
        assert_eq!(
            engine.hands[0].two_imu_outage.as_ref().unwrap().deadline_ns,
            OPEN + 250_000_000
        );
        let mut elig = engine.eligibility.unwrap();
        elig.left_reduced.as_mut().unwrap().source_epoch += 1;
        engine.on_eligibility_update(elig);
        engine.on_arm_anchor(0, arm(t + 1));
        assert!(!engine.step(t + 1, &[])[0].pose.pose_is_valid);
        assert!(!engine.suppress_native_sides()[0]);
    }

    #[test]
    fn v1_only_peer_never_arms_two_imu_mode() {
        let mut engine = reduced_engine(false, true, true);
        let t = OPEN + 10_000_000;
        assert!(engine.step(t, &[lost(t)]).is_empty());
        let status = engine.poll_status_report(t).unwrap().left;
        assert_eq!(status.state, FallbackHandState::Unavailable);
        assert_eq!(status.active_mode, FallbackActiveMode::None);
    }

    fn armed_engine() -> FallbackEngine {
        let mut engine = pairing_engine(OPEN);
        for i in 0..3 {
            let t = OPEN + i * 25_000_000;
            engine.on_hand_bone(0, bone(i + 1, t));
            engine.step(t, &[native(i + 1, t)]);
        }
        assert_eq!(engine.hands[0].state, FallbackHandState::Armed);
        engine
    }

    fn overriding_engine() -> FallbackEngine {
        let mut engine = armed_engine();
        let t = OPEN + 60_000_000;
        let mut lost = native(4, t);
        lost.pose.pose_is_valid = false;
        engine.step(t, &[lost]);
        assert!(engine.hands[0].is_suppressing_native());
        engine
    }

    #[test]
    fn pairing_requires_two_advancing_sequences_and_fifty_ms_of_solved_poses() {
        let mut engine = pairing_engine(OPEN);
        engine.on_hand_bone(0, bone(1, OPEN));
        engine.step(OPEN, &[native(1, OPEN)]);
        engine.step(OPEN + 10_000_000, &[]);
        engine.step(OPEN + 20_000_000, &[native(2, OPEN + 20_000_000)]);
        assert_eq!(engine.hands[0].calibration_samples.len(), 1);
        engine.on_hand_bone(0, bone(2, OPEN + 20_000_000));
        engine.step(OPEN + 20_000_000, &[]);
        engine.on_hand_bone(0, bone(3, OPEN + 49_000_000));
        engine.step(OPEN + 49_000_000, &[]);
        assert_eq!(engine.hands[0].calibration_samples.len(), 2);
        engine.step(OPEN + 49_000_000, &[native(3, OPEN + 49_000_000)]);
        engine.step(OPEN + 50_000_000, &[]);
        assert_eq!(engine.hands[0].state, FallbackHandState::Pairing);
        engine.on_hand_bone(0, bone(4, OPEN + 50_000_000));
        engine.step(OPEN + 50_000_000, &[native(4, OPEN + 50_000_000)]);
        assert_eq!(engine.hands[0].state, FallbackHandState::Armed);
    }

    #[test]
    fn pairing_rejects_pre_ticket_stale_misaligned_and_fast_samples() {
        let t = OPEN + 100_000_000;
        for (rx, solved, offset, speed, angular) in [
            (OPEN, OPEN - 1, 0.0, 0.0, 0.0),
            (OPEN, OPEN, -0.001, 0.0, 0.0),
            (t, t, -0.051, 0.0, 0.0),
            (t, t, f64::NAN, 0.0, 0.0),
            (t, t, 0.0, 1.1, 0.0),
            (t, t, 0.0, 0.0, 4.1),
            (t, t, -0.02, 0.8, 0.0),
            (t, t, -0.02, 0.0, 3.0),
        ] {
            let mut engine = pairing_engine(OPEN);
            let mut sample = native(1, rx);
            sample.pose.pose_time_offset = offset;
            sample.pose.vel[0] = speed;
            sample.pose.ang_vel[0] = angular;
            engine.on_hand_bone(0, bone(1, solved));
            engine.step(rx, &[sample]);
            assert!(engine.hands[0].calibration_samples.is_empty());
        }
        let mut engine = pairing_engine(OPEN);
        engine.on_hand_bone(0, bone(1, OPEN));
        engine.step(OPEN, &[native(1, OPEN)]);
        engine.step(OPEN + STALL_TIMEOUT_NS, &[]);
        assert!(engine.hands[0].calibration_samples.is_empty());
        engine.on_hand_bone(0, bone(2, t));
        engine.step(t, &[native(2, t)]);
        let mut paused = ready_eligibility(2, 1, OPEN);
        paused.tracking_paused = true;
        engine.on_eligibility_update(paused);
        assert!(engine.hands[0].calibration_samples.is_empty());
    }

    #[test]
    fn component_decode_keeps_orientation_and_checks_represented_time() {
        let mut pose = native(1, OPEN).pose;
        pose.pos[0] = f64::NAN;
        pose.vel[1] = f64::NAN;
        pose.pose_time_offset = -0.01;
        let components = pose.decode_components(OPEN);
        assert_eq!(components.orientation_raw, Some(QUAT_IDENTITY));
        assert_eq!(components.ang_vel_raw, Some([0.0; 3]));
        assert_eq!(components.pos_raw, None);
        assert_eq!(components.vel_raw, None);
        assert_eq!(components.represented_time_ns, Some(OPEN - 10_000_000));
        assert!(pose.decode_raw_world().is_none());
        assert!(!pose.has_transform_fault());
        assert_eq!(pose.represented_time_ns(0), None);
        pose.pose_time_offset = 0.5;
        assert_eq!(pose.represented_time_ns(OPEN), Some(OPEN + 500_000_000));
        assert_eq!(pose.represented_time_ns(u64::MAX), None);
        pose.pose_time_offset = 0.501;
        assert_eq!(pose.represented_time_ns(OPEN), None);
    }

    #[test]
    fn healthy_flags_with_corrupt_data_block_override_and_revoke_suppression() {
        let t = OPEN + 70_000_000;
        let mut sample = native(5, t);
        for pose in [
            FullDriverPose {
                should_apply_head_model: true,
                ..sample.pose
            },
            FullDriverPose {
                world_from_driver_rot_wxyz: [0.0; 4],
                ..sample.pose
            },
            FullDriverPose {
                driver_from_head_pos: [f64::NAN; 3],
                ..sample.pose
            },
            FullDriverPose {
                vel: [f64::NAN; 3],
                ..sample.pose
            },
        ] {
            sample.pose = pose;
            for (mut engine, expected) in [(armed_engine(), 0), (overriding_engine(), 1)] {
                assert_eq!(engine.step(t, &[sample]).len(), expected);
                let hand = &engine.hands[0];
                assert_eq!(hand.state, FallbackHandState::Checking);
                assert_eq!(hand.reason, FallbackHandReason::TransformMismatch);
                assert_eq!(hand.self_check_verified, !pose.has_transform_fault());
                assert!(!engine.has_pending_revocations());
            }
        }
    }

    #[test]
    fn connected_transform_step_hands_back_but_deactivation_keeps_calibration() {
        let t = OPEN + 70_000_000;
        let mut changed = native(5, t);
        changed.pose.driver_from_head_pos[0] = 0.1;
        let mut engine = overriding_engine();
        let subs = engine.step(t, &[changed]);
        assert_eq!(subs.len(), 1);
        assert_eq!(subs[0].pose, changed.pose);
        assert!(!engine.hands[0].self_check_verified);
        assert!(engine.hands[0].offset.is_none());
        assert!(engine.step(t, &[]).is_empty());

        let mut engine = pairing_engine(OPEN);
        for i in 0..3 {
            let rx = OPEN + i * 25_000_000;
            let mut sample = native(i + 1, rx);
            sample.pose.world_from_driver_pos[0] = 0.1;
            engine.on_hand_bone(0, bone(i + 1, rx));
            engine.step(rx, &[sample]);
        }
        let disconnected = NativePoseSample {
            pose: FullDriverPose::default(),
            ..native(4, t)
        };
        let subs = engine.step(t, &[disconnected]);
        assert_eq!(engine.hands[0].state, FallbackHandState::Overriding);
        assert!(subs[0].pose.pose_is_valid && subs[0].pose.device_is_connected);
    }

    #[test]
    fn opposite_hand_binding_change_revokes_and_recovery_gap_clears_proof() {
        let mut engine = overriding_engine();
        let t = OPEN + 70_000_000;
        engine.step(t, &[native(5, t)]);
        engine.hands[0].recovery_proven_until_ns = Some(t + RECOVERY_LIVENESS_LATCH_NS);
        let later = t + RECOVERY_MAX_GAP_NS + 1;
        let sample = native(6, later);
        engine.step(later, &[sample]);
        assert_eq!(engine.hands[0].recovery_proven_until_ns, None);
        assert_eq!(engine.hands[0].healthy_streak, 1);
        engine.update_candidates(&[candidate(0, 1), candidate(1, 2)]);
        let subs = engine.step(later, &[]);
        assert_eq!(subs.len(), 1);
        assert_eq!(subs[0].device_index, 1);
        assert_eq!(subs[0].pose, sample.pose);
        assert!(!engine.has_pending_revocations());
        assert!(engine.step(later, &[]).is_empty());
    }

    #[test]
    fn changed_thresholds_reset_armed_divergence_watch() {
        for (deadzone, range) in [(0.3, 0.5), (0.2, 0.6)] {
            let mut engine = armed_engine();
            engine.hands[0].divergence_since_ns = Some(OPEN);
            let mut update = ready_eligibility(2, 1, OPEN);
            update.pose_deadzone_m = deadzone;
            update.interpolation_range_m = range;
            engine.on_eligibility_update(update);
            let hand = &engine.hands[0];
            assert_eq!(hand.divergence_since_ns, None);
            assert_eq!(hand.frozen_watch_native_pos, None);
            assert_eq!(hand.frozen_watch_synth_pos, None);
            assert!(hand.offset.is_some());
        }
    }

    #[test]
    fn non_commuting_offset_calibration_closes_exactly() {
        let bone = RigidPose {
            pos: [0.3, 1.1, -0.4],
            rot: quat_axis_angle([1.0, 0.0, 0.0], FRAC_PI_2),
        };
        let ctrl = RigidPose {
            pos: [0.42, 1.05, -0.35],
            rot: quat_axis_angle([0.0, 1.0, 0.0], FRAC_PI_2),
        };
        let off = compute_rigid_offset(bone, ctrl).unwrap();
        let rec_rot = quat_normalize(quat_mul(bone.rot, off.rot)).unwrap();
        let rec_pos = vec3_add(bone.pos, quat_rotate(bone.rot, off.pos));
        assert!(vec3_norm(vec3_sub(rec_pos, ctrl.pos)) < 1e-12);
        assert!(quat_angle(rec_rot, ctrl.rot) < 1e-12);
    }

    #[test]
    fn strategy_b_round_trips_non_identity_w_and_h_with_lever_velocity() {
        let q_w = quat_axis_angle([0.0, 1.0, 0.0], 0.7);
        let t_w = [0.4, -0.15, 0.8];
        let q_h = quat_axis_angle([1.0, 0.0, 0.0], 0.4);
        let t_h = [0.05, -0.08, 0.12];

        let raw_pose = RigidPose {
            pos: [0.25, 1.3, -0.5],
            rot: quat_axis_angle([0.0, 0.0, 1.0], 0.9),
        };
        let raw_vel = [1.2, -0.3, 0.5];
        let raw_ang = [0.4, 2.5, -1.1];

        let encoded = FullDriverPose::encode_native_frame_strategy_b(
            raw_pose,
            raw_vel,
            raw_ang,
            q_w,
            t_w,
            q_h,
            t_h,
            -0.005,
            TRACKING_RESULT_RUNNING_OK,
            true,
            true,
        )
        .unwrap();
        let decoded = encoded.decode_raw_world().unwrap();
        assert!(vec3_norm(vec3_sub(decoded.pose.pos, raw_pose.pos)) < 1e-11);
        assert!(quat_angle(decoded.pose.rot, raw_pose.rot) < 1e-11);
        assert!(vec3_norm(vec3_sub(decoded.vel_raw, raw_vel)) < 1e-11);
        assert!(vec3_norm(vec3_sub(decoded.ang_vel_raw, raw_ang)) < 1e-11);
    }

    #[test]
    fn frozen_controller_blocks_false_recovery_until_correlated_motion() {
        let uni = UniverseTranslation {
            translation: [0.1, 0.0, -0.2],
            yaw: 0.3,
        };
        let mut engine = FallbackEngine::new();
        engine.set_negotiated(true);
        engine.set_hook_status(FallbackHookStatus::Active);
        engine.update_universe(Some(uni));
        engine.update_candidates(&[ControllerCandidate {
            side: 0,
            device_index: 1,
            serial: "CTRL-L".into(),
            connected: true,
        }]);
        engine.mark_self_check_verified_for_test(0);

        let t0 = 1_000_000_000u64;
        engine.on_eligibility_update(ready_eligibility(1, 1, t0));

        // 1. Pair offset with 3 quasi-static frames at P0 = [0, 1.0, 0].
        let p0 = [0.0, 1.0, 0.0];
        let mut seq = 1u64;
        let mut pose_seq = 1u64;
        for step in 0..3u64 {
            let t = t0 + step * 25_000_000;
            engine.on_hand_bone(
                0,
                HandBoneSample {
                    pose: RigidPose {
                        pos: p0,
                        rot: QUAT_IDENTITY,
                    },
                    vel: Some([0.0; 3]),
                    ang_vel: Some([0.0; 3]),
                    pose_sequence: pose_seq,
                    calibration_generation: 1,
                    solved_at_ns: t,
                    fallback_revision: 1,
                },
            );
            pose_seq += 1;
            let _ = engine.step(
                t,
                &[NativePoseSample {
                    device_index: 1,
                    seq,
                    rx_ns: t,
                    pose: native_pose_standing(p0, QUAT_IDENTITY, [0.0; 3], [0.0; 3], uni),
                }],
            );
            seq += 1;
        }
        assert_eq!(engine.hands[0].state, FallbackHandState::Armed);
        // Both virtual hands are suppressed immediately whenever fallback is enabled.
        assert!(engine.is_virtual_hand_suppressed(0));
        assert!(engine.is_virtual_hand_suppressed(1));

        // 2. Native freezes at P0 while hand moves 35 cm away -> divergence confirmed after 30 ms.
        let p_far = [0.35, 1.0, 0.0];
        for step in 0..5u64 {
            let t = t0 + 100_000_000 + step * 12_000_000;
            engine.on_hand_bone(
                0,
                HandBoneSample {
                    pose: RigidPose {
                        pos: p_far,
                        rot: QUAT_IDENTITY,
                    },
                    vel: Some([0.5, 0.0, 0.0]),
                    ang_vel: Some([0.0; 3]),
                    pose_sequence: pose_seq,
                    calibration_generation: 1,
                    solved_at_ns: t,
                    fallback_revision: 1,
                },
            );
            pose_seq += 1;
            let _ = engine.step(
                t,
                &[NativePoseSample {
                    device_index: 1,
                    seq,
                    rx_ns: t,
                    pose: native_pose_standing(p0, QUAT_IDENTITY, [0.0; 3], [0.0; 3], uni),
                }],
            );
            seq += 1;
        }
        assert_eq!(engine.hands[0].state, FallbackHandState::Overriding);
        assert!(engine.hands[0].raw_tainted);
        // Feeder must report Occluded while overriding, never synthetic Ok.
        let feeder = engine
            .feeder_native_override(1, t0 + 160_000_000)
            .expect("tainted slot must use native side-channel");
        assert!(!feeder.pose_is_valid);

        // 3. Hand moves BACK to P0 while native is STILL frozen at P0 -> must NOT falsely recover!
        for step in 0..8u64 {
            let t = t0 + 300_000_000 + step * 12_000_000;
            engine.on_hand_bone(
                0,
                HandBoneSample {
                    pose: RigidPose {
                        pos: p0,
                        rot: QUAT_IDENTITY,
                    },
                    vel: Some([0.0; 3]),
                    ang_vel: Some([0.0; 3]),
                    pose_sequence: pose_seq,
                    calibration_generation: 1,
                    solved_at_ns: t,
                    fallback_revision: 1,
                },
            );
            pose_seq += 1;
            let _ = engine.step(
                t,
                &[NativePoseSample {
                    device_index: 1,
                    seq,
                    rx_ns: t,
                    pose: native_pose_standing(p0, QUAT_IDENTITY, [0.0; 3], [0.0; 3], uni),
                }],
            );
            seq += 1;
        }
        assert_eq!(engine.hands[0].state, FallbackHandState::Overriding);
        assert_eq!(
            engine.hands[0].reason,
            FallbackHandReason::AwaitingNativeMotion
        );

        // 4. Native truly recovers and translates coherently with hand over >= 2x40ms windows.
        for step in 0..12u64 {
            let t = t0 + 450_000_000 + step * 12_000_000;
            let p_live = [0.01 * (step as f64), 1.0, 0.0];
            engine.on_hand_bone(
                0,
                HandBoneSample {
                    pose: RigidPose {
                        pos: p_live,
                        rot: QUAT_IDENTITY,
                    },
                    vel: Some([0.8, 0.0, 0.0]),
                    ang_vel: Some([0.0; 3]),
                    pose_sequence: pose_seq,
                    calibration_generation: 1,
                    solved_at_ns: t,
                    fallback_revision: 1,
                },
            );
            pose_seq += 1;
            let _ = engine.step(
                t,
                &[NativePoseSample {
                    device_index: 1,
                    seq,
                    rx_ns: t,
                    pose: native_pose_standing(
                        p_live,
                        QUAT_IDENTITY,
                        [0.8, 0.0, 0.0],
                        [0.0; 3],
                        uni,
                    ),
                }],
            );
            seq += 1;
        }
        assert!(matches!(
            engine.hands[0].state,
            FallbackHandState::Recovering | FallbackHandState::Armed
        ));
    }

    #[test]
    fn stall_and_disconnect_takeover_keeps_pose_alive_and_revokes_cleanly_on_disable() {
        let uni = UniverseTranslation {
            translation: [0.0; 3],
            yaw: 0.0,
        };
        let mut engine = FallbackEngine::new();
        engine.set_negotiated(true);
        engine.set_hook_status(FallbackHookStatus::Active);
        engine.update_universe(Some(uni));
        engine.update_candidates(&[ControllerCandidate {
            side: 0,
            device_index: 2,
            serial: "CTRL-STALL".into(),
            connected: true,
        }]);
        engine.mark_self_check_verified_for_test(0);

        let t0 = 2_000_000_000u64;
        engine.on_eligibility_update(ready_eligibility(1, 1, t0));
        // Virtual hand trackers must ALREADY be suppressed before calibration/Armed completes.
        assert!(engine.is_virtual_hand_suppressed(0));
        assert!(engine.is_virtual_hand_suppressed(1));

        let p0 = [0.0, 1.0, 0.0];
        for i in 0..3u64 {
            let t = t0 + i * 25_000_000;
            engine.on_hand_bone(
                0,
                HandBoneSample {
                    pose: RigidPose {
                        pos: p0,
                        rot: QUAT_IDENTITY,
                    },
                    vel: Some([0.0; 3]),
                    ang_vel: Some([0.0; 3]),
                    pose_sequence: i + 1,
                    calibration_generation: 1,
                    solved_at_ns: t,
                    fallback_revision: 1,
                },
            );
            let _ = engine.step(
                t,
                &[NativePoseSample {
                    device_index: 2,
                    seq: i + 1,
                    rx_ns: t,
                    pose: native_pose_standing(p0, QUAT_IDENTITY, [0.0; 3], [0.0; 3], uni),
                }],
            );
        }
        assert_eq!(engine.hands[0].state, FallbackHandState::Armed);
        assert_eq!(engine.suppress_native_sides(), [false, false]);
        assert_eq!(engine.intercept_loss_sides(), [true, false]);

        // Native driver stops sending callbacks for 100 ms while bone keeps updating -> Stall override!
        let t_stall = t0 + 150_000_000;
        engine.on_hand_bone(
            0,
            HandBoneSample {
                pose: RigidPose {
                    pos: [0.05, 1.0, 0.0],
                    rot: QUAT_IDENTITY,
                },
                vel: Some([0.3, 0.0, 0.0]),
                ang_vel: Some([0.0; 3]),
                pose_sequence: 10,
                calibration_generation: 1,
                solved_at_ns: t_stall,
                fallback_revision: 1,
            },
        );
        let subs = engine.step(t_stall, &[]);
        assert_eq!(engine.hands[0].state, FallbackHandState::Overriding);
        assert_eq!(engine.hands[0].reason, FallbackHandReason::Stalled);
        assert_eq!(engine.suppress_native_sides(), [true, false]);
        assert_eq!(subs.len(), 1);
        assert!(subs[0].pose.pose_is_valid);

        // Controller wireless sleep / RF disconnect while calibrated & eligible -> SlimeVR keeps
        // driving the controller pose (`device_is_connected = true`), while feeder still reports
        // `Disconnected` to SlimeVR so no feedback loop occurs.
        let t_disc = t_stall + 10_000_000;
        let disc_pose = FullDriverPose {
            device_is_connected: false,
            ..FullDriverPose::default()
        };
        engine.on_hand_bone(
            0,
            HandBoneSample {
                pose: RigidPose {
                    pos: [0.08, 1.0, 0.0],
                    rot: QUAT_IDENTITY,
                },
                vel: Some([0.2, 0.0, 0.0]),
                ang_vel: Some([0.0; 3]),
                pose_sequence: 11,
                calibration_generation: 1,
                solved_at_ns: t_disc,
                fallback_revision: 1,
            },
        );
        let subs = engine.step(
            t_disc,
            &[NativePoseSample {
                device_index: 2,
                seq: 100,
                rx_ns: t_disc,
                pose: disc_pose,
            }],
        );
        assert_eq!(engine.hands[0].state, FallbackHandState::Overriding);
        assert_eq!(engine.hands[0].reason, FallbackHandReason::TrackingLost);
        assert_eq!(subs.len(), 1);
        assert!(subs[0].pose.device_is_connected);
        assert!(subs[0].pose.pose_is_valid);
        let feeder = engine
            .feeder_native_override(2, t_disc)
            .expect("overridden disconnected slot must still report native status to feeder");
        assert!(!feeder.device_is_connected);

        // Disabling fallback while controller is still physically disconnected revokes cleanly
        // by emitting the real `device_is_connected = false` frame to SteamVR.
        let mut disabled = ready_eligibility(2, 1, t0);
        disabled.fallback_enabled = false;
        engine.on_eligibility_update(disabled);
        let subs = engine.step(t_disc + 10_000_000, &[]);
        assert_eq!(engine.hands[0].state, FallbackHandState::Unavailable);
        assert_eq!(subs.len(), 1);
        assert!(!subs[0].pose.device_is_connected);
    }

    #[test]
    fn self_check_requires_distinct_native_sequences_and_candidate_swap_revokes_old_index() {
        let uni = UniverseTranslation {
            translation: [0.0; 3],
            yaw: 0.0,
        };
        let mut engine = FallbackEngine::new();
        engine.set_negotiated(true);
        engine.set_hook_status(FallbackHookStatus::Active);
        engine.update_universe(Some(uni));
        engine.update_candidates(&[ControllerCandidate {
            side: 0,
            device_index: 1,
            serial: "CTRL-OLD".into(),
            connected: true,
        }]);
        let t0 = 3_000_000_000u64;
        engine.on_eligibility_update(ready_eligibility(1, 1, t0));
        let p0 = [0.1, 1.0, -0.2];
        let _ = engine.step(
            t0,
            &[NativePoseSample {
                device_index: 1,
                seq: 1,
                rx_ns: t0,
                pose: native_pose_standing(p0, QUAT_IDENTITY, [0.0; 3], [0.0; 3], uni),
            }],
        );
        // Polling the same seq=1 three times must only count ONCE.
        let raw = RigidPose {
            pos: p0,
            rot: QUAT_IDENTITY,
        };
        engine.observe_self_check(0, raw);
        engine.observe_self_check(0, raw);
        engine.observe_self_check(0, raw);
        assert!(!engine.hands[0].self_check_verified);

        // Two additional distinct sequences complete self-check.
        for seq in 2..=3u64 {
            let t = t0 + seq * 10_000_000;
            let _ = engine.step(
                t,
                &[NativePoseSample {
                    device_index: 1,
                    seq,
                    rx_ns: t,
                    pose: native_pose_standing(p0, QUAT_IDENTITY, [0.0; 3], [0.0; 3], uni),
                }],
            );
            engine.observe_self_check(0, raw);
        }
        assert!(engine.hands[0].self_check_verified);

        // Calibrate and enter Overriding on device_index 1.
        for i in 0..3u64 {
            let t = t0 + 40_000_000 + i * 25_000_000;
            engine.on_hand_bone(
                0,
                HandBoneSample {
                    pose: raw,
                    vel: Some([0.0; 3]),
                    ang_vel: Some([0.0; 3]),
                    pose_sequence: i + 1,
                    calibration_generation: 1,
                    solved_at_ns: t,
                    fallback_revision: 1,
                },
            );
            let _ = engine.step(
                t,
                &[NativePoseSample {
                    device_index: 1,
                    seq: 4 + i,
                    rx_ns: t,
                    pose: native_pose_standing(p0, QUAT_IDENTITY, [0.0; 3], [0.0; 3], uni),
                }],
            );
        }
        let t_lost = t0 + 100_000_000;
        engine.on_hand_bone(
            0,
            HandBoneSample {
                pose: raw,
                vel: Some([0.0; 3]),
                ang_vel: Some([0.0; 3]),
                pose_sequence: 20,
                calibration_generation: 1,
                solved_at_ns: t_lost,
                fallback_revision: 1,
            },
        );
        let _ = engine.step(
            t_lost,
            &[NativePoseSample {
                device_index: 1,
                seq: 20,
                rx_ns: t_lost,
                pose: FullDriverPose {
                    device_is_connected: true,
                    pose_is_valid: false,
                    tracking_result: TRACKING_RESULT_RUNNING_OUT_OF_RANGE,
                    ..FullDriverPose::default()
                },
            }],
        );
        assert_eq!(engine.hands[0].state, FallbackHandState::Overriding);

        // Replace candidate with device_index 5 -> must emit revocation specifically to OLD index 1!
        engine.update_candidates(&[ControllerCandidate {
            side: 0,
            device_index: 5,
            serial: "CTRL-NEW".into(),
            connected: true,
        }]);
        let subs = engine.step(t_lost + 10_000_000, &[]);
        assert_eq!(subs.len(), 1);
        assert_eq!(subs[0].device_index, 1);
        assert!(!subs[0].pose.pose_is_valid);
    }

    #[test]
    fn disabling_fallback_after_override_clears_taint_so_feeder_never_sticks_occluded() {
        let uni = UniverseTranslation {
            translation: [0.0; 3],
            yaw: 0.0,
        };
        let mut engine = FallbackEngine::new();
        engine.set_negotiated(true);
        engine.set_hook_status(FallbackHookStatus::Active);
        engine.update_universe(Some(uni));
        engine.update_candidates(&[ControllerCandidate {
            side: 0,
            device_index: 1,
            serial: "CTRL-LEFT".into(),
            connected: true,
        }]);
        // Before any hook callback arrives for an untainted controller, feeder must pass through
        // `None` (trusting GetRawTrackedDevicePoses) rather than synthesizing a bogus Occluded frame.
        assert!(engine.feeder_native_override(1, 1_000_000).is_none());

        engine.mark_self_check_verified_for_test(0);
        let t0 = 4_000_000_000u64;
        engine.on_eligibility_update(ready_eligibility(1, 1, t0));
        let p0 = [0.0, 1.0, 0.0];
        for i in 0..3u64 {
            let t = t0 + i * 25_000_000;
            engine.on_hand_bone(
                0,
                HandBoneSample {
                    pose: RigidPose {
                        pos: p0,
                        rot: QUAT_IDENTITY,
                    },
                    vel: Some([0.0; 3]),
                    ang_vel: Some([0.0; 3]),
                    pose_sequence: i + 1,
                    calibration_generation: 1,
                    solved_at_ns: t,
                    fallback_revision: 1,
                },
            );
            let _ = engine.step(
                t,
                &[NativePoseSample {
                    device_index: 1,
                    seq: i + 1,
                    rx_ns: t,
                    pose: native_pose_standing(p0, QUAT_IDENTITY, [0.0; 3], [0.0; 3], uni),
                }],
            );
        }

        // Trigger optical tracking loss -> enters Overriding and marks raw_tainted = true.
        let t_lost = t0 + 80_000_000;
        engine.on_hand_bone(
            0,
            HandBoneSample {
                pose: RigidPose {
                    pos: [0.1, 1.0, 0.0],
                    rot: QUAT_IDENTITY,
                },
                vel: Some([0.0; 3]),
                ang_vel: Some([0.0; 3]),
                pose_sequence: 10,
                calibration_generation: 1,
                solved_at_ns: t_lost,
                fallback_revision: 1,
            },
        );
        let _ = engine.step(
            t_lost,
            &[NativePoseSample {
                device_index: 1,
                seq: 10,
                rx_ns: t_lost,
                pose: FullDriverPose {
                    device_is_connected: true,
                    pose_is_valid: false,
                    tracking_result: TRACKING_RESULT_RUNNING_OUT_OF_RANGE,
                    ..FullDriverPose::default()
                },
            }],
        );
        assert_eq!(engine.hands[0].state, FallbackHandState::Overriding);
        assert!(engine.hands[0].raw_tainted);

        // User disables fallback -> RunFrame disarms hook (Disabled) so no new hook callbacks arrive.
        let mut disabled = ready_eligibility(2, 1, t0);
        disabled.fallback_enabled = false;
        engine.on_eligibility_update(disabled);
        engine.set_hook_status(FallbackHookStatus::Disabled);
        let subs = engine.step(t_lost + 10_000_000, &[]);
        assert_eq!(subs.len(), 1);
        assert!(!engine.hands[0].raw_tainted);

        // 500 ms later (well past STALL_TIMEOUT_NS) with zero new hook samples: feeder MUST NOT
        // synthesize a stalled Occluded override; it returns None so raw OpenVR poses flow at full TPS.
        assert!(
            engine
                .feeder_native_override(1, t_lost + 500_000_000)
                .is_none()
        );
    }

    #[test]
    fn arm_length_mismatch_neither_hijacks_live_controller_nor_traps_override_recovery() {
        let uni = UniverseTranslation {
            translation: [0.0; 3],
            yaw: 0.0,
        };
        let mut engine = FallbackEngine::new();
        engine.set_negotiated(true);
        engine.set_hook_status(FallbackHookStatus::Active);
        engine.update_universe(Some(uni));
        engine.update_candidates(&[ControllerCandidate {
            side: 0,
            device_index: 1,
            serial: "CTRL-ARM-MISMATCH".into(),
            connected: true,
        }]);
        engine.mark_self_check_verified_for_test(0);

        let t0 = 5_000_000_000u64;
        engine.on_eligibility_update(ready_eligibility(1, 1, t0));
        let p0 = [-0.25, 0.85, 0.0];
        let mut seq = 1u64;
        let mut pose_seq = 1u64;
        for step in 0..3u64 {
            let t = t0 + step * 25_000_000;
            engine.on_hand_bone(
                0,
                HandBoneSample {
                    pose: RigidPose {
                        pos: p0,
                        rot: QUAT_IDENTITY,
                    },
                    vel: Some([0.0; 3]),
                    ang_vel: Some([0.0; 3]),
                    pose_sequence: pose_seq,
                    calibration_generation: 1,
                    solved_at_ns: t,
                    fallback_revision: 1,
                },
            );
            pose_seq += 1;
            let _ = engine.step(
                t,
                &[NativePoseSample {
                    device_index: 1,
                    seq,
                    rx_ns: t,
                    pose: native_pose_standing(p0, QUAT_IDENTITY, [0.0; 3], [0.0; 3], uni),
                }],
            );
            seq += 1;
        }
        assert_eq!(engine.hands[0].state, FallbackHandState::Armed);

        // 1. User bends elbow 90 deg and holds controller completely stationary (`vel = 0`),
        // producing a static 30 cm arm-length mismatch (> d_enter = 20 cm and > d_exit = 14 cm).
        // Because the live controller moved there together with the arm and paused, it must stay Armed!
        for step in 1..=20u64 {
            let t = t0 + 50_000_000 + step * 15_000_000;
            let frac = (step as f64 / 10.0).min(1.0);
            let ctrl_pos = [-0.25, 0.85 + 0.35 * frac, -0.35 * frac];
            let synth_pos = [-0.25, 0.85 + 0.35 * frac, -0.65 * frac]; // 30 cm mismatch when frac == 1.0
            let vel = if step <= 10 {
                [0.0, 2.3, -2.3]
            } else {
                [0.0; 3]
            };
            engine.on_hand_bone(
                0,
                HandBoneSample {
                    pose: RigidPose {
                        pos: synth_pos,
                        rot: QUAT_IDENTITY,
                    },
                    vel: Some(vel),
                    ang_vel: Some([0.0; 3]),
                    pose_sequence: pose_seq,
                    calibration_generation: 1,
                    solved_at_ns: t,
                    fallback_revision: 1,
                },
            );
            pose_seq += 1;
            let _ = engine.step(
                t,
                &[NativePoseSample {
                    device_index: 1,
                    seq,
                    rx_ns: t,
                    pose: native_pose_standing(ctrl_pos, QUAT_IDENTITY, vel, [0.0; 3], uni),
                }],
            );
            seq += 1;
        }
        assert_eq!(engine.hands[0].state, FallbackHandState::Armed);

        // 2. Genuine optical loss occurs -> enters Overriding (TrackingLost).
        let t_lost = t0 + 400_000_000;
        engine.on_hand_bone(
            0,
            HandBoneSample {
                pose: RigidPose {
                    pos: [-0.25, 1.20, -0.65],
                    rot: QUAT_IDENTITY,
                },
                vel: Some([0.0; 3]),
                ang_vel: Some([0.0; 3]),
                pose_sequence: pose_seq,
                calibration_generation: 1,
                solved_at_ns: t_lost,
                fallback_revision: 1,
            },
        );
        pose_seq += 1;
        let _ = engine.step(
            t_lost,
            &[NativePoseSample {
                device_index: 1,
                seq,
                rx_ns: t_lost,
                pose: FullDriverPose {
                    device_is_connected: true,
                    pose_is_valid: false,
                    tracking_result: TRACKING_RESULT_RUNNING_OUT_OF_RANGE,
                    ..FullDriverPose::default()
                },
            }],
        );
        seq += 1;
        assert_eq!(engine.hands[0].state, FallbackHandState::Overriding);

        // 3. Controller regains tracking while STILL having the 30 cm arm-length mismatch
        // (`divergence_m = 0.30 > d_exit = 0.14`), and user moves arm coherently -> must recover
        // cleanly back to Armed without bouncing or getting stuck in Overriding!
        for step in 0..40u64 {
            let t = t_lost + 20_000_000 + step * 12_000_000;
            let dx = 0.012 * (step as f64);
            let ctrl_pos = [-0.25 + dx, 1.20, -0.35];
            let synth_pos = [-0.25 + dx, 1.20, -0.65];
            engine.on_hand_bone(
                0,
                HandBoneSample {
                    pose: RigidPose {
                        pos: synth_pos,
                        rot: QUAT_IDENTITY,
                    },
                    vel: Some([1.0, 0.0, 0.0]),
                    ang_vel: Some([0.0; 3]),
                    pose_sequence: pose_seq,
                    calibration_generation: 1,
                    solved_at_ns: t,
                    fallback_revision: 1,
                },
            );
            pose_seq += 1;
            let _ = engine.step(
                t,
                &[NativePoseSample {
                    device_index: 1,
                    seq,
                    rx_ns: t,
                    pose: native_pose_standing(
                        ctrl_pos,
                        QUAT_IDENTITY,
                        [1.0, 0.0, 0.0],
                        [0.0; 3],
                        uni,
                    ),
                }],
            );
            seq += 1;
        }
        assert_eq!(engine.hands[0].state, FallbackHandState::Armed);
    }

    #[test]
    fn stall_override_recovers_under_short_configured_arm_length_and_unmanaged_hand_never_stalls_feeder()
     {
        let mut engine = FallbackEngine::new();
        let uni = UniverseTranslation::default();
        engine.set_negotiated(true);
        engine.set_hook_status(FallbackHookStatus::Active);
        engine.update_universe(Some(uni));
        engine.update_candidates(&[
            ControllerCandidate {
                side: 0,
                device_index: 1,
                serial: "LHR-CTRL-L".to_owned(),
                connected: true,
            },
            ControllerCandidate {
                side: 1,
                device_index: 2,
                serial: "LHR-CTRL-R".to_owned(),
                connected: true,
            },
        ]);
        engine.mark_self_check_verified_for_test(0);

        let t0 = 1_000_000_000u64;
        // Left hand Ready, Right hand MissingHandImu (`Unavailable`).
        engine.on_eligibility_update(ready_eligibility(1, 1, t0));
        let mut seq = 1u64;
        let mut pose_seq = 1u64;

        // 1. Calibrate Left hand while configured arm length is ~2.3x shorter than real reach
        //    (configured 0.28 m vs real 0.65 m). Right hand receives 1 native sample in Unavailable.
        for i in 0..25u64 {
            let t = t0 + i * 12_000_000;
            engine.on_hand_bone(
                0,
                HandBoneSample {
                    pose: RigidPose {
                        pos: [-0.20, 1.35, -0.28],
                        rot: QUAT_IDENTITY,
                    },
                    vel: Some([0.0; 3]),
                    ang_vel: Some([0.0; 3]),
                    pose_sequence: pose_seq,
                    calibration_generation: 1,
                    solved_at_ns: t,
                    fallback_revision: 1,
                },
            );
            pose_seq += 1;
            let _ = engine.step(
                t,
                &[
                    NativePoseSample {
                        device_index: 1,
                        seq,
                        rx_ns: t,
                        pose: native_pose_standing(
                            [-0.20, 1.35, -0.65],
                            QUAT_IDENTITY,
                            [0.0; 3],
                            [0.0; 3],
                            uni,
                        ),
                    },
                    NativePoseSample {
                        device_index: 2,
                        seq: seq + 1,
                        rx_ns: t,
                        pose: native_pose_standing(
                            [0.20, 1.35, -0.65],
                            QUAT_IDENTITY,
                            [0.0; 3],
                            [0.0; 3],
                            uni,
                        ),
                    },
                ],
            );
            seq += 2;
        }
        assert_eq!(engine.hands[0].state, FallbackHandState::Armed);
        assert_eq!(engine.hands[1].state, FallbackHandState::Unavailable);

        // Unmanaged right hand (`Unavailable`, `!raw_tainted`) must NOT be overridden as stalled/Occluded
        // after > 80 ms without new hook samples.
        assert!(
            engine.feeder_native_override(2, t0 + 600_000_000).is_none(),
            "untainted Unavailable hand must use SteamVR GetRawTrackedDevicePoses instead of stalling to Occluded"
        );

        // 2. Left controller stalls (> 80 ms without native update while arm moves) -> enters Overriding
        //    with `override_needs_liveness = true` (requiring correlated translation to exit!).
        let t_stall = t0 + 450_000_000;
        engine.on_hand_bone(
            0,
            HandBoneSample {
                pose: RigidPose {
                    pos: [-0.10, 1.35, -0.28],
                    rot: QUAT_IDENTITY,
                },
                vel: Some([0.6, 0.0, 0.0]),
                ang_vel: Some([0.0; 3]),
                pose_sequence: pose_seq,
                calibration_generation: 1,
                solved_at_ns: t_stall,
                fallback_revision: 1,
            },
        );
        pose_seq += 1;
        let _ = engine.step(t_stall, &[]);
        assert_eq!(engine.hands[0].state, FallbackHandState::Overriding);
        assert!(engine.hands[0].override_needs_liveness);

        // 3. Left controller resumes optical updates and user swings arm horizontally:
        //    because configured arm is 2.3x shorter (`0.28 m` vs `0.65 m`), real tangential
        //    displacement `dn` is 2.32x synthetic FK displacement `df` (`|dn - df| = 1.32 * |df|`).
        //    Must prove correlated liveness, transition `Overriding -> Recovering -> Armed`,
        //    and clear `raw_tainted` on handback!
        for step in 0..45u64 {
            let t = t_stall + 20_000_000 + step * 12_000_000;
            let df_x = 0.008 * (step as f64);
            let dn_x = 2.32 * df_x;
            engine.on_hand_bone(
                0,
                HandBoneSample {
                    pose: RigidPose {
                        pos: [-0.20 + df_x, 1.35, -0.28],
                        rot: QUAT_IDENTITY,
                    },
                    vel: Some([0.65, 0.0, 0.0]),
                    ang_vel: Some([0.0; 3]),
                    pose_sequence: pose_seq,
                    calibration_generation: 1,
                    solved_at_ns: t,
                    fallback_revision: 1,
                },
            );
            pose_seq += 1;
            let _ = engine.step(
                t,
                &[NativePoseSample {
                    device_index: 1,
                    seq,
                    rx_ns: t,
                    pose: native_pose_standing(
                        [-0.20 + dn_x, 1.35, -0.30],
                        QUAT_IDENTITY,
                        [1.5, 0.0, 0.0],
                        [0.0; 3],
                        uni,
                    ),
                }],
            );
            seq += 1;
        }
        assert_eq!(engine.hands[0].state, FallbackHandState::Armed);
        assert!(
            !engine.hands[0].raw_tainted,
            "Recovering -> Armed handback must clear raw_tainted"
        );
    }

    #[test]
    fn stall_override_recovers_at_standstill_and_during_slow_motion_while_blocking_diverged_stall_return()
     {
        let uni = UniverseTranslation::default();
        let mut engine = FallbackEngine::new();
        engine.set_negotiated(true);
        engine.set_hook_status(FallbackHookStatus::Active);
        engine.update_universe(Some(uni));
        engine.update_candidates(&[ControllerCandidate {
            side: 0,
            device_index: 1,
            serial: "CTRL-STALL-SLOW".to_owned(),
            connected: true,
        }]);
        engine.mark_self_check_verified_for_test(0);

        let t0 = 6_000_000_000u64;
        engine.on_eligibility_update(ready_eligibility(1, 1, t0));
        let p0 = [-0.22, 1.15, -0.35];
        let mut seq = 1u64;
        let mut pose_seq = 1u64;

        // 1. Calibrate at standstill P0.
        for i in 0..4u64 {
            let t = t0 + i * 20_000_000;
            engine.on_hand_bone(
                0,
                HandBoneSample {
                    pose: RigidPose {
                        pos: p0,
                        rot: QUAT_IDENTITY,
                    },
                    vel: Some([0.0; 3]),
                    ang_vel: Some([0.0; 3]),
                    pose_sequence: pose_seq,
                    calibration_generation: 1,
                    solved_at_ns: t,
                    fallback_revision: 1,
                },
            );
            pose_seq += 1;
            let _ = engine.step(
                t,
                &[NativePoseSample {
                    device_index: 1,
                    seq,
                    rx_ns: t,
                    pose: native_pose_standing(p0, QUAT_IDENTITY, [0.0; 3], [0.0; 3], uni),
                }],
            );
            seq += 1;
        }
        assert_eq!(engine.hands[0].state, FallbackHandState::Armed);

        // 2. Callback stall (>= 80 ms) while user's hand stays completely stationary at P0 -> Overriding (Stalled).
        let t_stall = t0 + 150_000_000;
        engine.on_hand_bone(
            0,
            HandBoneSample {
                pose: RigidPose {
                    pos: p0,
                    rot: QUAT_IDENTITY,
                },
                vel: Some([0.0; 3]),
                ang_vel: Some([0.0; 3]),
                pose_sequence: pose_seq,
                calibration_generation: 1,
                solved_at_ns: t_stall,
                fallback_revision: 1,
            },
        );
        pose_seq += 1;
        let _ = engine.step(t_stall, &[]);
        assert_eq!(engine.hands[0].state, FallbackHandState::Overriding);
        assert_eq!(engine.hands[0].reason, FallbackHandReason::Stalled);
        assert!(engine.hands[0].raw_tainted);

        // 3. Optical stream resumes at 90 Hz right at P0 with ZERO hand movement (`vel = 0`):
        //    must recover cleanly to `Armed` and clear `raw_tainted` (no permanent `Occluded / TPS 0`).
        for step in 1..=25u64 {
            let t = t_stall + step * 11_000_000;
            engine.on_hand_bone(
                0,
                HandBoneSample {
                    pose: RigidPose {
                        pos: p0,
                        rot: QUAT_IDENTITY,
                    },
                    vel: Some([0.0; 3]),
                    ang_vel: Some([0.0; 3]),
                    pose_sequence: pose_seq,
                    calibration_generation: 1,
                    solved_at_ns: t,
                    fallback_revision: 1,
                },
            );
            pose_seq += 1;
            let _ = engine.step(
                t,
                &[NativePoseSample {
                    device_index: 1,
                    seq,
                    rx_ns: t,
                    pose: native_pose_standing(p0, QUAT_IDENTITY, [0.0; 3], [0.0; 3], uni),
                }],
            );
            seq += 1;
        }
        assert_eq!(engine.hands[0].state, FallbackHandState::Armed);
        assert!(!engine.hands[0].raw_tainted);
        let feeder_ov = engine
            .feeder_native_override(1, t_stall + 275_000_000)
            .expect("Armed hand emits healthy native pose through feeder side-channel");
        assert!(feeder_ov.device_is_connected && feeder_ov.pose_is_valid);
        assert_eq!(feeder_ov.tracking_result, TRACKING_RESULT_RUNNING_OK);

        // 4. Now stall again, move hand 35 cm away (> d_enter = 20 cm) during the stall, and return
        //    hand to P0 while native resumes STILL frozen at pre-stall P0 -> must NOT falsely recover.
        let t_stall2 = t_stall + 450_000_000;
        engine.on_hand_bone(
            0,
            HandBoneSample {
                pose: RigidPose {
                    pos: [-0.22 + 0.35, 1.15, -0.35],
                    rot: QUAT_IDENTITY,
                },
                vel: Some([0.4, 0.0, 0.0]),
                ang_vel: Some([0.0; 3]),
                pose_sequence: pose_seq,
                calibration_generation: 1,
                solved_at_ns: t_stall2,
                fallback_revision: 1,
            },
        );
        pose_seq += 1;
        let _ = engine.step(t_stall2, &[]);
        assert_eq!(engine.hands[0].state, FallbackHandState::Overriding);

        for step in 1..=10u64 {
            let t = t_stall2 + step * 11_000_000;
            engine.on_hand_bone(
                0,
                HandBoneSample {
                    pose: RigidPose {
                        pos: p0,
                        rot: QUAT_IDENTITY,
                    },
                    vel: Some([0.0; 3]),
                    ang_vel: Some([0.0; 3]),
                    pose_sequence: pose_seq,
                    calibration_generation: 1,
                    solved_at_ns: t,
                    fallback_revision: 1,
                },
            );
            pose_seq += 1;
            let _ = engine.step(
                t,
                &[NativePoseSample {
                    device_index: 1,
                    seq,
                    rx_ns: t,
                    pose: native_pose_standing(p0, QUAT_IDENTITY, [0.0; 3], [0.0; 3], uni),
                }],
            );
            seq += 1;
        }
        assert_eq!(engine.hands[0].state, FallbackHandState::Overriding);
        assert_eq!(
            engine.hands[0].reason,
            FallbackHandReason::AwaitingNativeMotion
        );

        // 5. Slow casual hand movement at 0.12 m/s (<= 0.25 m/s) EVEN with 2.2x short configured arm
        //    (real hand moves 0.12 m/s while synthetic moves only 0.055 m/s, and divergence > d_exit):
        //    multi-scale liveness proof must recover cleanly to `Armed` and clear `raw_tainted`!
        let t_slow0 = t_stall2 + 200_000_000;
        for step in 0..70u64 {
            let dt_s = (step as f64) * 0.011;
            let t = t_slow0 + step * 11_000_000;
            let dn_x = 0.12 * dt_s;
            let df_x = dn_x / 2.2;
            engine.on_hand_bone(
                0,
                HandBoneSample {
                    pose: RigidPose {
                        pos: [p0[0] + df_x, p0[1], p0[2] - 0.25],
                        rot: QUAT_IDENTITY,
                    },
                    vel: Some([0.055, 0.0, 0.0]),
                    ang_vel: Some([0.0; 3]),
                    pose_sequence: pose_seq,
                    calibration_generation: 1,
                    solved_at_ns: t,
                    fallback_revision: 1,
                },
            );
            pose_seq += 1;
            let _ = engine.step(
                t,
                &[NativePoseSample {
                    device_index: 1,
                    seq,
                    rx_ns: t,
                    pose: native_pose_standing(
                        [p0[0] + dn_x, p0[1], p0[2]],
                        QUAT_IDENTITY,
                        [0.12, 0.0, 0.0],
                        [0.0; 3],
                        uni,
                    ),
                }],
            );
            seq += 1;
        }
        assert_eq!(engine.hands[0].state, FallbackHandState::Armed);
        assert!(!engine.hands[0].raw_tainted);

        // Near-zero monotonic timestamps (< 640 ms) must not false-trigger saturating_sub windows,
        // and candidate deactivation (`connected: false`) must report `device_is_connected = false`
        // through `feeder_native_override` even before a disconnect hook pose arrives.
        let mut early_hist = VecDeque::new();
        early_hist.push_back((0, [0.0, 0.0, 0.0], [0.0, 0.0, 0.0]));
        early_hist.push_back((20_000_000, [0.02, 0.0, 0.0], [0.02, 0.0, 0.0]));
        early_hist.push_back((45_000_000, [0.04, 0.0, 0.0], [0.04, 0.0, 0.0]));
        assert!(
            !prove_correlated_translation(&early_hist),
            "45 ms total history near t=0 must not spoof 2x40ms/2x320ms windows via saturating_sub"
        );
        engine.update_candidates(&[ControllerCandidate {
            side: 0,
            device_index: 1,
            serial: "CTRL-STALL-SLOW".to_owned(),
            connected: false,
        }]);
        let deact_ov = engine
            .feeder_native_override(1, t_slow0 + 800_000_000)
            .expect("deactivated candidate reports disconnect override");
        assert!(!deact_ov.device_is_connected);
    }

    #[test]
    fn high_rate_500hz_slow_motion_and_mismatched_standstill_stall_recover_and_deactivated_removal_revokes_disconnected()
     {
        let uni = UniverseTranslation::default();
        let mut engine = FallbackEngine::new();
        engine.set_negotiated(true);
        engine.set_hook_status(FallbackHookStatus::Active);
        engine.update_universe(Some(uni));
        engine.update_candidates(&[ControllerCandidate {
            side: 0,
            device_index: 1,
            serial: "CTRL-500HZ".to_owned(),
            connected: true,
        }]);
        engine.mark_self_check_verified_for_test(0);

        let t0 = 10_000_000_000u64;
        engine.on_eligibility_update(ready_eligibility(1, 1, t0));
        let p0 = [-0.20, 1.20, -0.35];
        let mut seq = 1u64;
        let mut pose_seq = 1u64;

        // 1. Calibrate at P0.
        for i in 0..4u64 {
            let t = t0 + i * 25_000_000;
            engine.on_hand_bone(
                0,
                HandBoneSample {
                    pose: RigidPose {
                        pos: p0,
                        rot: QUAT_IDENTITY,
                    },
                    vel: Some([0.0; 3]),
                    ang_vel: Some([0.0; 3]),
                    pose_sequence: pose_seq,
                    calibration_generation: 1,
                    solved_at_ns: t,
                    fallback_revision: 1,
                },
            );
            pose_seq += 1;
            let _ = engine.step(
                t,
                &[NativePoseSample {
                    device_index: 1,
                    seq,
                    rx_ns: t,
                    pose: native_pose_standing(p0, QUAT_IDENTITY, [0.0; 3], [0.0; 3], uni),
                }],
            );
            seq += 1;
        }
        assert_eq!(engine.hands[0].state, FallbackHandState::Armed);

        // 2. Introduce a 16 cm static arm-length offset (`d_exit = 14 cm <= 16 cm <= d_enter = 20 cm`)
        //    while Armed at standstill, then trigger an 85 ms callback stall -> Overriding.
        let p_arm_mismatch = [p0[0], p0[1], p0[2] + 0.16];
        let t_pre = t0 + 85_000_000;
        engine.on_hand_bone(
            0,
            HandBoneSample {
                pose: RigidPose {
                    pos: p_arm_mismatch,
                    rot: QUAT_IDENTITY,
                },
                vel: Some([0.0; 3]),
                ang_vel: Some([0.0; 3]),
                pose_sequence: pose_seq,
                calibration_generation: 1,
                solved_at_ns: t_pre,
                fallback_revision: 1,
            },
        );
        pose_seq += 1;
        let _ = engine.step(
            t_pre,
            &[NativePoseSample {
                device_index: 1,
                seq,
                rx_ns: t_pre,
                pose: native_pose_standing(p0, QUAT_IDENTITY, [0.0; 3], [0.0; 3], uni),
            }],
        );
        seq += 1;
        assert_eq!(engine.hands[0].state, FallbackHandState::Armed);

        let t_stall = t_pre + 90_000_000;
        engine.on_hand_bone(
            0,
            HandBoneSample {
                pose: RigidPose {
                    pos: p_arm_mismatch,
                    rot: QUAT_IDENTITY,
                },
                vel: Some([0.0; 3]),
                ang_vel: Some([0.0; 3]),
                pose_sequence: pose_seq,
                calibration_generation: 1,
                solved_at_ns: t_stall,
                fallback_revision: 1,
            },
        );
        pose_seq += 1;
        let _ = engine.step(t_stall, &[]);
        assert_eq!(engine.hands[0].state, FallbackHandState::Overriding);

        // Stationary hand with 16 cm static offset (>= d_exit) must recover cleanly once callbacks resume!
        for step in 1..=25u64 {
            let t = t_stall + step * 11_000_000;
            engine.on_hand_bone(
                0,
                HandBoneSample {
                    pose: RigidPose {
                        pos: p_arm_mismatch,
                        rot: QUAT_IDENTITY,
                    },
                    vel: Some([0.0; 3]),
                    ang_vel: Some([0.0; 3]),
                    pose_sequence: pose_seq,
                    calibration_generation: 1,
                    solved_at_ns: t,
                    fallback_revision: 1,
                },
            );
            pose_seq += 1;
            let _ = engine.step(
                t,
                &[NativePoseSample {
                    device_index: 1,
                    seq,
                    rx_ns: t,
                    pose: native_pose_standing(p0, QUAT_IDENTITY, [0.0; 3], [0.0; 3], uni),
                }],
            );
            seq += 1;
        }
        assert_eq!(
            engine.hands[0].state,
            FallbackHandState::Armed,
            "pure callback stall at standstill with 16 cm static offset (>= d_exit) must not stay trapped in Overriding"
        );

        // 3. Enter frozen-divergence Overriding, then resume at 500 Hz (`2 ms` callback spacing)
        //    with gentle `0.06 m/s` hand movement requiring the `2 x 320 ms = 640 ms` liveness window
        //    (320 frames > 128 raw frames!). Time-strided history must retain >= 640 ms and recover!
        let t_freeze0 = t_stall + 400_000_000;
        for step in 0..8u64 {
            let t = t_freeze0 + step * 10_000_000;
            engine.on_hand_bone(
                0,
                HandBoneSample {
                    pose: RigidPose {
                        pos: [p0[0] + 0.30, p0[1], p0[2]],
                        rot: QUAT_IDENTITY,
                    },
                    vel: Some([0.5, 0.0, 0.0]),
                    ang_vel: Some([0.0; 3]),
                    pose_sequence: pose_seq,
                    calibration_generation: 1,
                    solved_at_ns: t,
                    fallback_revision: 1,
                },
            );
            pose_seq += 1;
            let _ = engine.step(
                t,
                &[NativePoseSample {
                    device_index: 1,
                    seq,
                    rx_ns: t,
                    pose: native_pose_standing(p0, QUAT_IDENTITY, [0.0; 3], [0.0; 3], uni),
                }],
            );
            seq += 1;
        }
        assert_eq!(engine.hands[0].state, FallbackHandState::Overriding);
        assert!(engine.hands[0].override_frozen_diverged);

        let t_500hz = t_freeze0 + 120_000_000;
        for step in 0..480u64 {
            let t = t_500hz + step * 2_000_000; // 500 Hz (2 ms)
            let dx = 0.06 * (step as f64 * 0.002);
            engine.on_hand_bone(
                0,
                HandBoneSample {
                    pose: RigidPose {
                        pos: [p0[0] + 0.30 + dx, p0[1], p0[2]],
                        rot: QUAT_IDENTITY,
                    },
                    vel: Some([0.06, 0.0, 0.0]),
                    ang_vel: Some([0.0; 3]),
                    pose_sequence: pose_seq,
                    calibration_generation: 1,
                    solved_at_ns: t,
                    fallback_revision: 1,
                },
            );
            pose_seq += 1;
            let _ = engine.step(
                t,
                &[NativePoseSample {
                    device_index: 1,
                    seq,
                    rx_ns: t,
                    pose: native_pose_standing(
                        [p0[0] + dx, p0[1], p0[2]],
                        QUAT_IDENTITY,
                        [0.06, 0.0, 0.0],
                        [0.0; 3],
                        uni,
                    ),
                }],
            );
            seq += 1;
        }
        assert_eq!(
            engine.hands[0].state,
            FallbackHandState::Armed,
            "500 Hz native stream at gentle 0.06 m/s motion must retain >= 640 ms liveness window and recover"
        );

        // 4. Re-enter Overriding via stall, then simulate `VREvent_TrackedDeviceDeactivated` where
        //    the property container vanishes (`candidates = []`) in the SAME RunFrame as the
        //    synthesized `device_is_connected = false` mailbox sample: revocation MUST emit
        //    `device_is_connected = false` instead of re-tainting SteamVR with stale `true`!
        let t_stall_deact = t_500hz + 1_200_000_000;
        engine.on_hand_bone(
            0,
            HandBoneSample {
                pose: RigidPose {
                    pos: p0,
                    rot: QUAT_IDENTITY,
                },
                vel: Some([0.0; 3]),
                ang_vel: Some([0.0; 3]),
                pose_sequence: pose_seq,
                calibration_generation: 1,
                solved_at_ns: t_stall_deact,
                fallback_revision: 1,
            },
        );
        let _ = engine.step(t_stall_deact, &[]);
        assert_eq!(engine.hands[0].state, FallbackHandState::Overriding);
        assert!(
            engine.hands[0]
                .last_native
                .is_some_and(|s| s.pose.device_is_connected)
        );

        let disc_sample = NativePoseSample {
            device_index: 1,
            seq: seq + 1,
            rx_ns: t_stall_deact + 10_000_000,
            pose: FullDriverPose {
                device_is_connected: false,
                pose_is_valid: false,
                ..FullDriverPose::default()
            },
        };
        engine.update_candidates_with_native(&[], &[disc_sample], t_stall_deact + 10_000_000);
        assert_eq!(engine.hands[0].state, FallbackHandState::Unavailable);
        assert_eq!(engine.hands[0].reason, FallbackHandReason::NoController);
        assert!(engine.has_pending_revocations());
        assert_eq!(engine.managed_device_indices()[0], Some(1));
        assert!(engine.suppress_native_sides()[0]);
        let subs = engine.step(t_stall_deact + 10_000_000, &[disc_sample]);
        assert_eq!(subs.len(), 1);
        assert_eq!(subs[0].device_index, 1);
        assert!(
            !subs[0].pose.device_is_connected && !subs[0].pose.pose_is_valid,
            "deactivated candidate removal must revoke with device_is_connected=false, got {:?}",
            subs[0].pose
        );
    }
}
