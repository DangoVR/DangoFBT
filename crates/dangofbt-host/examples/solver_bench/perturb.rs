//! Deterministic sensor, timing, proportion, and rig perturbation models.

use dangofbt_domain::{Bone, BoneSpace, Point, Rotation, SkeletonProportions, Vector, WorldSpace};

use super::scenarios::{DT_S, GtFrame};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RigKind {
    /// Head(6DoF) + UpperChest + Hip + L/R UpperLeg + L/R LowerLeg + L/R Foot.
    Rig8,
    /// Head(6DoF) + UpperChest + Hip + L/R UpperLeg + L/R LowerLeg (no foot IMU).
    Rig6,
    /// Head(6DoF) + UpperChest + L/R UpperLeg + L/R LowerLeg (no hip/foot IMU).
    Rig5Chest,
    /// Head(6DoF) + Hip + L/R UpperLeg + L/R LowerLeg (no chest/foot IMU).
    Rig5Hip,
}

impl RigKind {
    pub(crate) const ALL: [Self; 4] = [Self::Rig8, Self::Rig6, Self::Rig5Chest, Self::Rig5Hip];

    pub(crate) const fn name(self) -> &'static str {
        match self {
            Self::Rig8 => "rig8",
            Self::Rig6 => "rig6",
            Self::Rig5Chest => "rig5_chest",
            Self::Rig5Hip => "rig5_hip",
        }
    }

    pub(crate) fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|k| k.name() == name)
    }

    pub(crate) const fn imu_bones(self) -> &'static [Bone] {
        use Bone::*;
        match self {
            Self::Rig8 => &[
                UpperChest,
                Hip,
                LeftUpperLeg,
                LeftLowerLeg,
                LeftFoot,
                RightUpperLeg,
                RightLowerLeg,
                RightFoot,
            ],
            Self::Rig6 => &[
                UpperChest,
                Hip,
                LeftUpperLeg,
                LeftLowerLeg,
                RightUpperLeg,
                RightLowerLeg,
            ],
            Self::Rig5Chest => &[
                UpperChest,
                LeftUpperLeg,
                LeftLowerLeg,
                RightUpperLeg,
                RightLowerLeg,
            ],
            Self::Rig5Hip => &[
                Hip,
                LeftUpperLeg,
                LeftLowerLeg,
                RightUpperLeg,
                RightLowerLeg,
            ],
        }
    }

    pub(crate) const fn has_foot_imus(self) -> bool {
        matches!(self, Self::Rig8)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PerturbProfile {
    Clean,
    Realistic,
    Adversarial,
}

impl PerturbProfile {
    pub(crate) const ALL: [Self; 3] = [Self::Clean, Self::Realistic, Self::Adversarial];

    pub(crate) const fn name(self) -> &'static str {
        match self {
            Self::Clean => "clean",
            Self::Realistic => "realistic",
            Self::Adversarial => "adversarial",
        }
    }

    pub(crate) fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|p| p.name() == name)
    }
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct PerturbConfig {
    pub(crate) imu_rate_hz: usize,
    pub(crate) hmd_rate_hz: usize,
    pub(crate) hmd_skew_ms: i32,
    pub(crate) arrival_jitter_ms: f32,
    pub(crate) rot_noise_deg: f32,
    pub(crate) accel_noise_mps2: f32,
    pub(crate) yaw_drift_deg_s: f32,
    pub(crate) strap_wobble_deg: f32,
    pub(crate) mounting_err_deg: f32,
    pub(crate) drop_prob: f32,
    pub(crate) dropout_start_s: f32,
    pub(crate) dropout_dur_s: f32,
    /// Solver proportion mismatch vs wearer ground truth (torso<->leg split & knee split).
    pub(crate) hip_split_err_m: f32,
    pub(crate) knee_split_err_m: f32,
    pub(crate) eye_height_err_m: f32,
    /// Optional absolute floor offset error (if 0.0, floor is inferred from HMD - solver eye_height).
    pub(crate) abs_floor_err_m: f32,
    pub(crate) hmd_jump_m: f32,
}

impl PerturbConfig {
    pub(crate) const fn for_profile(profile: PerturbProfile) -> Self {
        match profile {
            PerturbProfile::Clean => Self {
                imu_rate_hz: 100,
                hmd_rate_hz: 90,
                hmd_skew_ms: 0,
                arrival_jitter_ms: 0.0,
                rot_noise_deg: 0.0,
                accel_noise_mps2: 0.0,
                yaw_drift_deg_s: 0.0,
                strap_wobble_deg: 0.0,
                mounting_err_deg: 0.0,
                drop_prob: 0.0,
                dropout_start_s: -1.0,
                dropout_dur_s: 0.0,
                hip_split_err_m: 0.0,
                knee_split_err_m: 0.0,
                eye_height_err_m: 0.0,
                abs_floor_err_m: 0.0,
                hmd_jump_m: 0.0,
            },
            PerturbProfile::Realistic => Self {
                imu_rate_hz: 100,
                hmd_rate_hz: 90,
                hmd_skew_ms: 10,
                arrival_jitter_ms: 4.0,
                rot_noise_deg: 0.35,
                accel_noise_mps2: 0.14,
                yaw_drift_deg_s: 0.12,
                strap_wobble_deg: 1.1,
                mounting_err_deg: 2.0,
                drop_prob: 0.02,
                dropout_start_s: 4.2,
                dropout_dur_s: 0.14,
                hip_split_err_m: 0.030,
                knee_split_err_m: 0.018,
                eye_height_err_m: 0.015,
                abs_floor_err_m: 0.0,
                hmd_jump_m: 0.0,
            },
            PerturbProfile::Adversarial => Self {
                imu_rate_hz: 100,
                hmd_rate_hz: 90,
                hmd_skew_ms: 16,
                arrival_jitter_ms: 7.0,
                rot_noise_deg: 0.65,
                accel_noise_mps2: 0.25,
                yaw_drift_deg_s: 0.25,
                strap_wobble_deg: 2.2,
                mounting_err_deg: 3.5,
                drop_prob: 0.04,
                dropout_start_s: 3.8,
                dropout_dur_s: 0.24,
                hip_split_err_m: 0.042,
                knee_split_err_m: 0.025,
                eye_height_err_m: 0.025,
                abs_floor_err_m: 0.028,
                hmd_jump_m: 0.015,
            },
        }
    }

    pub(crate) fn solver_proportions(&self, wearer: SkeletonProportions) -> SkeletonProportions {
        let mut p = wearer;
        if self.hip_split_err_m != 0.0 {
            let d = self.hip_split_err_m;
            p.upper_chest -= d * 0.25;
            p.lower_chest -= d * 0.25;
            p.upper_waist -= d * 0.25;
            p.lower_waist -= d * 0.25;
            p.upper_leg += d * 0.5;
            p.lower_leg += d * 0.5;
        }
        if self.knee_split_err_m != 0.0 {
            p.upper_leg += self.knee_split_err_m;
            p.lower_leg -= self.knee_split_err_m;
        }
        if self.eye_height_err_m != 0.0 {
            let scale = (p.eye_height().0 + self.eye_height_err_m) / p.eye_height().0;
            p.neck *= scale;
            p.upper_chest *= scale;
            p.lower_chest *= scale;
            p.upper_waist *= scale;
            p.lower_waist *= scale;
            p.hip *= scale;
            p.upper_leg *= scale;
            p.lower_leg *= scale;
            p.foot_distance *= scale;
        }
        p
    }
}

/// Deterministic xorshift64* generator for reproducible perturbations across runs and seeds.
#[derive(Debug, Clone)]
pub(crate) struct Rng {
    state: u64,
}

impl Rng {
    pub(crate) const fn new(seed: u64) -> Self {
        Self {
            state: if seed == 0 {
                0x9E37_79B9_7F4A_7C15
            } else {
                seed
            },
        }
    }

    pub(crate) fn next_u64(&mut self) -> u64 {
        let mut x = self.state;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.state = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    pub(crate) fn uniform01(&mut self) -> f32 {
        ((self.next_u64() >> 40) as f32) / ((1u32 << 24) as f32)
    }

    /// Approximate standard normal via Box-Muller.
    pub(crate) fn normal(&mut self) -> f32 {
        let u1 = self.uniform01().clamp(1e-6, 1.0 - 1e-6);
        let u2 = self.uniform01();
        (-2.0 * u1.ln()).sqrt() * (std::f32::consts::TAU * u2).cos()
    }
}

/// Synthesizes a world-frame bone linear acceleration (with gravity removed) from 3 adjacent GT frames,
/// including landing impact impulses on foot touchdown.
pub(crate) fn gt_world_accel(frames: &[GtFrame], idx: usize, bone: Bone) -> Vector<WorldSpace> {
    if idx < 2 || idx + 2 >= frames.len() {
        return Vector::ZERO;
    }
    let dt = 2.0 * DT_S;
    let p_prev = midpoint(&frames[idx - 2], bone);
    let p_cur = midpoint(&frames[idx], bone);
    let p_next = midpoint(&frames[idx + 2], bone);
    let mut a = ((p_next - p_cur) - (p_cur - p_prev)).scale(1.0 / (dt * dt));

    // Inject realistic landing impact spike when a foot transitions from airborne -> grounded.
    if let Some(side) = match bone {
        Bone::LeftFoot | Bone::LeftLowerLeg => Some(0usize),
        Bone::RightFoot | Bone::RightLowerLeg => Some(1usize),
        _ => None,
    } {
        let was_air = !frames[idx - 1].foot_contact[side].heel_grounded
            && !frames[idx - 1].foot_contact[side].ball_grounded;
        let now_ground = frames[idx].foot_contact[side].heel_grounded
            || frames[idx].foot_contact[side].ball_grounded;
        if was_air && now_ground {
            a = a + Vector::new(0.0, 5.5, 0.0);
        }
    }
    a
}

fn midpoint(frame: &GtFrame, bone: Bone) -> Point<WorldSpace> {
    let i = bone.index();
    frame.bone_head[i].lerp(frame.bone_tail[i], 0.5)
}

/// Applies yaw drift, mounting error, strap wobble, and sensor noise to a ground-truth bone rotation.
pub(crate) fn perturb_rotation(
    gt: Rotation<BoneSpace, WorldSpace>,
    t_s: f32,
    bone_idx: usize,
    cfg: &PerturbConfig,
    mount_err: [f32; 3],
    drift_sign: f32,
    rng: &mut Rng,
) -> Rotation<BoneSpace, WorldSpace> {
    let yaw_drift = Rotation::<WorldSpace, WorldSpace>::from_euler_yxz(
        0.0,
        (drift_sign * cfg.yaw_drift_deg_s * t_s).to_radians(),
        0.0,
    );
    let wobble_rad = cfg.strap_wobble_deg.to_radians()
        * (t_s * (4.5 + 0.7 * (bone_idx % 5) as f32) + bone_idx as f32).sin();
    let noise_rad = cfg.rot_noise_deg.to_radians();
    let local_err = Rotation::<BoneSpace, BoneSpace>::from_euler_yxz(
        mount_err[0] + wobble_rad * 0.5 + noise_rad * rng.normal(),
        mount_err[1] + wobble_rad + noise_rad * rng.normal(),
        mount_err[2] + noise_rad * rng.normal(),
    );
    (yaw_drift * gt) * local_err
}
