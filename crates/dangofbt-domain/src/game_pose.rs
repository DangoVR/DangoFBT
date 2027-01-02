//! Game-space joint positions before tracker binding offsets.

use crate::{
    AnkleOffsetMode, ArmReachError, BONE_COUNT, BindingOffset,
    Bone::*,
    BoneState, ChestOutputAnchor, GAME_OFFSET_BONES, GameProportions, GameSupport, HipOutputAnchor,
    Metres, Point, Rotation, Vector, WorldSpace,
    bone::{JointTarget, game_joint},
};

type Position = Point<WorldSpace>;
type Span = Vector<WorldSpace>;

#[derive(Debug, PartialEq)]
pub struct GamePose {
    /// Same order as `GAME_OFFSET_BONES`, including physical fallbacks.
    pub points: [BoneState; 8],
    /// Left arm, right arm, left leg, right leg. Each chain ends at the wrist or ankle.
    pub limbs: [Result<Option<[Position; 3]>, ArmReachError>; 4],
    /// Distance outside the game arm's reach, independent of elbow stabilization.
    pub wrist_gaps: [Metres; 2],
    pub spine: Option<[Position; 6]>,
}

const LEGS: [[crate::Bone; 2]; 2] = [[LeftUpperLeg, LeftLowerLeg], [RightUpperLeg, RightLowerLeg]];
const CONTACT_TOLERANCE: f32 = 0.005;
const CUSP_TOLERANCE: f32 = 0.0015;

pub fn game_pose(
    bones: &[BoneState; BONE_COUNT],
    wrists: [Option<Position>; 2],
    support: [GameSupport; 2],
    proportions: GameProportions,
) -> GamePose {
    let mut pose = GamePose {
        points: GAME_OFFSET_BONES.map(|bone| bones[bone.index()]),
        limbs: [Ok(None); 4],
        wrist_gaps: [Metres(0.0); 2],
        spine: None,
    };
    let mut p = proportions;
    if p.ankle_mode == AnkleOffsetMode::Tracker {
        p.ankle_height = Metres(0.0);
        p.ankle_shift = Metres(0.0);
    }
    let torso_changed = p.leg_percent != 100
        || p.torso_percent != 100
        || p.hip_percent != 100
        || p.chest_shift.0 != 0.0;
    if torso_changed || p.knee_shift.0 != 0.0 || p.ankle_height.0 != 0.0 || p.ankle_shift.0 != 0.0 {
        pose.rebuild_body(bones, support, p, torso_changed);
    }
    if p.arm_percent != 100 || p.elbow_shift.0 != 0.0 || p.shoulder_percent != 100 {
        for (side, (shoulder, forearm)) in
            [(LeftShoulder, LeftLowerArm), (RightShoulder, RightLowerArm)]
                .into_iter()
                .enumerate()
        {
            let shoulder = &bones[shoulder.index()];
            let delta = lateral_change(shoulder, shoulder.tail - shoulder.head, p.shoulder_percent);
            let upper = &mut pose.points[6 + side];
            let moved = BoneState {
                head: upper.head + delta,
                tail: upper.tail + delta,
                ..*upper
            };
            pose.limbs[side] = wrists[side]
                .ok_or(ArmReachError::MissingWrist)
                .and_then(|wrist| {
                    (*upper, pose.wrist_gaps[side]) = game_joint(
                        &moved,
                        &bones[forearm.index()],
                        JointTarget::Wrist(wrist),
                        f32::from(p.arm_percent) / 100.0,
                        p.elbow_shift,
                    )?;
                    Ok(Some([upper.head, upper.tail, wrist]))
                });
        }
    }
    pose
}

fn lateral_change(bone: &BoneState, offset: Span, percent: u8) -> Span {
    let axis = bone.rotation.rotate_vector(Vector::X);
    axis.scale(axis.dot(offset) * (f32::from(percent) - 100.0) / 100.0)
}

fn redirected(state: BoneState, head: Position, tail: Position) -> BoneState {
    let swing = Rotation::from_two_vectors(state.tail - state.head, tail - head);
    BoneState {
        head,
        tail,
        length: Metres(head.distance(tail)),
        rotation: swing * state.rotation,
        geometric_orientation: swing * state.geometric_orientation,
        output_orientation: swing * state.output_orientation,
        ..state
    }
}

fn smoothstep(edge0: f32, edge1: f32, value: f32) -> f32 {
    let t = ((value - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Ramps from 0 for extended/90°-bent legs to 1 for tightly folded legs (e.g. hugging knees),
/// where keeping the hip-to-ankle chord fixed amplifies segment-split changes by ~1/d.
fn fold_weight(thigh: Span, shin: Span) -> f32 {
    let alignment = thigh.normalize_or_zero().dot(shin.normalize_or_zero());
    smoothstep(-0.45, -0.75, alignment)
}

fn seated_hug_weight(upper: &BoneState, lower: &BoneState) -> f32 {
    let thigh = (upper.tail - upper.head).normalize_or_zero();
    let shin = (lower.tail - lower.head).normalize_or_zero();
    let leg_len = upper.length.0 + lower.length.0;
    if thigh.length_sq() < 1e-6 || shin.length_sq() < 1e-6 || leg_len <= 1e-4 {
        return 0.0;
    }
    let fold = smoothstep(0.70, 0.89, -thigh.dot(shin));
    let lift = smoothstep(0.32, 0.44, thigh.0[1]);
    let low_pelvis = smoothstep(0.20, 0.165, (upper.head.0[1] - lower.tail.0[1]) / leg_len);
    fold * lift * low_pelvis
}

struct Leg {
    socket: Span,
    kneecap: Span,
    thigh: Span,
    unshifted_thigh_len: f32,
    shin: Span,
    shin_offset: Span,
    phys_knee: Position,
    phys_ankle: Position,
    knee: Position,
    ankle: Position,
    support: GameSupport,
    seated_hug: f32,
}

struct Placement {
    joints: [Position; 3],
    correction: Span,
    fraction: f32,
}

// Preserve the measured gap between opposing soles without pinning either foot in space.
fn sole_pair_adjustment(legs: &[Leg; 2], left: &BoneState, right: &BoneState) -> Span {
    let gap_sq = (right.tail - left.tail).length_sq();
    let release = 0.06_f32;
    if gap_sq >= release * release {
        return Span::ZERO;
    }
    let up = |foot: &BoneState| foot.rotation.rotate_vector(Vector::Y);
    let facing = smoothstep(-0.5, -0.9, up(left).dot(up(right)));
    let weight = facing * smoothstep(release, 0.015, gap_sq.sqrt());
    let [l, r] = legs
        .each_ref()
        .map(|leg| leg.socket + leg.thigh + leg.shin + leg.shin_offset);
    let measured = legs[1].phys_ankle - legs[0].phys_ankle;
    ((r - l) - measured).scale(0.5 * weight)
}

fn blend_orientations(point: &mut BoneState, target: &BoneState, weight: f32) {
    point.rotation = point.rotation.slerp(target.rotation, weight);
    point.geometric_orientation = point
        .geometric_orientation
        .slerp(target.geometric_orientation, weight);
    point.output_orientation = point
        .output_orientation
        .slerp(target.output_orientation, weight);
}

impl GamePose {
    /// Returns the tracker reference before foot anchoring and binding offsets.
    ///
    /// # Panics
    /// Panics if `slot` is outside `GAME_OFFSET_BONES`.
    #[must_use]
    pub fn output_reference(
        &self,
        bones: &[BoneState; BONE_COUNT],
        slot: usize,
        p: GameProportions,
    ) -> BoneState {
        let mut point = self.points[slot];
        match GAME_OFFSET_BONES[slot] {
            Hip if p.hip_anchor != HipOutputAnchor::Legs => {
                let percent = p.hip_anchor.percent();
                let mut waist = bones[LowerWaist.index()];
                point.tail = if percent < 50 {
                    point.tail.lerp(point.head, f32::from(percent) / 50.0)
                } else if percent > 50 && waist.length.0 > 0.0 {
                    if let Some(spine) = &self.spine {
                        waist = redirected(waist, spine[3], spine[4]);
                    }
                    let weight = f32::from(percent - 50) / 100.0;
                    blend_orientations(&mut point, &waist, weight);
                    point.head.lerp(waist.head, weight)
                } else {
                    point.head
                };
                point.head = point.tail;
                point.length = Metres(0.0);
            }
            UpperChest
                if p.chest_anchor != ChestOutputAnchor::Upper || p.chest_rotation_percent != 0 =>
            {
                let lower = bones[LowerChest.index()];
                if lower.length.0 > 0.0 {
                    let tail = self.spine.as_ref().map_or(lower.tail, |spine| spine[2]);
                    point.tail = match p.chest_anchor {
                        ChestOutputAnchor::Upper => point.tail,
                        ChestOutputAnchor::Center => point.tail.lerp(tail, 0.5),
                        ChestOutputAnchor::Lower => tail,
                    };
                    point.head = point.tail;
                    point.length = Metres(0.0);
                    if p.chest_rotation_percent != 0 {
                        let lower = self
                            .spine
                            .as_ref()
                            .map_or(lower, |spine| redirected(lower, spine[1], tail));
                        blend_orientations(
                            &mut point,
                            &lower,
                            f32::from(p.chest_rotation_percent) / 100.0,
                        );
                    }
                }
            }
            LeftFoot | RightFoot if p.ankle_mode == AnkleOffsetMode::Tracker => {
                let delta = BindingOffset {
                    up: p.ankle_height,
                    forward: p.ankle_shift,
                }
                .displacement(&point);
                point.head = point.head + delta;
                point.tail = point.tail + delta;
            }
            _ => {}
        }
        point
    }

    fn rebuild_body(
        &mut self,
        bones: &[BoneState; BONE_COUNT],
        support: [GameSupport; 2],
        p: GameProportions,
        torso_changed: bool,
    ) {
        let hip = &bones[Hip.index()];
        let torso =
            [UpperChest, LowerChest, UpperWaist, LowerWaist].map(|bone| &bones[bone.index()]);
        let torso_scale = f32::from(p.torso_percent) / 100.0;
        let torso_delta = torso
            .iter()
            .map(|bone| bone.tail - bone.head)
            .fold(hip.tail - hip.head, |acc, span| acc + span)
            .scale(torso_scale - 1.0);
        // Keep planted contact targets horizontally anchored to the physical pose so leaning or
        // squatting with torso_percent != 100% does not drag locked feet/knees across the floor.
        let torso_lift = Vector::new(0.0, torso_delta.0[1], 0.0);
        let scale = (f32::from(p.leg_percent) - 100.0) / 100.0;
        let mut leg_valid = [false; 2];
        let mut a_len = [0.0_f32; 2];
        let mut b_len = [0.0_f32; 2];
        let mut knee_bent = [0.0_f32; 2];
        let mut shin_folded_out = [0.0_f32; 2];
        let legs: [Leg; 2] = std::array::from_fn(|i| {
            let [upper, lower] = LEGS[i].map(|bone| &bones[bone.index()]);
            let thigh = upper.tail - upper.head;
            let shin = lower.tail - lower.head;
            // Scale standing height, not the diagonal that includes the signed foot shift.
            let thigh_up = upper.rotation.rotate_vector(Vector::Y);
            let shin_up = lower.rotation.rotate_vector(Vector::Y);
            let a = -thigh_up.dot(thigh);
            let b = -shin_up.dot(shin);
            a_len[i] = a;
            b_len[i] = b;
            let shift = p.knee_shift.0;
            let ankle_up = p.ankle_height.0;
            leg_valid[i] = a > 0.0
                && b > 0.0
                && a * (1.0 + scale) > shift
                && b * (1.0 + scale) - ankle_up > -shift;
            let thigh_dir = thigh.normalize_or_zero();
            let shin_dir = shin.normalize_or_zero();
            knee_bent[i] = smoothstep(0.65, 0.25, thigh_dir.dot(shin_dir));
            let shin_horiz = smoothstep(0.65, 0.25, -shin_dir.0[1]);
            shin_folded_out[i] = (knee_bent[i] * shin_horiz).max(support[i].knee.clamp(0.0, 1.0));
            let thigh = thigh - thigh_up.scale(a * scale);
            let unshifted_thigh_len = thigh.length();
            let shin_offset =
                lower
                    .rotation
                    .rotate_vector(Vector::new(0.0, ankle_up, -p.ankle_shift.0));
            let shin = shin - shin_up.scale(b * scale);
            let effective_shift =
                shift * (1.0 - fold_weight(thigh, shin)) * (1.0 - support[i].knee);
            let socket = upper.head - hip.tail;
            Leg {
                socket: socket + lateral_change(hip, socket, p.hip_percent),
                kneecap: upper.rotation.rotate_vector(Vector::new(0.0, 0.0, -1.0)),
                thigh: thigh + thigh_up.scale(effective_shift),
                unshifted_thigh_len,
                shin: shin - shin_up.scale(effective_shift),
                shin_offset,
                phys_knee: upper.tail,
                phys_ankle: lower.tail,
                knee: upper.tail + torso_lift,
                ankle: lower.tail + torso_lift,
                support: support[i],
                seated_hug: seated_hug_weight(upper, lower),
            }
        });
        // Exclude folded-back shin standing height only when neither leg is straight-standing
        // (covers bilateral kneeling and half-kneeling without collapsing single-leg stance).
        let shin_excluded =
            shin_folded_out[0].max(shin_folded_out[1]) * knee_bent[0].min(knee_bent[1]);
        let standing_gain = 0.5 * ((a_len[0] + b_len[0]) + (a_len[1] + b_len[1])) * scale;
        let kneeling_gain = 0.5 * (a_len[0] + a_len[1]) * scale;
        let gain = standing_gain + (kneeling_gain - standing_gain) * shin_excluded;
        if !torso_changed {
            let pair = if leg_valid[0] && leg_valid[1] {
                sole_pair_adjustment(&legs, &self.points[1], &self.points[2])
            } else {
                Span::ZERO
            };
            let mut fractions = [1.0_f32; 2];
            let mut chains: [[Position; 3]; 2] = std::array::from_fn(|i| {
                let upper = self.points[3 + i];
                if !leg_valid[i] {
                    return [upper.head, upper.tail, legs[i].phys_ankle];
                }
                let placed = legs[i].place(hip.tail, if i == 0 { pair } else { pair.scale(-1.0) });
                let t = placed.fraction;
                fractions[i] = t;
                let [socket, knee, ankle] = placed.joints;
                [
                    upper.head.lerp(socket, t),
                    upper.tail.lerp(knee, t),
                    legs[i].phys_ankle.lerp(ankle, t),
                ]
            });
            if leg_valid[0] && leg_valid[1] {
                apply_leg_separation(&mut chains, &legs, fractions, hip);
            }
            for (i, [socket, knee, base_ankle]) in chains.into_iter().enumerate() {
                if !leg_valid[i] {
                    self.limbs[2 + i] = Err(ArmReachError::Ambiguous);
                    continue;
                }
                let ankle = base_ankle + legs[i].shin_offset.scale(fractions[i]);
                let knee_target = stabilize_knee_target(
                    socket,
                    knee,
                    base_ankle,
                    ankle,
                    legs[i].kneecap,
                    legs[i].support.knee,
                );
                let upper = self.points[3 + i];
                self.points[3 + i] = redirected(upper, socket, knee_target);
                self.limbs[2 + i] = Ok(Some([socket, knee, ankle]));
                let foot = &mut self.points[1 + i];
                foot.tail = ankle + (foot.tail - foot.head);
                foot.head = ankle;
            }
            return;
        }
        let chest = torso[0].length.0 + torso[1].length.0;
        let waist = torso[2].length.0 + torso[3].length.0;
        let ratio = torso_scale - gain / (chest + waist);
        let chest_ratio = ratio + p.chest_shift.0 / chest;
        let waist_ratio = ratio - p.chest_shift.0 / waist;
        // Validate torso segment positivity against posture-independent worst-case gain so
        // dynamic shin folding cannot cross the validity boundary and snap to physical pose.
        let min_ratio = torso_scale - standing_gain.max(kneeling_gain) / (chest + waist);
        if !(leg_valid[0]
            && leg_valid[1]
            && chest > 0.0
            && waist > 0.0
            && min_ratio + p.chest_shift.0 / chest > 0.0
            && min_ratio - p.chest_shift.0 / waist > 0.0
            && chest_ratio > 0.0
            && waist_ratio > 0.0)
        {
            self.limbs[2..].fill(Err(ArmReachError::Ambiguous));
            return;
        }
        let mut spans: [Span; 4] = std::array::from_fn(|i| {
            let factor = if i < 2 { chest_ratio } else { waist_ratio };
            (torso[i].tail - torso[i].head).scale(factor)
        });
        let hip_span = (hip.tail - hip.head).scale(torso_scale);
        // Dividing by projected length amplifies corrections nearly parallel to the spine.
        let torso_length = ((chest + waist) * torso_scale - gain).max(0.01);
        let contacts = support
            .iter()
            .map(|s| s.knee + (1.0 - s.knee) * s.foot)
            .sum::<f32>()
            .max(1.0);
        let pair = sole_pair_adjustment(&legs, &self.points[1], &self.points[2]);
        let mut spine = [torso[0].head; 6];
        let mut pass = 0;
        let placements = loop {
            for (i, span) in spans.iter().enumerate() {
                spine[i + 1] = spine[i] + *span;
            }
            spine[5] = spine[4] + hip_span;
            let placed = [
                legs[0].place(spine[5], pair),
                legs[1].place(spine[5], pair.scale(-1.0)),
            ];
            let change = placed[0].correction + placed[1].correction;
            if pass == 3 || change.length_sq() < 1e-10 {
                break placed;
            }
            // Only swing where the existing torso has leverage. Limit each pass to ~1 degree.
            let axis = change.normalize_or_zero();
            let tangents = spans.map(|span| {
                let direction = span.normalize_or_zero();
                axis - direction.scale(axis.dot(direction))
            });
            let step = (change.length() / (contacts * torso_length)).min(0.02);
            for (span, tangent) in spans.iter_mut().zip(tangents) {
                let length = span.length();
                *span = (span.normalize_or_zero() + tangent.scale(step))
                    .normalize_or_zero()
                    .scale(length);
            }
            pass += 1;
        };

        // One fraction for the entire connected chain bounds both support errors even in conflict.
        let t = placements[0].fraction.min(placements[1].fraction);
        for (i, bone) in torso.into_iter().enumerate() {
            spine[i + 1] = bone.tail.lerp(spine[i + 1], t);
        }
        spine[5] = hip.tail.lerp(spine[5], t);
        self.spine = Some(spine);
        self.points[0].head = spine[4];
        self.points[0].tail = spine[5];
        self.points[0].length = Metres(spine[4].distance(spine[5]));
        self.points[5] = redirected(self.points[5], spine[0], spine[1]);
        let mut chains: [[Position; 3]; 2] = std::array::from_fn(|i| {
            let upper = self.points[3 + i];
            let [socket, knee, ankle] = placements[i].joints;
            [
                upper.head.lerp(socket, t),
                upper.tail.lerp(knee, t),
                legs[i].phys_ankle.lerp(ankle, t),
            ]
        });
        apply_leg_separation(&mut chains, &legs, [t, t], hip);
        for (i, [socket, knee, base_ankle]) in chains.into_iter().enumerate() {
            let ankle = base_ankle + legs[i].shin_offset.scale(t);
            let knee_target = stabilize_knee_target(
                socket,
                knee,
                base_ankle,
                ankle,
                legs[i].kneecap,
                legs[i].support.knee,
            );
            let upper = self.points[3 + i];
            self.points[3 + i] = redirected(upper, socket, knee_target);
            self.limbs[2 + i] = Ok(Some([socket, knee, ankle]));
            let foot = &mut self.points[1 + i];
            foot.tail = ankle + (foot.tail - foot.head);
            foot.head = ankle;
        }
    }
}

/// Keeps the virtual knee tracker target from falling behind the hip-to-ankle chord
/// when a forward game `ankle_shift` moves the ankle ahead of a straight leg.
fn stabilize_knee_target(
    socket: Position,
    knee: Position,
    base_ankle: Position,
    ankle: Position,
    kneecap: Span,
    knee_support: f32,
) -> Position {
    let delta_a = ankle - base_ankle;
    if delta_a.length_sq() < 1e-10 || knee_support >= 1.0 {
        return knee;
    }
    let c0 = base_ankle - socket;
    let c1 = ankle - socket;
    let c0_len_sq = c0.length_sq();
    let c1_len_sq = c1.length_sq();
    if c0_len_sq < 1e-6 || c1_len_sq < 1e-6 {
        return knee;
    }
    let femur = knee - socket;
    let tibia = base_ankle - knee;
    let femur_dir = femur.normalize_or_zero();
    let tibia_dir = tibia.normalize_or_zero();
    // Only apply on genuinely extended legs; deep knee flexion must never activate
    // straight-leg compensation even if the hip-ankle chord crosses the kneecap axis.
    let ext_w = smoothstep(0.75, 0.94, femur_dir.dot(tibia_dir));
    if ext_w <= 0.0 {
        return knee;
    }
    let q = (femur.dot(c0) / c0_len_sq).clamp(0.0, 1.0);
    let r0 = femur - c0.scale(q);
    let c1_dir = c1.scale(c1_len_sq.sqrt().recip());
    let perp_shift = delta_a - c1_dir.scale(delta_a.dot(c1_dir));
    let shift_at_knee = perp_shift.scale(q);
    let shift_len_sq = shift_at_knee.length_sq();
    if shift_len_sq < 1e-10 {
        return knee;
    }
    let cap_proj = kneecap - c1_dir.scale(kneecap.dot(c1_dir));
    let cap_len = cap_proj.length();
    let cap_w = smoothstep(0.15, 0.40, cap_len);
    if cap_w <= 0.0 {
        return knee;
    }
    let cap_perp = cap_proj.scale(cap_len.recip());
    let fwd0 = r0.dot(cap_perp);
    let erode = shift_at_knee.dot(cap_perp);
    if erode <= 0.0 {
        return knee;
    }
    let straight_w = smoothstep(0.065, 0.025, fwd0.max(0.0));
    let erode_dir_w = smoothstep(0.0, 0.25, erode / shift_len_sq.sqrt());
    let weight = (1.0 - knee_support.clamp(0.0, 1.0)) * ext_w * cap_w * straight_w * erode_dir_w;
    if weight <= 0.0 {
        return knee;
    }
    knee + shift_at_knee.scale(weight)
}

fn apply_leg_separation(
    chains: &mut [[Position; 3]; 2],
    legs: &[Leg; 2],
    fractions: [f32; 2],
    hip: &BoneState,
) {
    let hip_right = hip.rotation.rotate_vector(Vector::X);
    let phys_ksep = hip_right.dot(legs[1].phys_knee - legs[0].phys_knee);
    let game_ksep = hip_right.dot(chains[1][1] - chains[0][1]);
    // Keep the measured gap through contact, then release as the legs cross.
    let gap = 0.04;
    let deficit = phys_ksep.min(gap) - game_ksep;
    if deficit > 0.0 && phys_ksep > -gap {
        let correction = deficit * smoothstep(-gap, 0.0, phys_ksep);
        restore_knee_separation(chains, legs, hip_right, correction, 1.0);
    }
    let phys_adiff = legs[1].phys_ankle - legs[0].phys_ankle;
    let phys_asep = hip_right.dot(phys_adiff);
    let offset = [0, 1].map(|i| legs[i].shin_offset.scale(fractions[i]));
    let game_asep = hip_right.dot((chains[1][2] + offset[1]) - (chains[0][2] + offset[0]));
    let sagittal = (phys_adiff - hip_right.scale(phys_asep)).length();
    let proximity = smoothstep(0.25, 0.12, sagittal);
    let ankle_gap = 0.10;
    let ankle_deficit = phys_asep.min(ankle_gap) - game_asep;
    if ankle_deficit > 0.0 && phys_asep > -gap && proximity > 0.0 {
        let correction = ankle_deficit * smoothstep(-gap, 0.0, phys_asep) * proximity;
        restore_ankle_separation(chains, legs, hip_right, correction);
    }

    // On one side the legs can stack even when staggered knees and ankles are well apart.
    let roll = smoothstep(0.35, 0.8, hip_right.0[1].abs());
    if roll == 0.0 || phys_ksep <= gap {
        return;
    }
    let width = hip_right.dot(chains[1][0] - chains[0][0]);
    let knee_gap = hip_right.dot(chains[1][1] - chains[0][1]);
    let loss = phys_ksep.min(width) - knee_gap.max(gap);
    let load = legs
        .iter()
        .map(|leg| leg.support.knee.max(leg.effective_foot()))
        .fold(0.0_f32, f32::max);
    if loss <= 0.0 || load >= 1.0 {
        return;
    }

    // Use the scaled hip span for clearance, with narrower calves than thighs.
    let [[lh, lk, la], [rh, rk, ra]] = *chains;
    let thigh_gap = segment_gap(lh, lk, rh, rk);
    let calf_gap = segment_gap(lk, la + offset[0], rk, ra + offset[1]);
    let close = smoothstep(1.25, 0.85, thigh_gap.min(1.5 * calf_gap) / width);
    let correction = loss * close * roll * (1.0 - load);
    if correction > 0.0 {
        // Swivel instead of uncrossing the feet as the ankles come together.
        let follow = smoothstep(0.0, ankle_gap, phys_asep);
        restore_knee_separation(chains, legs, hip_right, correction, follow);
    }
}

fn segment_gap(a: Position, b: Position, c: Position, d: Position) -> f32 {
    let u = b - a;
    let v = d - c;
    let w = a - c;
    let uu = u.length_sq().max(1e-12);
    let vv = v.length_sq().max(1e-12);
    let uv = u.dot(v);
    let uw = u.dot(w);
    let vw = v.dot(w);
    // Clamp the closest pair to the finite segments, including parallel overlap.
    let det = (uu * vv - uv * uv).max(1e-12);
    let s = ((uv * vw - vv * uw) / det).clamp(0.0, 1.0);
    let t = ((vw + uv * s) / vv).clamp(0.0, 1.0);
    let s = ((uv * t - uw) / uu).clamp(0.0, 1.0);
    (w + u.scale(s) - v.scale(t)).length()
}

fn restore_knee_separation(
    chains: &mut [[Position; 3]; 2],
    legs: &[Leg; 2],
    hip_right: Span,
    correction: f32,
    ankle_follow: f32,
) {
    let eff_foot = legs.each_ref().map(Leg::effective_foot);
    let mobility = legs.each_ref().map(|leg| 1.0 - leg.support.knee);
    let total_mobility = mobility[0] + mobility[1];
    let max_mobility = mobility[0].max(mobility[1]);
    if total_mobility <= 1e-6 || max_mobility <= 1e-6 {
        return;
    }
    let apply_side = |chains: &mut [[Position; 3]; 2], side: usize, need: f32| {
        if need <= 1e-7 || mobility[side] <= 1e-6 {
            return need;
        }
        let outward = hip_right.scale(if side == 0 { -1.0 } else { 1.0 });
        let free_need = need * (1.0 - eff_foot[side]) * ankle_follow;
        let achieved = abduct_free_leg(&mut chains[side], outward, free_need);
        let swivel_need = (need - achieved).max(0.0);
        let swivel =
            swivel_planted_knee(&mut chains[side], outward, legs[side].kneecap, swivel_need);
        swivel_need - swivel
    };
    let deficit = correction * max_mobility;
    let [left, right] =
        [0, 1].map(|side| apply_side(chains, side, deficit * (mobility[side] / total_mobility)));
    apply_side(chains, 0, right);
    apply_side(chains, 1, left);
}

fn restore_ankle_separation(
    chains: &mut [[Position; 3]; 2],
    legs: &[Leg; 2],
    hip_right: Span,
    correction: f32,
) {
    let mobility = legs.each_ref().map(|leg| 1.0 - leg.effective_foot());
    let total_mobility = mobility[0] + mobility[1];
    let max_mobility = mobility[0].max(mobility[1]);
    if total_mobility <= 1e-6 || max_mobility <= 1e-6 {
        return;
    }
    let apply_side = |chains: &mut [[Position; 3]; 2], side: usize, need: f32| {
        if need <= 1e-7 || mobility[side] <= 1e-6 {
            return need;
        }
        let outward = hip_right.scale(if side == 0 { -1.0 } else { 1.0 });
        let whole_need = need * (1.0 - legs[side].support.knee);
        let achieved = abduct_free_ankle(&mut chains[side], outward, whole_need);
        let shin_need = (need - achieved).max(0.0);
        let shin_achieved = abduct_free_shin(&mut chains[side], outward, shin_need);
        shin_need - shin_achieved
    };
    let deficit = correction * max_mobility;
    let [left, right] =
        [0, 1].map(|side| apply_side(chains, side, deficit * (mobility[side] / total_mobility)));
    apply_side(chains, 0, right);
    apply_side(chains, 1, left);
}

fn abduct_vector(v: Span, outward: Span, delta: f32) -> Option<(Span, f32)> {
    if delta <= 0.0 {
        return None;
    }
    let len = v.length();
    if len < 1e-6 {
        return None;
    }
    let cur_out = v.dot(outward);
    let target_out = (cur_out + delta).min(0.99 * len);
    let achieved = target_out - cur_out;
    if achieved <= 1e-7 {
        return None;
    }
    let perp = v - outward.scale(cur_out);
    let perp_len = perp.length();
    if perp_len < 1e-6 {
        return None;
    }
    let new_perp_len = (len * len - target_out * target_out).max(0.0).sqrt();
    let rotated = outward.scale(target_out) + perp.scale(new_perp_len / perp_len);
    Some((rotated, achieved))
}

fn abduct_free_leg(chain: &mut [Position; 3], outward: Span, delta: f32) -> f32 {
    let thigh = chain[1] - chain[0];
    let Some((new_thigh, achieved)) = abduct_vector(thigh, outward, delta) else {
        return 0.0;
    };
    let shin = chain[2] - chain[1];
    let new_knee = chain[0] + new_thigh;
    chain[1] = new_knee;
    chain[2] = new_knee + shin;
    achieved
}

fn abduct_free_ankle(chain: &mut [Position; 3], outward: Span, delta: f32) -> f32 {
    let reach = chain[2] - chain[0];
    let Some((new_reach, achieved)) = abduct_vector(reach, outward, delta) else {
        return 0.0;
    };
    let swing = Rotation::from_two_vectors(reach, new_reach);
    let thigh = chain[1] - chain[0];
    chain[1] = chain[0] + swing.rotate_vector(thigh);
    chain[2] = chain[0] + new_reach;
    achieved
}

fn abduct_free_shin(chain: &mut [Position; 3], outward: Span, delta: f32) -> f32 {
    let shin = chain[2] - chain[1];
    let Some((new_shin, achieved)) = abduct_vector(shin, outward, delta) else {
        return 0.0;
    };
    chain[2] = chain[1] + new_shin;
    achieved
}

fn swivel_planted_knee(chain: &mut [Position; 3], outward: Span, kneecap: Span, delta: f32) -> f32 {
    if delta <= 0.0 {
        return 0.0;
    }
    let chord = chain[2] - chain[0];
    let d = chord.length();
    if d < 1e-6 {
        return 0.0;
    }
    let axis = chord.scale(d.recip());
    let thigh = chain[1] - chain[0];
    let along = thigh.dot(axis);
    let radial = thigh - axis.scale(along);
    let radius = radial.length();
    if radius < 1e-5 {
        return 0.0;
    }
    let out_perp = outward - axis.scale(outward.dot(axis));
    let out_len = out_perp.length();
    if out_len < 1e-5 {
        return 0.0;
    }
    let e_out = out_perp.scale(out_len.recip());
    let u0 = radial.scale(radius.recip());
    let c0 = u0.dot(e_out).clamp(-1.0, 1.0);
    let leverage = radius * out_len;
    let c1 = (c0 + delta / leverage).min(1.0);
    let achieved = (c1 - c0) * leverage;
    if achieved <= 1e-7 {
        return 0.0;
    }
    let mut u_perp = u0 - e_out.scale(c0);
    if u_perp.length_sq() < 1e-8 {
        let cap_perp = kneecap - axis.scale(kneecap.dot(axis));
        u_perp = cap_perp - e_out.scale(cap_perp.dot(e_out));
    }
    let u_perp_dir = u_perp.normalize_or_zero();
    let sin_part = (1.0 - c1 * c1).max(0.0).sqrt();
    let u1 = if u_perp_dir.length_sq() > 1e-8 {
        e_out.scale(c1) + u_perp_dir.scale(sin_part)
    } else {
        let ortho = axis.cross(e_out).normalize_or_zero();
        e_out.scale(c1) + ortho.scale(sin_part)
    };
    chain[1] = chain[0] + axis.scale(along) + u1.scale(radius);
    achieved
}

impl Leg {
    fn effective_foot(&self) -> f32 {
        // Sitting with knees pulled up and folded tightly (hugging knees) bears weight on the
        // pelvis rather than the tucked feet; pinning the ankle across a tiny hip-ankle chord
        // would flip or cross the knees.
        self.support.foot * (1.0 - self.seated_hug)
    }

    fn place(&self, pelvis: Position, pair: Span) -> Placement {
        let root = pelvis + self.socket;
        let knee = self.support.knee;
        let foot = self.effective_foot();
        let mut thigh = self.thigh;
        let mut shin = self.shin;
        let target = (self.thigh + self.shin + pair).lerp(self.ankle - root, foot);
        if knee < 1.0 && (target - thigh - shin).length_sq() > 1e-12 {
            [thigh, shin] = self.bend(target);
        }
        let knee_target = thigh.lerp(self.knee - root, knee);
        let mut shin_target = target - thigh;
        if knee > 0.0 {
            let anchored = knee_target.normalize_or_zero().scale(thigh.length());
            // A planted knee makes the shin pivot locally. With both ends loaded,
            // the measured shin length takes precedence over the game length.
            let pinned = self.shin.lerp(self.ankle - self.knee, foot);
            let adjustment = (knee_target - anchored).scale(foot);
            shin_target = shin_target.lerp(pinned, knee) + adjustment;
            thigh = anchored;
            let length = shin.length();
            shin = (shin.lerp(pinned, knee) + adjustment)
                .normalize_or_zero()
                .scale(length + knee * (pinned.length() - length));
        }
        // Measure spine/knee conflict against the unshifted scaled thigh length so an
        // attenuating knee_shift `(1 - knee)` does not induce a spurious `k * (1 - k)` hip dip.
        let knee_error = if knee > 0.0 {
            let reach_target = knee_target
                .normalize_or_zero()
                .scale(self.unshifted_thigh_len);
            ((self.knee - root) - reach_target).scale(knee)
        } else {
            Span::ZERO
        };
        let foot_error = shin_target - shin;
        // Blend the gain, not the tolerance: a small load change affects the whole spine.
        let fraction = |error: Span, weight: f32| {
            if weight == 0.0 {
                return 1.0;
            }
            let loaded = CONTACT_TOLERANCE
                / (error.length_sq() + CONTACT_TOLERANCE * CONTACT_TOLERANCE).sqrt();
            1.0 - weight + weight * loaded
        };
        Placement {
            joints: [root, root + thigh, root + thigh + shin],
            correction: knee_error + foot_error.scale(1.0 - knee),
            fraction: fraction(knee_error, knee).min(fraction(foot_error, foot)),
        }
    }

    fn bend(&self, target: Span) -> [Span; 2] {
        let a = self.thigh.length();
        let b = self.shin.length();
        let outer = a + b;
        let inner = (a - b).abs();
        let ref_reach = self.thigh + self.shin;
        let chord = ref_reach.length();
        let distance = target.length();
        if distance < 1e-6 || ref_reach.length_sq() < 1e-12 {
            return [self.thigh, self.shin];
        }
        let thigh_dir = self.thigh.normalize_or_zero();
        let shin_dir = self.shin.normalize_or_zero();
        let alignment = thigh_dir.dot(shin_dir);
        let swing = Rotation::from_two_vectors(ref_reach, target);
        let axis = target.scale(distance.recip());
        let rotated = swing.rotate_vector(self.thigh);
        let radial = axis.cross(rotated).cross(axis);
        let swung_bend = radial.normalize_or_zero();
        // On deeply folded legs the hip-ankle chord is short and rotates wildly under small
        // pelvis shifts; keep the pole anchored to the anatomical knee-apex bisector.
        let apex_bend = axis
            .cross(thigh_dir - shin_dir)
            .cross(axis)
            .normalize_or_zero();
        let fold_pole = smoothstep(0.0, -0.45, alignment);
        let straight_pole = smoothstep(0.85, 0.97, alignment);
        let sagittal_bend = axis.cross(self.kneecap).cross(axis).normalize_or_zero();
        let fold_bend = if swung_bend.length_sq() > 1e-8 && apex_bend.length_sq() > 1e-8 {
            swung_bend.lerp(apex_bend, fold_pole)
        } else if apex_bend.length_sq() > 1e-8 {
            apex_bend
        } else {
            swung_bend
        };
        let bend = if straight_pole > 0.0 && sagittal_bend.length_sq() > 1e-8 {
            if swung_bend.length_sq() > 1e-8 {
                // A tiny ankle correction must not replace the measured pole, unless the
                // leg is nearly straight and radial bend is itself noise-dominated. Opposite
                // poles would cancel halfway and flip the knee across the chord.
                let adjustment = (target - self.thigh - self.shin).length();
                let small_bend =
                    smoothstep(0.025, 0.005, radial.length()) * smoothstep(0.0, 0.002, adjustment);
                let trigger = smoothstep(0.0, 0.5 * radial.length(), adjustment).max(small_bend);
                let weight =
                    straight_pole * trigger * smoothstep(-1.0, 0.0, swung_bend.dot(sagittal_bend));
                swung_bend.lerp(sagittal_bend, weight)
            } else {
                sagittal_bend
            }
        } else {
            fold_bend
        };
        // Near extension the pole is noise. Bound the new slack by the observed bend.
        let min_reach = inner.max(outer - 4.0 * (outer - chord).max(0.0));
        let d = distance.clamp(min_reach, outer);
        if bend.length_sq() < 1e-8
            || ((d - chord).abs() < 1e-6 && fold_pole == 0.0 && straight_pole == 0.0)
        {
            return [rotated, swing.rotate_vector(self.shin)];
        }
        let along = ((a - b) * outer + d * d) / (2.0 * d);
        // Round the square-root cusp without moving the ankle. At full reach the
        // added slack is width / 4; never round past the measured bend.
        let width = (outer - chord).min(4.0 * CUSP_TOLERANCE);
        let slack = if width > 0.0 && outer - distance < width {
            (outer - distance + width).max(0.0).powi(2) / (4.0 * width)
        } else {
            outer - d
        };
        let height = (slack * (outer + d) * (d - inner) * (d + inner)).sqrt() / (2.0 * d);
        let thigh = axis.scale(along) + bend.normalize_or_zero().scale(height);
        [thigh, axis.scale(d) - thigh]
    }
}

#[cfg(test)]
#[path = "game_pose_tests.rs"]
mod tests;
