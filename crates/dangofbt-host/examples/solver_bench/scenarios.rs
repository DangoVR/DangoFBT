//! Independent 61-bone ground-truth trajectory generator for Tier 1 solver benchmarking.
//!
//! Uses its own anatomical FK/closure model (never calling `SkeletonSolver`) with distinct
//! wearer proportions, non-uniform spine curvature, and exact world-pinned contact points so
//! ground truth has zero solver leakage and zero ground-truth skating during stance.

use std::f32::consts::{PI, TAU};

use dangofbt_domain::{
    BONE_COUNT, Bone, BoneSpace, Point, Rotation, SkeletonProportions, Vector, WorldSpace,
};

pub(crate) const DT_S: f32 = 0.002;
pub(crate) const SAMPLE_HZ: usize = 500;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ScenarioId {
    StandBiasSoak,
    NarrowWalkRoll,
    SquatAndPickup,
    BowStraight,
    DeliberateSlideAndLift,
    SeatedHeelAndBedKneel,
    TurnAndHeadingEngine,
}

impl ScenarioId {
    pub(crate) const ALL: [Self; 7] = [
        Self::StandBiasSoak,
        Self::NarrowWalkRoll,
        Self::SquatAndPickup,
        Self::BowStraight,
        Self::DeliberateSlideAndLift,
        Self::SeatedHeelAndBedKneel,
        Self::TurnAndHeadingEngine,
    ];

    pub(crate) const fn name(self) -> &'static str {
        match self {
            Self::StandBiasSoak => "stand_bias_soak",
            Self::NarrowWalkRoll => "narrow_walk_roll",
            Self::SquatAndPickup => "squat_and_pickup",
            Self::BowStraight => "bow_straight",
            Self::DeliberateSlideAndLift => "deliberate_slide_and_lift",
            Self::SeatedHeelAndBedKneel => "seated_heel_and_bed_kneel",
            Self::TurnAndHeadingEngine => "turn_and_heading_engine",
        }
    }

    pub(crate) fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|id| id.name() == name)
    }

    pub(crate) const fn duration_secs(self, long_soak: bool) -> f32 {
        match self {
            Self::StandBiasSoak => {
                if long_soak {
                    60.0
                } else {
                    16.0
                }
            }
            Self::NarrowWalkRoll => 10.0,
            Self::SquatAndPickup => 10.0,
            Self::BowStraight => 8.0,
            Self::DeliberateSlideAndLift => 10.0,
            Self::SeatedHeelAndBedKneel => 12.0,
            Self::TurnAndHeadingEngine => 12.0,
        }
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct FootGtContact {
    pub(crate) heel_grounded: bool,
    pub(crate) ball_grounded: bool,
    pub(crate) deliberate_slide: bool,
    pub(crate) lift_onset: bool,
    pub(crate) static_soak: bool,
    /// Ground-truth load-bearing foot support (false when seated with extended legs on heels).
    pub(crate) expected_foot_load: bool,
    /// Ground-truth load-bearing knee support (true when kneeling on floor or raised bed).
    pub(crate) expected_knee_load: bool,
}

impl FootGtContact {
    pub(crate) const fn grounded_stationary(self) -> bool {
        (self.heel_grounded || self.ball_grounded) && !self.deliberate_slide
    }

    pub(crate) const fn expected_foot_support(self) -> bool {
        self.expected_foot_load
    }

    pub(crate) const fn expected_knee_support(self) -> bool {
        self.expected_knee_load
    }
}

#[derive(Debug, Clone)]
pub(crate) struct GtFrame {
    pub(crate) time_ns: u64,
    pub(crate) head_pos: Point<WorldSpace>,
    pub(crate) bone_rot: [Rotation<BoneSpace, WorldSpace>; BONE_COUNT],
    pub(crate) bone_head: [Point<WorldSpace>; BONE_COUNT],
    pub(crate) bone_tail: [Point<WorldSpace>; BONE_COUNT],
    /// Exact world heel/ball material points on left `[0]` and right `[1]` feet.
    pub(crate) heel_pos: [Point<WorldSpace>; 2],
    pub(crate) ball_pos: [Point<WorldSpace>; 2],
    pub(crate) foot_contact: [FootGtContact; 2],
}

#[derive(Debug, Clone)]
pub(crate) struct ScenarioData {
    pub(crate) id: ScenarioId,
    pub(crate) wearer: SkeletonProportions,
    pub(crate) floor_y: f32,
    pub(crate) frames: Vec<GtFrame>,
}

/// Non-default wearer proportions (1.76 m stature, slightly longer legs than default curve)
/// so benchmark evaluation never collapses onto `SkeletonProportions::DEFAULT`.
pub(crate) fn wearer_proportions() -> SkeletonProportions {
    let mut p = SkeletonProportions::for_eye_height(dangofbt_domain::Metres(1.65));
    // Shift +2.2 cm from torso to legs and +1.5 cm from shin to thigh vs survey defaults.
    p.upper_chest -= 0.005;
    p.lower_chest -= 0.006;
    p.upper_waist -= 0.005;
    p.lower_waist -= 0.006;
    p.upper_leg += 0.026;
    p.lower_leg -= 0.004;
    p.hips_width = 0.245;
    p.foot_distance = 0.072;
    p.foot_length = 0.120;
    p.foot_shift = -0.022;
    p
}

/// Local heel and forefoot (ball) material points in `Foot` bone space, matching `FootObb`.
pub(crate) fn foot_material_points_local(
    p: SkeletonProportions,
) -> (Vector<BoneSpace>, Vector<BoneSpace>) {
    let foot_dist = p.foot_distance.max(0.0);
    let foot_len = p.foot_length.max(0.05);
    let heel_back = (0.35 * foot_len).clamp(0.025, 0.06);
    let heel = Vector::new(0.0, -foot_dist, heel_back);
    let ball = Vector::new(0.0, -foot_dist, -0.85 * foot_len);
    (heel, ball)
}

pub(crate) fn generate_scenario(id: ScenarioId, long_soak: bool) -> ScenarioData {
    let wearer = wearer_proportions();
    let total_steps = (id.duration_secs(long_soak) * SAMPLE_HZ as f32).round() as usize;
    let mut frames = Vec::with_capacity(total_steps);
    for step in 0..total_steps {
        let t = step as f32 * DT_S;
        let time_ns = (step as u64) * 2_000_000;
        let frame = match id {
            ScenarioId::StandBiasSoak => eval_stand_bias_soak(wearer, t, time_ns),
            ScenarioId::NarrowWalkRoll => eval_narrow_walk_roll(wearer, t, time_ns),
            ScenarioId::SquatAndPickup => eval_squat_and_pickup(wearer, t, time_ns),
            ScenarioId::BowStraight => eval_bow_straight(wearer, t, time_ns),
            ScenarioId::DeliberateSlideAndLift => {
                eval_deliberate_slide_and_lift(wearer, t, time_ns)
            }
            ScenarioId::SeatedHeelAndBedKneel => eval_seated_heel_and_bed_kneel(wearer, t, time_ns),
            ScenarioId::TurnAndHeadingEngine => eval_turn_and_heading(wearer, t, time_ns),
        };
        frames.push(frame);
    }
    ScenarioData {
        id,
        wearer,
        floor_y: 0.0,
        frames,
    }
}

fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    if (edge1 - edge0).abs() < 1e-6 {
        return if x >= edge1 { 1.0 } else { 0.0 };
    }
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn pulse(t: f32, start: f32, rise: f32, hold: f32, fall: f32) -> f32 {
    let up = smoothstep(start, start + rise, t);
    let down = 1.0 - smoothstep(start + rise + hold, start + rise + hold + fall, t);
    (up * down).clamp(0.0, 1.0)
}

fn rot_xyz(pitch_x: f32, yaw_y: f32, roll_z: f32) -> Rotation<BoneSpace, WorldSpace> {
    Rotation::from_euler_yxz(pitch_x, yaw_y, roll_z)
}

type BoneRot = Rotation<BoneSpace, WorldSpace>;
type LegPose = (BoneRot, BoneRot, Point<WorldSpace>, Point<WorldSpace>);

struct PoseSpec {
    hip_pos: Point<WorldSpace>,
    hip_yaw: f32,
    hip_pitch: f32,
    hip_roll: f32,
    spine_pitch: f32,
    spine_roll: f32,
    spine_yaw: f32,
    head_yaw_rel: f32,
    head_pitch_rel: f32,
    /// Foot specs: `(ankle_target_pos, foot_pitch_x, foot_yaw_rel, foot_roll_z, contact)`
    feet: [(Point<WorldSpace>, f32, f32, f32, FootGtContact); 2],
    /// Optional explicit leg overrides `(thigh_rot, shin_rot)` for folded/kneeling/seated poses.
    explicit_legs: [Option<(BoneRot, BoneRot)>; 2],
}

fn solve_leg_2bone_gt(
    hip_joint: Point<WorldSpace>,
    ankle_target: Point<WorldSpace>,
    l1: f32,
    shin_local: Vector<BoneSpace>,
    fwd_hint: Vector<WorldSpace>,
) -> LegPose {
    let l2 = shin_local.length();
    let d_vec = ankle_target - hip_joint;
    let min_d = (l1 - l2).abs() + 0.005;
    let max_d = (l1 + l2) - 0.0002;
    let d_raw = d_vec.length().max(1e-5);
    let d = d_raw.clamp(min_d, max_d);
    let d_dir = d_vec.scale(1.0 / d_raw);
    let a = ((l1 * l1 - l2 * l2 + d * d) / (2.0 * d)).clamp(-l1, l1);
    let h = (l1 * l1 - a * a).max(0.0).sqrt();

    let mut pole = fwd_hint - d_dir.scale(fwd_hint.dot(d_dir));
    if pole.length_sq() < 1e-6 {
        pole = Vector::new(0.0, 0.0, -1.0);
    } else {
        pole = pole.normalize_or_zero();
    }
    let knee_pos = hip_joint + d_dir.scale(a) + pole.scale(h);
    let actual_ankle = hip_joint + d_dir.scale(d);

    let thigh_rot = basis_from_down_and_fwd((knee_pos - hip_joint).normalize_or_zero(), pole);
    // Domain shin tail is `(0, -lower_leg, -foot_shift)`: compensate its local X-axis tilt
    // so `knee_pos + shin_rot.rotate_vector(shin_local) == actual_ankle` identically.
    let shin_base = basis_from_down_and_fwd((actual_ankle - knee_pos).normalize_or_zero(), pole);
    let corr_angle = shin_local.0[2].atan2(-shin_local.0[1]);
    let shin_corr: Rotation<BoneSpace, BoneSpace> =
        Rotation::from_axis_angle(Vector::X, corr_angle);
    let shin_rot = shin_base * shin_corr;
    (thigh_rot, shin_rot, knee_pos, actual_ankle)
}

fn basis_from_down_and_fwd(
    down: Vector<WorldSpace>,
    fwd_hint: Vector<WorldSpace>,
) -> Rotation<BoneSpace, WorldSpace> {
    // Bone rest frame: -Y = down along bone, -Z = forward, +X = right.
    let up = down.scale(-1.0).normalize_or_zero();
    let mut right = fwd_hint.cross(up);
    if right.length_sq() < 1e-6 {
        right = Vector::X;
    } else {
        right = right.normalize_or_zero();
    }
    let back = right.cross(up).normalize_or_zero();
    // Columns of R (BoneSpace -> WorldSpace): +X=right, +Y=up, +Z=back.
    mat3_to_quat(right.0, up.0, back.0)
}

fn mat3_to_quat(c0: [f32; 3], c1: [f32; 3], c2: [f32; 3]) -> Rotation<BoneSpace, WorldSpace> {
    let m00 = c0[0];
    let m10 = c0[1];
    let m20 = c0[2];
    let m01 = c1[0];
    let m11 = c1[1];
    let m21 = c1[2];
    let m02 = c2[0];
    let m12 = c2[1];
    let m22 = c2[2];
    let trace = m00 + m11 + m22;
    let [x, y, z, w] = if trace > 0.0 {
        let s = (trace + 1.0).sqrt() * 2.0;
        [(m21 - m12) / s, (m02 - m20) / s, (m10 - m01) / s, 0.25 * s]
    } else if m00 > m11 && m00 > m22 {
        let s = (1.0 + m00 - m11 - m22).sqrt() * 2.0;
        [0.25 * s, (m01 + m10) / s, (m02 + m20) / s, (m21 - m12) / s]
    } else if m11 > m22 {
        let s = (1.0 + m11 - m00 - m22).sqrt() * 2.0;
        [(m01 + m10) / s, 0.25 * s, (m12 + m21) / s, (m02 - m20) / s]
    } else {
        let s = (1.0 + m22 - m00 - m11).sqrt() * 2.0;
        [(m02 + m20) / s, (m12 + m21) / s, 0.25 * s, (m10 - m01) / s]
    };
    Rotation::try_from_xyzw([x, y, z, w]).unwrap_or(Rotation::IDENTITY)
}

/// Builds a complete, anatomically consistent 61-bone frame from hip + spine + feet specs.
/// Spine uses physiological non-uniform curvature (more lumbar flex than thoracic) so it is
/// genuinely distinct from `SkeletonSolver::impute_spine`.
fn build_frame(p: SkeletonProportions, time_ns: u64, spec: PoseSpec) -> GtFrame {
    let mut bone_rot = [Rotation::IDENTITY; BONE_COUNT];
    let mut bone_head = [Point::ORIGIN; BONE_COUNT];
    let mut bone_tail = [Point::ORIGIN; BONE_COUNT];

    let hip_rot = rot_xyz(spec.hip_pitch, spec.hip_yaw, spec.hip_roll);
    let l1 = p.upper_leg;
    let shin_local = p.tail_offset(Bone::LeftLowerLeg);
    let l2 = shin_local.length();
    let max_leg_reach = (l1 + l2) - 0.002;

    // Guarantee hip height never forces 2-bone IK to clamp a pinned or sliding ankle target.
    let mut hip_pos = spec.hip_pos;
    for side in 0..2 {
        if spec.explicit_legs[side].is_some() {
            continue;
        }
        let sign = if side == 0 { -1.0 } else { 1.0 };
        let sock_off = hip_rot.rotate_vector(Vector::new(sign * 0.5 * p.hips_width, 0.0, 0.0));
        let ankle_target = spec.feet[side].0;
        let dx = ankle_target.0[0] - (hip_pos.0[0] + sock_off.0[0]);
        let dz = ankle_target.0[2] - (hip_pos.0[2] + sock_off.0[2]);
        let horiz_sq = dx * dx + dz * dz;
        if horiz_sq < max_leg_reach * max_leg_reach {
            let max_y = ankle_target.0[1] - sock_off.0[1]
                + (max_leg_reach * max_leg_reach - horiz_sq).sqrt();
            if hip_pos.0[1] > max_y {
                hip_pos.0[1] = max_y;
            }
        }
    }

    // Physiological cumulative bends upward from Hip -> LowerWaist -> UpperWaist -> LowerChest -> UpperChest -> Neck -> Head.
    // Non-uniform fractions differ from SlimeVR's linear/SPINE_RELIABILITY distribution.
    let seg_specs: [(Bone, f32, f32); 6] = [
        (Bone::Hip, 0.00, p.hip),
        (Bone::LowerWaist, 0.30, p.lower_waist),
        (Bone::UpperWaist, 0.58, p.upper_waist),
        (Bone::LowerChest, 0.80, p.lower_chest),
        (Bone::UpperChest, 1.00, p.upper_chest),
        (Bone::Neck, 0.88, p.neck),
    ];

    // Walk upward from hip tail (`hip_pos`) to Head head (`head_pos`).
    let mut cur_tail = hip_pos;
    for &(bone, frac, len) in &seg_specs {
        let rot = if bone == Bone::Hip {
            hip_rot
        } else {
            rot_xyz(
                spec.hip_pitch + spec.spine_pitch * frac,
                spec.hip_yaw + spec.spine_yaw * frac,
                spec.hip_roll + spec.spine_roll * frac,
            )
        };
        let up_vec = rot.rotate_vector(Vector::new(0.0, len, 0.0));
        let head = cur_tail + up_vec;
        let idx = bone.index();
        bone_rot[idx] = rot;
        bone_head[idx] = head;
        bone_tail[idx] = cur_tail;
        cur_tail = head;
    }
    let head_pos = cur_tail;
    let head_rot = rot_xyz(
        spec.hip_pitch + spec.spine_pitch * 0.5 + spec.head_pitch_rel,
        spec.hip_yaw + spec.spine_yaw + spec.head_yaw_rel,
        (spec.hip_roll + spec.spine_roll) * 0.4,
    );
    bone_rot[Bone::Head.index()] = head_rot;
    bone_head[Bone::Head.index()] = head_pos;
    bone_tail[Bone::Head.index()] = head_pos;

    // Legs from Hip tail (`spec.hip_pos`) + lateral hip socket offset.
    let (heel_local, ball_local) = foot_material_points_local(p);
    let mut heel_pos = [Point::ORIGIN; 2];
    let mut ball_pos = [Point::ORIGIN; 2];
    let mut foot_contact = [FootGtContact::default(); 2];
    let leg_bones = [
        [Bone::LeftUpperLeg, Bone::LeftLowerLeg, Bone::LeftFoot],
        [Bone::RightUpperLeg, Bone::RightLowerLeg, Bone::RightFoot],
    ];
    let fwd_hip = hip_rot.rotate_vector(Vector::new(0.0, 0.0, -1.0));

    for (side, [thigh, shin, foot]) in leg_bones.into_iter().enumerate() {
        let sign = if side == 0 { -1.0 } else { 1.0 };
        let socket =
            hip_pos + hip_rot.rotate_vector(Vector::new(sign * 0.5 * p.hips_width, 0.0, 0.0));
        let (ankle_target, foot_pitch, foot_yaw_rel, foot_roll, contact) = spec.feet[side];
        let (thigh_rot, shin_rot, knee_pos, ankle_pos) =
            if let Some((t_rot, s_rot)) = spec.explicit_legs[side] {
                let k = socket + t_rot.rotate_vector(p.tail_offset(thigh));
                let a = k + s_rot.rotate_vector(p.tail_offset(shin));
                (t_rot, s_rot, k, a)
            } else {
                solve_leg_2bone_gt(socket, ankle_target, l1, shin_local, fwd_hip)
            };
        if spec.explicit_legs[side].is_none()
            && (contact.grounded_stationary() || contact.deliberate_slide)
        {
            let err = ankle_pos.distance(ankle_target);
            assert!(
                err < 1e-3,
                "GT 2-bone IK clamped pinned/sliding foot target: err={:.2} mm",
                err * 1000.0
            );
        }
        let shin_closure =
            (knee_pos + shin_rot.rotate_vector(p.tail_offset(shin))).distance(ankle_pos);
        assert!(
            shin_closure < 1e-4,
            "GT shin FK closure violated: err={:.3} mm",
            shin_closure * 1000.0
        );
        let foot_rot = rot_xyz(foot_pitch, spec.hip_yaw + foot_yaw_rel, foot_roll);
        let foot_tail = ankle_pos + foot_rot.rotate_vector(p.tail_offset(foot));

        bone_rot[thigh.index()] = thigh_rot;
        bone_head[thigh.index()] = socket;
        bone_tail[thigh.index()] = knee_pos;

        bone_rot[shin.index()] = shin_rot;
        bone_head[shin.index()] = knee_pos;
        bone_tail[shin.index()] = ankle_pos;

        bone_rot[foot.index()] = foot_rot;
        bone_head[foot.index()] = ankle_pos;
        bone_tail[foot.index()] = foot_tail;

        heel_pos[side] = ankle_pos + foot_rot.rotate_vector(heel_local);
        ball_pos[side] = ankle_pos + foot_rot.rotate_vector(ball_local);
        foot_contact[side] = contact;
    }

    // Arms hanging relaxed from Neck tail (`UpperChest` head).
    let chest_rot = bone_rot[Bone::UpperChest.index()];
    let neck_tail = bone_tail[Bone::Neck.index()];
    for [shoulder, upper, lower, hand] in [
        [
            Bone::LeftShoulder,
            Bone::LeftUpperArm,
            Bone::LeftLowerArm,
            Bone::LeftHand,
        ],
        [
            Bone::RightShoulder,
            Bone::RightUpperArm,
            Bone::RightLowerArm,
            Bone::RightHand,
        ],
    ] {
        let mut parent_tail = neck_tail;
        for b in [shoulder, upper, lower, hand] {
            let idx = b.index();
            bone_rot[idx] = chest_rot;
            bone_head[idx] = parent_tail;
            bone_tail[idx] = parent_tail + chest_rot.rotate_vector(p.tail_offset(b));
            parent_tail = bone_tail[idx];
        }
    }

    GtFrame {
        time_ns,
        head_pos,
        bone_rot,
        bone_head,
        bone_tail,
        heel_pos,
        ball_pos,
        foot_contact,
    }
}

/// Computes ankle world position such that a chosen foot material point stays pinned at `pin_world`.
fn ankle_for_pinned_point(
    pin_world: Point<WorldSpace>,
    foot_rot: Rotation<BoneSpace, WorldSpace>,
    local_pt: Vector<BoneSpace>,
) -> Point<WorldSpace> {
    pin_world + foot_rot.rotate_vector(local_pt).scale(-1.0)
}

fn eval_stand_bias_soak(p: SkeletonProportions, t: f32, time_ns: u64) -> GtFrame {
    let stand_hip_y = p.upper_leg + p.lower_leg + p.foot_distance - 0.012;
    let half_w = 0.5 * p.hips_width;
    // Subtle breathing + slow weight shifts L<->R and slight forward/back sway.
    let sway_x = 0.045 * (t * 0.45).sin() * smoothstep(2.0, 3.5, t);
    let sway_z = -0.025 * (t * 0.30).sin() * smoothstep(2.0, 3.5, t);
    let breathe = 0.015 * (t * 1.6).sin();
    let static_soak = t >= 1.5;
    let contact = FootGtContact {
        heel_grounded: true,
        ball_grounded: true,
        static_soak,
        expected_foot_load: true,
        ..FootGtContact::default()
    };
    let left_ankle = Point::new(-half_w, p.foot_distance, 0.0);
    let right_ankle = Point::new(half_w, p.foot_distance, 0.0);
    build_frame(
        p,
        time_ns,
        PoseSpec {
            hip_pos: Point::new(sway_x, stand_hip_y - 0.002 * sway_x.abs() * 10.0, sway_z),
            hip_yaw: 0.0,
            hip_pitch: breathe,
            hip_roll: -0.04 * (t * 0.45).sin(),
            spine_pitch: -0.03 * (t * 0.30).sin() + breathe,
            spine_roll: 0.03 * (t * 0.45).sin(),
            spine_yaw: 0.0,
            head_yaw_rel: 0.05 * (t * 0.35).sin(),
            head_pitch_rel: 0.02 * (t * 0.5).cos(),
            feet: [
                (left_ankle, 0.0, 0.0, 0.0, contact),
                (right_ankle, 0.0, 0.0, 0.0, contact),
            ],
            explicit_legs: [None, None],
        },
    )
}

fn eval_narrow_walk_roll(p: SkeletonProportions, t: f32, time_ns: u64) -> GtFrame {
    // Narrow lateral stance (half-width 0.038 m => 7.6 cm total, inside foot separation threshold!)
    // walking straight along -Z with exact C0-continuous heel-strike -> flat -> heel-off rolling contact.
    let (heel_local, ball_local) = foot_material_points_local(p);
    let full_leg_y = p.upper_leg + p.lower_leg + p.foot_distance;
    let walk_drop = 0.020 * smoothstep(0.6, 1.2, t);
    let stand_hip_y = full_leg_y - 0.001 - walk_drop;
    let stride_len = 0.42_f32; // Fore-aft foot spacing crosses 0.14 m every stride.
    let half_cycle_s = 0.72_f32;
    let cycle_s = 2.0 * half_cycle_s;
    let narrow_x = 0.038_f32;

    // Each foot starts standing at z = 0, then enters alternating step cycles cleanly at t_start.
    let mut feet = [(Point::ORIGIN, 0.0, 0.0, 0.0, FootGtContact::default()); 2];
    let mut foot_z_avg = 0.0_f32;
    for (side, foot_slot) in feet.iter_mut().enumerate() {
        let sign = if side == 0 { -1.0 } else { 1.0 };
        let x = sign * narrow_x;
        // Right foot takes first half-stride at t = 1.0 s; left foot follows at t = 1.0 + half_cycle_s.
        let t_start = if side == 1 { 1.0 } else { 1.0 + half_cycle_s };
        if t < t_start {
            // Completely still flat stance before first step.
            *foot_slot = (
                Point::new(x, p.foot_distance, 0.0),
                0.0,
                0.0,
                0.0,
                FootGtContact {
                    heel_grounded: true,
                    ball_grounded: true,
                    expected_foot_load: true,
                    ..FootGtContact::default()
                },
            );
            continue;
        }
        let elapsed = t - t_start;
        let cycle_idx = (elapsed / cycle_s).floor();
        let phase = (elapsed - cycle_idx * cycle_s) / cycle_s; // [0, 1)
        // First cycle for right foot starts from 0 with a half-stride; subsequent cycles advance full stride.
        let (prev_z, step_dist) = if side == 1 {
            if cycle_idx == 0.0 {
                (0.0, 0.5 * stride_len)
            } else {
                (-(0.5 + (cycle_idx - 1.0)) * stride_len, stride_len)
            }
        } else {
            (-cycle_idx * stride_len, stride_len)
        };
        let next_z = prev_z - step_dist;

        if phase < 0.16 {
            // Heel-off roll around pinned ball at `prev_z`.
            let u = phase / 0.16;
            let pitch = -0.44 * smoothstep(0.0, 1.0, u);
            let foot_rot = rot_xyz(pitch, 0.0, 0.0);
            let ball_pin = Point::new(x, 0.0, prev_z + ball_local.0[2]);
            let ankle = ankle_for_pinned_point(ball_pin, foot_rot, ball_local);
            foot_z_avg += 0.5 * ankle.0[2];
            *foot_slot = (
                ankle,
                pitch,
                0.0,
                0.0,
                FootGtContact {
                    heel_grounded: u < 0.10,
                    ball_grounded: true,
                    expected_foot_load: true,
                    ..FootGtContact::default()
                },
            );
        } else if phase < 0.50 {
            // Swing smoothly from toe-off pose at `prev_z` to heel-strike pose at `next_z`.
            let u = (phase - 0.16) / 0.34;
            let s = smoothstep(0.0, 1.0, u);
            let start_rot = rot_xyz(-0.44, 0.0, 0.0);
            let end_rot = rot_xyz(0.26, 0.0, 0.0);
            let start_ankle = ankle_for_pinned_point(
                Point::new(x, 0.0, prev_z + ball_local.0[2]),
                start_rot,
                ball_local,
            );
            let end_ankle = ankle_for_pinned_point(
                Point::new(x, 0.0, next_z + heel_local.0[2]),
                end_rot,
                heel_local,
            );
            let lift = 0.10 * (PI * u).sin();
            let ankle = start_ankle.lerp(end_ankle, s) + Vector::new(0.0, lift, 0.0);
            let pitch = -0.44 * (1.0 - s) + 0.26 * s;
            foot_z_avg += 0.5 * ankle.0[2];
            *foot_slot = (
                ankle,
                pitch,
                0.0,
                0.0,
                FootGtContact {
                    lift_onset: u < 0.25,
                    ..FootGtContact::default()
                },
            );
        } else if phase < 0.64 {
            // Heel-strike -> flat foot around pinned heel at `next_z`.
            let u = (phase - 0.50) / 0.14;
            let pitch = 0.26 * (1.0 - smoothstep(0.0, 1.0, u));
            let foot_rot = rot_xyz(pitch, 0.0, 0.0);
            let heel_pin = Point::new(x, 0.0, next_z + heel_local.0[2]);
            let ankle = ankle_for_pinned_point(heel_pin, foot_rot, heel_local);
            foot_z_avg += 0.5 * ankle.0[2];
            *foot_slot = (
                ankle,
                pitch,
                0.0,
                0.0,
                FootGtContact {
                    heel_grounded: true,
                    ball_grounded: u > 0.85,
                    expected_foot_load: true,
                    ..FootGtContact::default()
                },
            );
        } else {
            // Flat stance pinned at `next_z`.
            let ankle = Point::new(x, p.foot_distance, next_z);
            foot_z_avg += 0.5 * ankle.0[2];
            *foot_slot = (
                ankle,
                0.0,
                0.0,
                0.0,
                FootGtContact {
                    heel_grounded: true,
                    ball_grounded: true,
                    expected_foot_load: true,
                    ..FootGtContact::default()
                },
            );
        }
    }

    let walk_ramp = smoothstep(0.9, 1.4, t);
    let bob = 0.012 * ((t - 1.0).max(0.0) * TAU / half_cycle_s).sin().abs() * walk_ramp;
    let hip_x = 0.016 * ((t - 1.0).max(0.0) * TAU / cycle_s).sin() * walk_ramp;
    build_frame(
        p,
        time_ns,
        PoseSpec {
            hip_pos: Point::new(hip_x, stand_hip_y - bob, foot_z_avg),
            hip_yaw: 0.0,
            hip_pitch: -0.05 * walk_ramp,
            hip_roll: 0.025 * ((t - 1.0).max(0.0) * TAU / cycle_s).sin() * walk_ramp,
            spine_pitch: -0.04 * walk_ramp,
            spine_roll: -0.02 * ((t - 1.0).max(0.0) * TAU / cycle_s).sin() * walk_ramp,
            spine_yaw: -0.04 * ((t - 1.0).max(0.0) * TAU / cycle_s).sin() * walk_ramp,
            head_yaw_rel: 0.0,
            head_pitch_rel: 0.0,
            feet,
            explicit_legs: [None, None],
        },
    )
}

fn eval_squat_and_pickup(p: SkeletonProportions, t: f32, time_ns: u64) -> GtFrame {
    let stand_hip_y = p.upper_leg + p.lower_leg + p.foot_distance - 0.015;
    let half_w = 0.135_f32;
    // Phase 1 (1.0..5.0s): deep squat with feet planted.
    let squat = pulse(t, 1.0, 1.3, 1.2, 1.3);
    // Phase 2 (5.5..9.5s): squat + forward torso pickup crossing > 65 deg torso tilt!
    let pickup = pulse(t, 5.5, 1.2, 1.3, 1.2);
    let drop = 0.38 * squat + 0.34 * pickup;
    let hip_back = 0.14 * squat + 0.16 * pickup;
    let hip_pitch = -0.35 * squat - 0.65 * pickup;
    let spine_pitch = -0.20 * squat - 0.68 * pickup; // total torso pitch ~ -1.33 rad (~76 deg, well past 60 deg!)
    let contact = FootGtContact {
        heel_grounded: true,
        ball_grounded: true,
        expected_foot_load: true,
        ..FootGtContact::default()
    };
    build_frame(
        p,
        time_ns,
        PoseSpec {
            hip_pos: Point::new(0.0, stand_hip_y - drop, hip_back),
            hip_yaw: 0.0,
            hip_pitch,
            hip_roll: 0.0,
            spine_pitch,
            spine_roll: 0.0,
            spine_yaw: 0.0,
            head_yaw_rel: 0.0,
            head_pitch_rel: 0.30 * pickup,
            feet: [
                (
                    Point::new(-half_w, p.foot_distance, 0.0),
                    0.0,
                    0.0,
                    0.0,
                    contact,
                ),
                (
                    Point::new(half_w, p.foot_distance, 0.0),
                    0.0,
                    0.0,
                    0.0,
                    contact,
                ),
            ],
            explicit_legs: [None, None],
        },
    )
}

fn eval_bow_straight(p: SkeletonProportions, t: f32, time_ns: u64) -> GtFrame {
    // Straight-leg forward bow (legs almost straight, touching near-extension knee singularity).
    let stand_hip_y = p.upper_leg + p.lower_leg + p.foot_distance - 0.004;
    let half_w = 0.5 * p.hips_width;
    let bow = pulse(t, 1.0, 1.5, 1.5, 1.5) + 0.8 * pulse(t, 5.5, 0.9, 0.7, 0.8);
    let bow = bow.min(1.0);
    let contact = FootGtContact {
        heel_grounded: true,
        ball_grounded: true,
        expected_foot_load: true,
        ..FootGtContact::default()
    };
    build_frame(
        p,
        time_ns,
        PoseSpec {
            hip_pos: Point::new(0.0, stand_hip_y - 0.008 * bow, 0.09 * bow),
            hip_yaw: 0.0,
            hip_pitch: -0.45 * bow,
            hip_roll: 0.0,
            spine_pitch: -0.58 * bow,
            spine_roll: 0.0,
            spine_yaw: 0.0,
            head_yaw_rel: 0.0,
            head_pitch_rel: 0.25 * bow,
            feet: [
                (
                    Point::new(-half_w, p.foot_distance, 0.0),
                    0.0,
                    0.0,
                    0.0,
                    contact,
                ),
                (
                    Point::new(half_w, p.foot_distance, 0.0),
                    0.0,
                    0.0,
                    0.0,
                    contact,
                ),
            ],
            explicit_legs: [None, None],
        },
    )
}

fn eval_deliberate_slide_and_lift(p: SkeletonProportions, t: f32, time_ns: u64) -> GtFrame {
    let stand_hip_y = p.upper_leg + p.lower_leg + p.foot_distance - 0.018;
    let half_w = 0.13_f32;
    let mut left_z = 0.0_f32;
    let mut right_z = 0.0_f32;
    let mut right_y = p.foot_distance;
    let mut hip_z = 0.0_f32;
    let mut left_c = FootGtContact {
        heel_grounded: true,
        ball_grounded: true,
        expected_foot_load: true,
        ..FootGtContact::default()
    };
    let mut right_c = left_c;

    if (1.5..3.5).contains(&t) {
        // Slow deliberate single-foot slide: 4.5 cm/s (below 6 cm/s SLIDE_SPEED!).
        right_z = -0.045 * (t - 1.5);
        right_c.deliberate_slide = true;
        right_c.expected_foot_load = false;
    } else if (3.5..5.5).contains(&t) {
        // Fast single-foot slide (18 cm/s) then sudden reversal at t=4.5s.
        let base = -0.09;
        right_z = if t < 4.5 {
            base - 0.18 * (t - 3.5)
        } else {
            (base - 0.18) + 0.18 * (t - 4.5)
        };
        right_c.deliberate_slide = true;
        right_c.expected_foot_load = false;
    } else if (5.5..7.3).contains(&t) {
        // Bilateral parallel slide (14 cm/s) — must NOT be misclassified as shared weight shift!
        let dt_slide = t - 5.5;
        let shift = -0.14 * dt_slide;
        left_z = shift;
        right_z = -0.09 + shift;
        hip_z = shift;
        left_c.deliberate_slide = true;
        right_c.deliberate_slide = true;
        left_c.expected_foot_load = false;
        right_c.expected_foot_load = false;
    } else if t >= 7.3 {
        let base_shift = -0.14 * 1.8;
        left_z = base_shift;
        hip_z = base_shift;
        // Two crisp vertical foot lifts (0 -> 18 cm in 180 ms) to test lift drag & release snap.
        let lift1 = pulse(t, 7.6, 0.18, 0.45, 0.22);
        let lift2 = pulse(t, 8.8, 0.18, 0.45, 0.22);
        let lift = lift1.max(lift2);
        right_z = -0.09 + base_shift;
        right_y = p.foot_distance + 0.18 * lift;
        if lift > 0.01 {
            right_c.heel_grounded = false;
            right_c.ball_grounded = false;
            right_c.expected_foot_load = false;
            right_c.lift_onset = (7.6..7.78).contains(&t) || (8.8..8.98).contains(&t);
        }
    }

    build_frame(
        p,
        time_ns,
        PoseSpec {
            hip_pos: Point::new(0.0, stand_hip_y, hip_z),
            hip_yaw: 0.0,
            hip_pitch: 0.0,
            hip_roll: 0.0,
            spine_pitch: 0.0,
            spine_roll: 0.0,
            spine_yaw: 0.0,
            head_yaw_rel: 0.0,
            head_pitch_rel: 0.0,
            feet: [
                (
                    Point::new(-half_w, p.foot_distance, left_z),
                    0.0,
                    0.0,
                    0.0,
                    left_c,
                ),
                (Point::new(half_w, right_y, right_z), 0.0, 0.0, 0.0, right_c),
            ],
            explicit_legs: [None, None],
        },
    )
}

fn eval_seated_heel_and_bed_kneel(p: SkeletonProportions, t: f32, time_ns: u64) -> GtFrame {
    // Smooth continuous sequence: stand -> seated with extended legs on heels (1.2..4.2s) ->
    // transition into upright kneel on elevated bed (5.8..7.4s) -> sit back onto heels with
    // 2 cm mattress compression (7.4..10.2s) -> rise back upright (10.2..12.0s).
    let (heel_local, _) = foot_material_points_local(p);
    let bed_y = 0.42_f32;
    let knee_r = 0.065 * (p.eye_height().0 / SkeletonProportions::DEFAULT_HEIGHT.0);

    // Continuous explicit leg angles so there are zero teleport discontinuities at phase transitions.
    let seat_w = pulse(t, 0.6, 0.8, 2.8, 0.8);
    let kneel_w = smoothstep(4.6, 5.8, t);
    let sit_back = pulse(t, 7.2, 0.9, 1.5, 1.0);

    // Thigh pitch: 0 standing, +0.98 rad forward when seated, +0.75*sit_back leaning hips back onto heels while kneeling.
    let thigh_pitch = 0.98 * seat_w + 0.75 * kneel_w * sit_back;
    // Shin pitch: 0 standing, +0.62 rad extended forward when seated, -1.52 - 0.15*sit_back kneeling back (+Z).
    let shin_pitch = 0.62 * seat_w + kneel_w * (-1.52 - 0.15 * sit_back);
    let foot_pitch = 0.40 * seat_w + kneel_w * (-1.45);

    let thigh_rot = rot_xyz(thigh_pitch, 0.0, 0.0);
    let shin_rot = rot_xyz(shin_pitch, 0.0, 0.0);
    let foot_rot = rot_xyz(foot_pitch, 0.0, 0.0);

    // Exact FK closure for standing/seated heel on floor y=0 and kneeling knee pinned at (y=bed_y+knee_r, z=0).
    let thigh_vec = thigh_rot.rotate_vector(p.tail_offset(Bone::LeftUpperLeg));
    let shin_vec = shin_rot.rotate_vector(p.tail_offset(Bone::LeftLowerLeg));
    let heel_vec = foot_rot.rotate_vector(heel_local);
    let floor_hip_y = -(thigh_vec.0[1] + shin_vec.0[1] + heel_vec.0[1]);

    let kneel_knee_y = bed_y + knee_r - 0.018 * sit_back;
    let kneel_hip_y = kneel_knee_y - thigh_vec.0[1];
    let kneel_hip_z = -thigh_vec.0[2];

    let hip_y = floor_hip_y * (1.0 - kneel_w) + kneel_hip_y * kneel_w;
    let hip_z = kneel_hip_z * kneel_w;

    let c = if t < 0.6 {
        FootGtContact {
            heel_grounded: true,
            ball_grounded: true,
            expected_foot_load: true,
            ..FootGtContact::default()
        }
    } else if (1.4..4.2).contains(&t) {
        // Seated with extended legs resting on heels: physically touching floor, NOT load-bearing foot support.
        FootGtContact {
            heel_grounded: true,
            ball_grounded: false,
            expected_foot_load: false,
            ..FootGtContact::default()
        }
    } else if t >= 5.8 {
        FootGtContact {
            expected_knee_load: true,
            ..FootGtContact::default()
        }
    } else {
        FootGtContact::default()
    };

    build_frame(
        p,
        time_ns,
        PoseSpec {
            hip_pos: Point::new(0.0, hip_y, hip_z),
            hip_yaw: 0.0,
            hip_pitch: 0.06 * seat_w - 0.05 * kneel_w * sit_back,
            hip_roll: 0.0,
            spine_pitch: -0.04 * seat_w - 0.08 * kneel_w * sit_back,
            spine_roll: 0.0,
            spine_yaw: 0.0,
            head_yaw_rel: 0.0,
            head_pitch_rel: 0.0,
            feet: [
                (Point::ORIGIN, foot_pitch, 0.0, 0.0, c),
                (Point::ORIGIN, foot_pitch, 0.0, 0.0, c),
            ],
            explicit_legs: [Some((thigh_rot, shin_rot)), Some((thigh_rot, shin_rot))],
        },
    )
}

fn eval_turn_and_heading(p: SkeletonProportions, t: f32, time_ns: u64) -> GtFrame {
    // Straight stand at t = 0 so Full Reset infers exact floor = 0, then 180 deg turn & squat.
    let full_y = p.upper_leg + p.lower_leg + p.foot_distance;
    let stand_hip_y = full_y - 0.001 - 0.012 * smoothstep(0.2, 0.6, t);
    let half_w = 0.5 * p.hips_width;
    let yaw = PI * smoothstep(2.0, 5.5, t);
    let squat = pulse(t, 6.2, 0.9, 0.9, 0.9);
    let turning = (2.0..5.5).contains(&t);
    let (sy, cy) = yaw.sin_cos();
    let rot_xz = |x: f32, z: f32| (x * cy + z * sy, -x * sy + z * cy);
    let (lx, lz) = rot_xz(-half_w, 0.0);
    let (rx, rz) = rot_xz(half_w, 0.0);
    let (hx, hz) = rot_xz(0.0, 0.12 * squat);
    let c = FootGtContact {
        heel_grounded: !turning,
        ball_grounded: true,
        deliberate_slide: turning,
        static_soak: t >= 9.5,
        expected_foot_load: !turning,
        ..FootGtContact::default()
    };
    build_frame(
        p,
        time_ns,
        PoseSpec {
            hip_pos: Point::new(hx, stand_hip_y - 0.32 * squat, hz),
            hip_yaw: yaw,
            hip_pitch: -0.28 * squat,
            hip_roll: 0.0,
            spine_pitch: -0.22 * squat,
            spine_roll: 0.0,
            spine_yaw: 0.0,
            head_yaw_rel: 0.0,
            head_pitch_rel: 0.0,
            feet: [
                (Point::new(lx, p.foot_distance, lz), 0.0, 0.0, 0.0, c),
                (Point::new(rx, p.foot_distance, rz), 0.0, 0.0, 0.0, c),
            ],
            explicit_legs: [None, None],
        },
    )
}
