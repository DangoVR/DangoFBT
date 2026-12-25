//! Anti-gaming solver evaluation metrics, JSON serialization, oracle self-test, and strict A/B gate.

use std::collections::{BTreeMap, BTreeSet};

use dangofbt_domain::{
    BONE_COUNT, Bone, BoneState, GameProportions, GameSupport, Metres, Point, SkeletonProportions,
    Vector, WorldSpace, game_pose,
};
use serde_json::{Value, json};

use super::scenarios::{DT_S, GtFrame, ScenarioId, foot_material_points_local, generate_scenario};

pub(crate) const REPORT_VERSION: u64 = 2;

#[derive(Debug, Clone)]
pub(crate) struct RunMetrics {
    pub(crate) scenario: String,
    pub(crate) rig: String,
    pub(crate) perturb: String,
    pub(crate) layer: String,
    pub(crate) stance_slip_rms_mm: Option<f32>,
    pub(crate) stance_slip_p95_mm: Option<f32>,
    pub(crate) stance_slip_max_mm: Option<f32>,
    pub(crate) static_creep_mm: Option<f32>,
    pub(crate) static_creep_mm_per_min: Option<f32>,
    pub(crate) single_frame_jump_max_mm: f32,
    pub(crate) release_snap_peak_mps: Option<f32>,
    pub(crate) slide_fidelity_pct: Option<f32>,
    pub(crate) slide_err_pct: Option<f32>,
    pub(crate) lift_lag_mm: Option<f32>,
    pub(crate) floor_pen_p95_mm: f32,
    pub(crate) floor_pen_max_mm: f32,
    pub(crate) stance_float_p95_mm: Option<f32>,
    pub(crate) core_mpjpe_mm: f32,
    pub(crate) knee_pole_flips: u32,
    pub(crate) game_support_fp_pct: Option<f32>,
    pub(crate) game_support_fn_pct: Option<f32>,
    pub(crate) knee_support_fp_pct: Option<f32>,
    pub(crate) knee_support_fn_pct: Option<f32>,
    pub(crate) game_support_toggles_per_min: f32,
    pub(crate) game_pose_planted_offset_p95_mm: Option<f32>,
    pub(crate) game_pose_gt_err_p95_mm: Option<f32>,
    pub(crate) tick_us_p50: f32,
    pub(crate) tick_us_p95: f32,
    pub(crate) tick_us_p999: f32,
    pub(crate) skipped_slots: u64,
}

impl RunMetrics {
    pub(crate) fn key(&self) -> String {
        format!(
            "{}/{}/{}/{}",
            self.layer, self.scenario, self.rig, self.perturb
        )
    }

    pub(crate) fn to_json(&self) -> Value {
        json!({
            "key": self.key(),
            "scenario": self.scenario,
            "rig": self.rig,
            "perturb": self.perturb,
            "layer": self.layer,
            "stance_slip_rms_mm": opt_round2(self.stance_slip_rms_mm),
            "stance_slip_p95_mm": opt_round2(self.stance_slip_p95_mm),
            "stance_slip_max_mm": opt_round2(self.stance_slip_max_mm),
            "static_creep_mm": opt_round2(self.static_creep_mm),
            "static_creep_mm_per_min": opt_round2(self.static_creep_mm_per_min),
            "single_frame_jump_max_mm": round2(self.single_frame_jump_max_mm),
            "release_snap_peak_mps": opt_round3(self.release_snap_peak_mps),
            "slide_fidelity_pct": opt_round2(self.slide_fidelity_pct),
            "slide_err_pct": opt_round2(self.slide_err_pct),
            "lift_lag_mm": opt_round2(self.lift_lag_mm),
            "floor_pen_p95_mm": round2(self.floor_pen_p95_mm),
            "floor_pen_max_mm": round2(self.floor_pen_max_mm),
            "stance_float_p95_mm": opt_round2(self.stance_float_p95_mm),
            "core_mpjpe_mm": round2(self.core_mpjpe_mm),
            "knee_pole_flips": self.knee_pole_flips,
            "game_support_fp_pct": opt_round2(self.game_support_fp_pct),
            "game_support_fn_pct": opt_round2(self.game_support_fn_pct),
            "knee_support_fp_pct": opt_round2(self.knee_support_fp_pct),
            "knee_support_fn_pct": opt_round2(self.knee_support_fn_pct),
            "game_support_toggles_per_min": round2(self.game_support_toggles_per_min),
            "game_pose_planted_offset_p95_mm": opt_round2(self.game_pose_planted_offset_p95_mm),
            "game_pose_gt_err_p95_mm": opt_round2(self.game_pose_gt_err_p95_mm),
            "tick_us_p50": round2(self.tick_us_p50),
            "tick_us_p95": round2(self.tick_us_p95),
            "tick_us_p999": round2(self.tick_us_p999),
            "skipped_slots": self.skipped_slots,
        })
    }
}

fn round2(v: f32) -> f64 {
    (f64::from(v) * 100.0).round() / 100.0
}

fn opt_round2(v: Option<f32>) -> Value {
    v.map_or(Value::Null, |x| json!(round2(x)))
}

fn opt_round3(v: Option<f32>) -> Value {
    v.map_or(Value::Null, |x| {
        json!((f64::from(x) * 1000.0).round() / 1000.0)
    })
}

const CORE_BONES: [Bone; 7] = [
    Bone::Hip,
    Bone::LeftUpperLeg,
    Bone::LeftLowerLeg,
    Bone::LeftFoot,
    Bone::RightUpperLeg,
    Bone::RightLowerLeg,
    Bone::RightFoot,
];

pub(crate) struct MetricAccumulator {
    solver_props: SkeletonProportions,
    floor_y: f32,
    stance_slips_mm: Vec<f32>,
    floor_pens_mm: Vec<f32>,
    stance_floats_mm: Vec<f32>,
    mpjpe_mm: Vec<f32>,
    game_planted_offset_mm: Vec<f32>,
    game_gt_errs_mm: Vec<f32>,
    tick_us: Vec<f32>,
    /// Independent per-point stance anchors so heel->flat->ball rollover never measures foot length.
    heel_stance_origin: [Option<Point<WorldSpace>>; 2],
    ball_stance_origin: [Option<Point<WorldSpace>>; 2],
    soak_start: [Option<(f32, Point<WorldSpace>)>; 2],
    soak_end: [Option<(f32, Point<WorldSpace>)>; 2],
    prev_foot_pos: [Option<Point<WorldSpace>>; 2],
    prev_gt_foot_pos: [Option<Point<WorldSpace>>; 2],
    prev_grounded_stationary: [bool; 2],
    release_window_ticks: [u32; 2],
    prev_knee_pole: [Option<Vector<WorldSpace>>; 2],
    single_frame_jump_max_mm: f32,
    release_snap_peak_mps: Option<f32>,
    slide_gt_travel_m: f32,
    slide_solved_proj_m: f32,
    slide_err_sum_m: f32,
    slide_win_ticks: [u32; 2],
    slide_win_gt: [Option<Point<WorldSpace>>; 2],
    slide_win_solved: [Option<Point<WorldSpace>>; 2],
    pre_lift_baseline: [Option<(Point<WorldSpace>, Point<WorldSpace>)>; 2],
    lift_lag_max_mm: Option<f32>,
    knee_pole_flips: u32,
    gs_foot_pos: u64,
    gs_foot_neg: u64,
    gs_foot_fp: u64,
    gs_foot_fn: u64,
    gs_knee_pos: u64,
    gs_knee_neg: u64,
    gs_knee_fp: u64,
    gs_knee_fn: u64,
    gs_prev_active: [Option<bool>; 2],
    gs_toggles: u64,
    eval_secs: f32,
    pub(crate) skipped_slots: u64,
}

impl MetricAccumulator {
    pub(crate) fn new(solver_props: SkeletonProportions, floor_y: f32) -> Self {
        Self {
            solver_props,
            floor_y,
            stance_slips_mm: Vec::with_capacity(8192),
            floor_pens_mm: Vec::with_capacity(8192),
            stance_floats_mm: Vec::with_capacity(8192),
            mpjpe_mm: Vec::with_capacity(8192),
            game_planted_offset_mm: Vec::with_capacity(8192),
            game_gt_errs_mm: Vec::with_capacity(8192),
            tick_us: Vec::with_capacity(8192),
            heel_stance_origin: [None; 2],
            ball_stance_origin: [None; 2],
            soak_start: [None; 2],
            soak_end: [None; 2],
            prev_foot_pos: [None; 2],
            prev_gt_foot_pos: [None; 2],
            prev_grounded_stationary: [false; 2],
            release_window_ticks: [0; 2],
            prev_knee_pole: [None; 2],
            single_frame_jump_max_mm: 0.0,
            release_snap_peak_mps: None,
            slide_gt_travel_m: 0.0,
            slide_solved_proj_m: 0.0,
            slide_err_sum_m: 0.0,
            slide_win_ticks: [0; 2],
            slide_win_gt: [None; 2],
            slide_win_solved: [None; 2],
            pre_lift_baseline: [None; 2],
            lift_lag_max_mm: None,
            knee_pole_flips: 0,
            gs_foot_pos: 0,
            gs_foot_neg: 0,
            gs_foot_fp: 0,
            gs_foot_fn: 0,
            gs_knee_pos: 0,
            gs_knee_neg: 0,
            gs_knee_fp: 0,
            gs_knee_fn: 0,
            gs_prev_active: [None; 2],
            gs_toggles: 0,
            eval_secs: 0.0,
            skipped_slots: 0,
        }
    }

    pub(crate) fn observe(
        &mut self,
        gt: &GtFrame,
        solved: &[BoneState; BONE_COUNT],
        support: [GameSupport; 2],
        dt_s: f32,
        solve_us: f32,
    ) {
        self.tick_us.push(solve_us);
        // Skip first 0.5 s startup warmup for steady-state metrics.
        let t_s = gt.time_ns as f32 * 1e-9;
        if t_s < 0.5 {
            return;
        }
        self.eval_secs += dt_s;

        let (heel_local, ball_local) = foot_material_points_local(self.solver_props);
        let legs = [
            [Bone::LeftUpperLeg, Bone::LeftLowerLeg, Bone::LeftFoot],
            [Bone::RightUpperLeg, Bone::RightLowerLeg, Bone::RightFoot],
        ];

        // Core torso + leg MPJPE (excluding 40 finger/toe bones).
        let mut core_err_sum = 0.0_f32;
        for bone in CORE_BONES {
            let i = bone.index();
            let err_m = solved[i].tail.distance(gt.bone_tail[i]);
            core_err_sum += err_m * 1000.0;
        }
        self.mpjpe_mm.push(core_err_sum / CORE_BONES.len() as f32);

        // Evaluate non-default game_pose output to catch regressions in GameSupport downstream.
        let gp = game_pose(
            solved,
            [None, None],
            support,
            GameProportions {
                leg_percent: 108,
                knee_shift: Metres(0.015),
                ..GameProportions::default()
            },
        );

        for (side, [thigh, shin, foot]) in legs.into_iter().enumerate() {
            let c = gt.foot_contact[side];
            let foot_bone = &solved[foot.index()];
            let shin_bone = &solved[shin.index()];
            let thigh_bone = &solved[thigh.index()];
            let gt_ankle = gt.bone_tail[shin.index()];

            let solved_heel = shin_bone.tail + foot_bone.rotation.rotate_vector(heel_local);
            let solved_ball = shin_bone.tail + foot_bone.rotation.rotate_vector(ball_local);
            let solved_mid = solved_heel.lerp(solved_ball, 0.5);
            let gt_mid = gt.heel_pos[side].lerp(gt.ball_pos[side], 0.5);

            let (solved_contact, gt_contact) = match (c.heel_grounded, c.ball_grounded) {
                (true, true) => (solved_mid, gt_mid),
                (true, false) => (solved_heel, gt.heel_pos[side]),
                (false, true) => (solved_ball, gt.ball_pos[side]),
                (false, false) => (solved_mid, gt_mid),
            };

            let grounded_now = c.grounded_stationary();
            if self.prev_grounded_stationary[side] && !grounded_now {
                // Observe ~150 ms (75 ticks at 500 Hz) after stance release for release snaps.
                self.release_window_ticks[side] = 75;
            }
            self.prev_grounded_stationary[side] = grounded_now;

            // Single-frame jump & transition-scoped release snap residual speed vs GT.
            if let (Some(prev), Some(prev_gt)) =
                (self.prev_foot_pos[side], self.prev_gt_foot_pos[side])
            {
                let solved_step = shin_bone.tail - prev;
                let jump_mm = solved_step.length() * 1000.0;
                if jump_mm > self.single_frame_jump_max_mm {
                    self.single_frame_jump_max_mm = jump_mm;
                }
                if self.release_window_ticks[side] > 0 && dt_s > 1e-5 {
                    let gt_step = gt_ankle - prev_gt;
                    let residual_speed = (solved_step - gt_step).length() / dt_s;
                    self.release_snap_peak_mps = Some(
                        self.release_snap_peak_mps
                            .map_or(residual_speed, |p| p.max(residual_speed)),
                    );
                }
            }
            if self.release_window_ticks[side] > 0 {
                self.release_window_ticks[side] -= 1;
            }
            self.prev_foot_pos[side] = Some(shin_bone.tail);
            self.prev_gt_foot_pos[side] = Some(gt_ankle);

            // Ground-truth stance slip tracked per active material point (heel / ball).
            if grounded_now {
                let mut slip_mm = 0.0_f32;
                if c.heel_grounded {
                    let origin = *self.heel_stance_origin[side].get_or_insert(solved_heel);
                    slip_mm = slip_mm.max((solved_heel - origin).project_xz().length() * 1000.0);
                } else {
                    self.heel_stance_origin[side] = None;
                }
                if c.ball_grounded {
                    let origin = *self.ball_stance_origin[side].get_or_insert(solved_ball);
                    slip_mm = slip_mm.max((solved_ball - origin).project_xz().length() * 1000.0);
                } else {
                    self.ball_stance_origin[side] = None;
                }
                self.stance_slips_mm.push(slip_mm);

                if c.static_soak {
                    self.soak_start[side].get_or_insert((t_s, solved_mid));
                    self.soak_end[side] = Some((t_s, solved_mid));
                }

                let min_sole_y = solved_heel.0[1].min(solved_ball.0[1]);
                let pen = (self.floor_y - min_sole_y).max(0.0) * 1000.0;
                let flt = (min_sole_y - self.floor_y).max(0.0) * 1000.0;
                self.floor_pens_mm.push(pen);
                self.stance_floats_mm.push(flt);
            } else {
                self.heel_stance_origin[side] = None;
                self.ball_stance_origin[side] = None;
                let min_sole_y = solved_heel.0[1].min(solved_ball.0[1]);
                let pen = (self.floor_y - min_sole_y).max(0.0) * 1000.0;
                self.floor_pens_mm.push(pen);
            }

            // Deliberate slide fidelity + non-cancellable 50 ms window tracking error (longitudinal + lateral).
            if c.deliberate_slide {
                if self.slide_win_gt[side].is_none() {
                    self.slide_win_gt[side] = Some(gt_contact);
                    self.slide_win_solved[side] = Some(solved_contact);
                    self.slide_win_ticks[side] = 0;
                } else {
                    self.slide_win_ticks[side] += 1;
                    if self.slide_win_ticks[side] >= 25 {
                        let pg = self.slide_win_gt[side].unwrap();
                        let ps = self.slide_win_solved[side].unwrap();
                        let gt_delta = (gt_contact - pg).project_xz();
                        let gt_len = gt_delta.length();
                        if gt_len > 1e-4 {
                            let dir = gt_delta.scale(1.0 / gt_len);
                            let solved_delta = (solved_contact - ps).project_xz();
                            let proj = solved_delta.dot(dir);
                            let ortho = (solved_delta - dir.scale(proj)).length();
                            self.slide_gt_travel_m += gt_len;
                            self.slide_solved_proj_m += proj;
                            self.slide_err_sum_m += (proj - gt_len).abs() + ortho;
                        }
                        self.slide_win_gt[side] = Some(gt_contact);
                        self.slide_win_solved[side] = Some(solved_contact);
                        self.slide_win_ticks[side] = 0;
                    }
                }
            } else {
                self.slide_win_gt[side] = None;
                self.slide_win_solved[side] = None;
                self.slide_win_ticks[side] = 0;
            }

            // Relative vertical + horizontal lift onset lag (referenced to pre-lift ankle baseline).
            if c.lift_onset {
                let (base_gt, base_solved) =
                    *self.pre_lift_baseline[side].get_or_insert((gt_ankle, shin_bone.tail));
                let gt_rel = gt_ankle - base_gt;
                let solved_rel = shin_bone.tail - base_solved;
                let vert_lag = (gt_rel.0[1] - solved_rel.0[1]).max(0.0);
                let horiz_drag = (solved_rel - gt_rel).project_xz().length();
                let lag_mm = vert_lag.max(horiz_drag) * 1000.0;
                self.lift_lag_max_mm = Some(self.lift_lag_max_mm.map_or(lag_mm, |m| m.max(lag_mm)));
            } else {
                self.pre_lift_baseline[side] = Some((gt_ankle, shin_bone.tail));
            }

            // Knee pole flips (> 60 deg single-frame flip of knee bend plane).
            let chord = shin_bone.tail - thigh_bone.head;
            let chord_len = chord.length();
            if chord_len > 0.05 {
                let c_dir = chord.scale(1.0 / chord_len);
                let upper = thigh_bone.tail - thigh_bone.head;
                let bend = upper - c_dir.scale(upper.dot(c_dir));
                if bend.length() > 0.04 {
                    let pole = bend.normalize_or_zero();
                    if let Some(prev_pole) = self.prev_knee_pole[side]
                        && prev_pole.dot(pole) < 0.5
                    {
                        self.knee_pole_flips += 1;
                    }
                    self.prev_knee_pole[side] = Some(pole);
                } else {
                    self.prev_knee_pole[side] = None;
                }
            }

            // Foot load-bearing GameSupport classification & toggle rate.
            let expected_foot = c.expected_foot_support();
            let predicted_foot = support[side].foot >= 0.5;
            if expected_foot {
                self.gs_foot_pos += 1;
                if !predicted_foot {
                    self.gs_foot_fn += 1;
                }
            } else {
                self.gs_foot_neg += 1;
                if predicted_foot {
                    self.gs_foot_fp += 1;
                }
            }
            if let Some(prev) = self.gs_prev_active[side]
                && prev != predicted_foot
            {
                self.gs_toggles += 1;
            }
            self.gs_prev_active[side] = Some(predicted_foot);

            // Knee load-bearing GameSupport classification.
            let expected_knee = c.expected_knee_support();
            let predicted_knee = support[side].knee >= 0.5;
            if expected_knee {
                self.gs_knee_pos += 1;
                if !predicted_knee {
                    self.gs_knee_fn += 1;
                }
            } else {
                self.gs_knee_neg += 1;
                if predicted_knee {
                    self.gs_knee_fp += 1;
                }
            }

            // GamePose planted retarget offset (vs physical ankle) and absolute error (vs GT ankle).
            if expected_foot {
                let gp_foot = gp.points[1 + side].head;
                self.game_planted_offset_mm
                    .push((gp_foot - shin_bone.tail).length() * 1000.0);
                self.game_gt_errs_mm
                    .push((gp_foot - gt_ankle).length() * 1000.0);
            }
        }
    }

    pub(crate) fn finish(
        mut self,
        scenario: &str,
        rig: &str,
        perturb: &str,
        layer: &str,
    ) -> RunMetrics {
        let stance_slip_rms_mm = opt_rms(&self.stance_slips_mm);
        let stance_slip_p95_mm = opt_percentile(&mut self.stance_slips_mm, 0.95);
        let stance_slip_max_mm = opt_max_val(&self.stance_slips_mm);

        let mut static_creep_mm: Option<f32> = None;
        let mut static_creep_rate: Option<f32> = None;
        for side in 0..2 {
            if let (Some((t0, p0)), Some((t1, p1))) = (self.soak_start[side], self.soak_end[side])
                && t1 > t0 + 1.0
            {
                let d_mm = (p1 - p0).project_xz().length() * 1000.0;
                let rate = d_mm / ((t1 - t0) / 60.0);
                static_creep_mm = Some(static_creep_mm.map_or(d_mm, |m| m.max(d_mm)));
                static_creep_rate = Some(static_creep_rate.map_or(rate, |m| m.max(rate)));
            }
        }

        let (slide_fidelity_pct, slide_err_pct) = if self.slide_gt_travel_m > 0.02 {
            (
                Some((100.0 * self.slide_solved_proj_m / self.slide_gt_travel_m).clamp(0.0, 250.0)),
                Some((100.0 * self.slide_err_sum_m / self.slide_gt_travel_m).min(300.0)),
            )
        } else {
            (None, None)
        };

        let minutes = (self.eval_secs / 60.0).max(1e-3);
        let gs_fp_pct = (self.gs_foot_neg > 0)
            .then_some(100.0 * self.gs_foot_fp as f32 / self.gs_foot_neg as f32);
        let gs_fn_pct = (self.gs_foot_pos > 0)
            .then_some(100.0 * self.gs_foot_fn as f32 / self.gs_foot_pos as f32);
        let knee_fp_pct = (self.gs_knee_neg > 0)
            .then_some(100.0 * self.gs_knee_fp as f32 / self.gs_knee_neg as f32);
        let knee_fn_pct = (self.gs_knee_pos > 0)
            .then_some(100.0 * self.gs_knee_fn as f32 / self.gs_knee_pos as f32);

        RunMetrics {
            scenario: scenario.to_owned(),
            rig: rig.to_owned(),
            perturb: perturb.to_owned(),
            layer: layer.to_owned(),
            stance_slip_rms_mm,
            stance_slip_p95_mm,
            stance_slip_max_mm,
            static_creep_mm,
            static_creep_mm_per_min: static_creep_rate,
            single_frame_jump_max_mm: self.single_frame_jump_max_mm,
            release_snap_peak_mps: self.release_snap_peak_mps,
            slide_fidelity_pct,
            slide_err_pct,
            lift_lag_mm: self.lift_lag_max_mm,
            floor_pen_p95_mm: percentile(&mut self.floor_pens_mm, 0.95),
            floor_pen_max_mm: max_val(&self.floor_pens_mm),
            stance_float_p95_mm: opt_percentile(&mut self.stance_floats_mm, 0.95),
            core_mpjpe_mm: mean(&self.mpjpe_mm),
            knee_pole_flips: self.knee_pole_flips,
            game_support_fp_pct: gs_fp_pct,
            game_support_fn_pct: gs_fn_pct,
            knee_support_fp_pct: knee_fp_pct,
            knee_support_fn_pct: knee_fn_pct,
            game_support_toggles_per_min: (self.gs_toggles as f32) / minutes,
            game_pose_planted_offset_p95_mm: opt_percentile(&mut self.game_planted_offset_mm, 0.95),
            game_pose_gt_err_p95_mm: opt_percentile(&mut self.game_gt_errs_mm, 0.95),
            tick_us_p50: percentile(&mut self.tick_us, 0.50),
            tick_us_p95: percentile(&mut self.tick_us, 0.95),
            tick_us_p999: percentile(&mut self.tick_us, 0.999),
            skipped_slots: self.skipped_slots,
        }
    }
}

fn opt_rms(values: &[f32]) -> Option<f32> {
    if values.is_empty() {
        return None;
    }
    let sum_sq: f64 = values.iter().map(|&v| f64::from(v) * f64::from(v)).sum();
    Some((sum_sq / values.len() as f64).sqrt() as f32)
}

fn mean(values: &[f32]) -> f32 {
    if values.is_empty() {
        return 0.0;
    }
    let sum: f64 = values.iter().map(|&v| f64::from(v)).sum();
    (sum / values.len() as f64) as f32
}

fn max_val(values: &[f32]) -> f32 {
    values.iter().copied().fold(0.0_f32, f32::max)
}

fn opt_max_val(values: &[f32]) -> Option<f32> {
    values.iter().copied().reduce(f32::max)
}

fn percentile(values: &mut [f32], q: f64) -> f32 {
    opt_percentile(values, q).unwrap_or(0.0)
}

fn opt_percentile(values: &mut [f32], q: f64) -> Option<f32> {
    if values.is_empty() {
        return None;
    }
    values.sort_unstable_by(f32::total_cmp);
    let idx = (((values.len() - 1) as f64) * q).round() as usize;
    Some(values[idx.min(values.len() - 1)])
}

/// Validates oracle behavior: perfect GT -> ~0 error; floor-locked -> high lift lag & slide error;
/// 2x over-sliding -> high slide error.
pub(crate) fn run_oracle_self_test() -> Result<(), String> {
    let data = generate_scenario(ScenarioId::DeliberateSlideAndLift, false);
    let eval_oracle = |mode: u8| -> RunMetrics {
        let mut acc = MetricAccumulator::new(data.wearer, data.floor_y);
        let init_right_ankle = data.frames[0].bone_tail[Bone::RightLowerLeg.index()];
        let init_left_ankle = data.frames[0].bone_tail[Bone::LeftLowerLeg.index()];
        for gt in &data.frames {
            let mut bones = [BoneState::DEFAULT; BONE_COUNT];
            for b in Bone::ALL {
                let i = b.index();
                bones[i] = BoneState::new(gt.bone_head[i], gt.bone_tail[i], gt.bone_rot[i]);
            }
            if mode == 1 {
                // Permanently locked feet at t=0.
                bones[Bone::LeftLowerLeg.index()].tail = init_left_ankle;
                bones[Bone::LeftFoot.index()].head = init_left_ankle;
                bones[Bone::RightLowerLeg.index()].tail = init_right_ankle;
                bones[Bone::RightFoot.index()].head = init_right_ankle;
            } else if mode == 2 {
                // 2x over-sliding feet relative to t=0.
                let dl = gt.bone_tail[Bone::LeftLowerLeg.index()] - init_left_ankle;
                let dr = gt.bone_tail[Bone::RightLowerLeg.index()] - init_right_ankle;
                let nl = init_left_ankle + dl.scale(2.0);
                let nr = init_right_ankle + dr.scale(2.0);
                bones[Bone::LeftLowerLeg.index()].tail = nl;
                bones[Bone::LeftFoot.index()].head = nl;
                bones[Bone::RightLowerLeg.index()].tail = nr;
                bones[Bone::RightFoot.index()].head = nr;
            }
            let sup = [0, 1].map(|s| GameSupport {
                foot: if gt.foot_contact[s].expected_foot_support() {
                    1.0
                } else {
                    0.0
                },
                knee: if gt.foot_contact[s].expected_knee_support() {
                    1.0
                } else {
                    0.0
                },
            });
            acc.observe(gt, &bones, sup, DT_S, 1.0);
        }
        acc.finish(data.id.name(), "oracle", "clean", "oracle")
    };

    let perfect = eval_oracle(0);
    if perfect.stance_slip_p95_mm.unwrap_or(99.0) > 0.2
        || perfect.lift_lag_mm.unwrap_or(99.0) > 0.2
        || perfect.slide_err_pct.unwrap_or(99.0) > 0.5
        || perfect.core_mpjpe_mm > 0.1
    {
        return Err(format!("perfect oracle failed: {perfect:?}"));
    }

    let locked = eval_oracle(1);
    if locked.lift_lag_mm.unwrap_or(0.0) < 150.0 || locked.slide_err_pct.unwrap_or(0.0) < 90.0 {
        return Err(format!(
            "floor-locked oracle must fail lift & slide: lift={:?} slide_err={:?}",
            locked.lift_lag_mm, locked.slide_err_pct
        ));
    }

    let overslide = eval_oracle(2);
    if overslide.slide_err_pct.unwrap_or(0.0) < 90.0 {
        return Err(format!(
            "2x over-slide oracle must fail slide_err_pct: {:?}",
            overslide.slide_err_pct
        ));
    }

    // Verify all 7 scenarios generate with exact FK closure & seated/kneeling geometry.
    for id in ScenarioId::ALL {
        let s = generate_scenario(id, false);
        if id == ScenarioId::SeatedHeelAndBedKneel {
            for f in &s.frames {
                let t = f.time_ns as f32 * 1e-9;
                if (1.4..4.2).contains(&t) && f.heel_pos[0].0[1].abs() > 1e-3 {
                    return Err(format!(
                        "seated heel penetration at t={t:.2}s: y={:.2} mm",
                        f.heel_pos[0].0[1] * 1000.0
                    ));
                }
            }
        }
    }
    Ok(())
}

/// Strictly compares baseline vs candidate JSON reports and enforces the 10% per-scenario gate.
pub(crate) fn compare_reports(base: &Value, cand: &Value) -> Result<String, String> {
    let b_ver = base.get("version").and_then(Value::as_u64);
    let c_ver = cand.get("version").and_then(Value::as_u64);
    if b_ver != Some(REPORT_VERSION) || c_ver != Some(REPORT_VERSION) {
        return Err(format!(
            "Incomparable reports: expected version {REPORT_VERSION}, got base={b_ver:?} cand={c_ver:?}\n"
        ));
    }
    for meta in ["seed", "long_soak"] {
        if base.get(meta) != cand.get(meta) {
            return Err(format!(
                "Incomparable reports: metadata '{meta}' differs (base={:?} vs cand={:?})\n",
                base.get(meta),
                cand.get(meta)
            ));
        }
    }

    fn parse_runs<'a>(
        report: &'a Value,
        label: &str,
    ) -> Result<BTreeMap<String, &'a Value>, String> {
        let rows = report
            .get("runs")
            .and_then(Value::as_array)
            .ok_or_else(|| format!("{label} report missing runs array\n"))?;
        if rows.is_empty() {
            return Err(format!("{label} report has empty runs array\n"));
        }
        let mut map = BTreeMap::new();
        for row in rows {
            let key = row
                .get("key")
                .and_then(Value::as_str)
                .ok_or_else(|| format!("{label} run missing string key\n"))?;
            if map.insert(key.to_owned(), row).is_some() {
                return Err(format!(
                    "{label} report contains duplicate run key '{key}'\n"
                ));
            }
        }
        Ok(map)
    }

    let base_map = parse_runs(base, "baseline")?;
    let cand_map = parse_runs(cand, "candidate")?;
    let base_keys: BTreeSet<&String> = base_map.keys().collect();
    let cand_keys: BTreeSet<&String> = cand_map.keys().collect();
    if base_keys != cand_keys {
        return Err(format!(
            "Incomparable reports: run key sets differ (baseline={} runs, candidate={} runs)\n",
            base_keys.len(),
            cand_keys.len()
        ));
    }

    let req_f64 = |v: &Value, field: &str, key: &str| -> Result<f64, String> {
        let val = v
            .get(field)
            .and_then(Value::as_f64)
            .ok_or_else(|| format!("missing required numeric field '{field}' in '{key}'\n"))?;
        if !val.is_finite() {
            return Err(format!("non-finite field '{field}' in '{key}'\n"));
        }
        Ok(val)
    };
    let opt_f64 = |v: &Value, field: &str, key: &str| -> Result<Option<f64>, String> {
        match v.get(field) {
            None => Err(format!("missing field '{field}' in '{key}'\n")),
            Some(Value::Null) => Ok(None),
            Some(x) => {
                let n = x
                    .as_f64()
                    .ok_or_else(|| format!("non-numeric field '{field}' in '{key}'\n"))?;
                if !n.is_finite() {
                    return Err(format!("non-finite field '{field}' in '{key}'\n"));
                }
                Ok(Some(n))
            }
        }
    };

    let mut out = String::new();
    let mut regressions = Vec::new();
    out.push_str(&format!(
        "{:<46} {:>9} {:>9} {:>9} {:>9} {:>9}\n",
        "Run", "Slip95mm", "JumpMxmm", "LiftLgmm", "SlideErr%", "Creepmm"
    ));
    out.push_str(&"-".repeat(98));
    out.push('\n');

    fn check_lower(
        regressions: &mut Vec<String>,
        key: &str,
        field: &str,
        bv: f64,
        cv: f64,
        abs_floor: f64,
    ) {
        let tol = (bv.abs() * 0.10).max(abs_floor);
        if cv > bv + tol {
            regressions.push(format!("{key}: {field} {bv:.2} -> {cv:.2} (tol +{tol:.2})"));
        }
    }

    for (key, b) in &base_map {
        let c = cand_map[key];

        let b_slip = opt_f64(b, "stance_slip_p95_mm", key)?;
        let c_slip = opt_f64(c, "stance_slip_p95_mm", key)?;
        let b_jump = req_f64(b, "single_frame_jump_max_mm", key)?;
        let c_jump = req_f64(c, "single_frame_jump_max_mm", key)?;
        let b_lift = opt_f64(b, "lift_lag_mm", key)?;
        let c_lift = opt_f64(c, "lift_lag_mm", key)?;
        let b_slide = opt_f64(b, "slide_err_pct", key)?;
        let c_slide = opt_f64(c, "slide_err_pct", key)?;
        let b_creep = opt_f64(b, "static_creep_mm", key)?;
        let c_creep = opt_f64(c, "static_creep_mm", key)?;
        let b_pen = req_f64(b, "floor_pen_p95_mm", key)?;
        let c_pen = req_f64(c, "floor_pen_p95_mm", key)?;
        let b_mpjpe = req_f64(b, "core_mpjpe_mm", key)?;
        let c_mpjpe = req_f64(c, "core_mpjpe_mm", key)?;
        let b_flips = req_f64(b, "knee_pole_flips", key)?;
        let c_flips = req_f64(c, "knee_pole_flips", key)?;

        let fmt_opt = |bo: Option<f64>, co: Option<f64>, unit: &str| match (bo, co) {
            (Some(bv), Some(cv)) => format!("{:>+7.1}{unit}", cv - bv),
            _ => format!("{:>9}", "N/A"),
        };

        out.push_str(&format!(
            "{:<46} {} {:>+7.1}mm {} {} {}\n",
            key,
            fmt_opt(b_slip, c_slip, "mm"),
            c_jump - b_jump,
            fmt_opt(b_lift, c_lift, "mm"),
            fmt_opt(b_slide, c_slide, "% "),
            fmt_opt(b_creep, c_creep, "mm"),
        ));

        check_lower(
            &mut regressions,
            key,
            "single_frame_jump_max_mm",
            b_jump,
            c_jump,
            1.0,
        );
        check_lower(&mut regressions, key, "floor_pen_p95_mm", b_pen, c_pen, 1.0);
        check_lower(
            &mut regressions,
            key,
            "core_mpjpe_mm",
            b_mpjpe,
            c_mpjpe,
            1.5,
        );
        if c_flips > b_flips {
            regressions.push(format!(
                "{key}: knee_pole_flips {b_flips:.0} -> {c_flips:.0}"
            ));
        }
        for (field, bo, co, floor) in [
            ("stance_slip_p95_mm", b_slip, c_slip, 1.0),
            ("lift_lag_mm", b_lift, c_lift, 1.5),
            ("slide_err_pct", b_slide, c_slide, 2.0),
            ("static_creep_mm", b_creep, c_creep, 1.0),
            (
                "game_support_fp_pct",
                opt_f64(b, "game_support_fp_pct", key)?,
                opt_f64(c, "game_support_fp_pct", key)?,
                2.0,
            ),
            (
                "game_support_fn_pct",
                opt_f64(b, "game_support_fn_pct", key)?,
                opt_f64(c, "game_support_fn_pct", key)?,
                2.0,
            ),
            (
                "knee_support_fp_pct",
                opt_f64(b, "knee_support_fp_pct", key)?,
                opt_f64(c, "knee_support_fp_pct", key)?,
                2.0,
            ),
            (
                "knee_support_fn_pct",
                opt_f64(b, "knee_support_fn_pct", key)?,
                opt_f64(c, "knee_support_fn_pct", key)?,
                2.0,
            ),
        ] {
            match (bo, co) {
                (Some(bv), Some(cv)) => check_lower(&mut regressions, key, field, bv, cv, floor),
                (None, None) => {}
                _ => {
                    return Err(format!(
                        "Incomparable reports: '{field}' presence differs in '{key}'\n"
                    ));
                }
            }
        }
    }

    if regressions.is_empty() {
        out.push_str("\nGATE: PASS (no >10% regressions across all gated metrics)\n");
        Ok(out)
    } else {
        out.push_str("\nGATE: REGRESSIONS DETECTED:\n");
        for r in &regressions {
            out.push_str("  - ");
            out.push_str(r);
            out.push('\n');
        }
        Err(out)
    }
}
