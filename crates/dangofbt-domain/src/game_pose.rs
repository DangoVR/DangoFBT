//! Game-space joint positions before tracker binding offsets.

use crate::{
    ArmReachError, BONE_COUNT,
    Bone::*,
    BoneState, GAME_OFFSET_BONES, GameProportions, GameSupport, Metres, Point, Rotation, Vector,
    WorldSpace,
    bone::{JointTarget, game_joint},
    game_leg,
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
const CUSP_TOLERANCE: f32 = 0.0005;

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
    let p = proportions;
    if p.leg_percent != 100 || p.hip_percent != 100 || p.chest_shift.0 != 0.0 {
        pose.rebuild_body(bones, support, p);
    } else if p.knee_shift.0 != 0.0 {
        for (side, [thigh, shin]) in LEGS.into_iter().enumerate() {
            let upper = &bones[thigh.index()];
            let lower = &bones[shin.index()];
            let fold = fold_weight(upper.tail - upper.head, lower.tail - lower.head);
            let effective_shift = Metres(p.knee_shift.0 * (1.0 - fold));
            let load = support[side].knee;
            pose.limbs[2 + side] = game_leg(upper, lower, effective_shift).map(|split| {
                // Blend after solving so a folded leg cannot cross its reach limit as load changes.
                let leg = if load == 0.0 {
                    split
                } else if load == 1.0 {
                    *upper
                } else {
                    redirected(*upper, upper.head, split.tail.lerp(upper.tail, load))
                };
                pose.points[3 + side] = leg;
                Some([leg.head, leg.tail, lower.tail])
            });
        }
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

struct Leg {
    socket: Span,
    pre_shift_reach: Span,
    kneecap: Span,
    thigh: Span,
    shin: Span,
    knee: Position,
    ankle: Position,
    support: GameSupport,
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
    let [l, r] = legs.each_ref().map(|leg| leg.socket + leg.pre_shift_reach);
    let measured = legs[1].ankle - legs[0].ankle;
    ((r - l) - measured).scale(0.5 * weight)
}

impl GamePose {
    fn rebuild_body(
        &mut self,
        bones: &[BoneState; BONE_COUNT],
        support: [GameSupport; 2],
        p: GameProportions,
    ) {
        let hip = &bones[Hip.index()];
        let scale = (f32::from(p.leg_percent) - 100.0) / 100.0;
        let mut gain = 0.0;
        let mut valid_lengths = true;
        let legs: [Leg; 2] = std::array::from_fn(|i| {
            let [upper, lower] = LEGS[i].map(|bone| &bones[bone.index()]);
            let thigh = upper.tail - upper.head;
            let shin = lower.tail - lower.head;
            // Scale standing height, not the diagonal that includes the signed foot shift.
            let thigh_up = upper.rotation.rotate_vector(Vector::Y);
            let shin_up = lower.rotation.rotate_vector(Vector::Y);
            let a = -thigh_up.dot(thigh);
            let b = -shin_up.dot(shin);
            let shift = p.knee_shift.0;
            valid_lengths &= a * (1.0 + scale) > shift && b * (1.0 + scale) > -shift;
            gain += (a + b) * scale * 0.5;
            let thigh = thigh - thigh_up.scale(a * scale);
            let shin = shin - shin_up.scale(b * scale);
            let effective_shift = shift * (1.0 - fold_weight(thigh, shin));
            let socket = upper.head - hip.tail;
            Leg {
                socket: socket + lateral_change(hip, socket, p.hip_percent),
                pre_shift_reach: thigh + shin,
                kneecap: upper.rotation.rotate_vector(Vector::new(0.0, 0.0, -1.0)),
                thigh: thigh + thigh_up.scale(effective_shift),
                shin: shin - shin_up.scale(effective_shift),
                knee: upper.tail,
                ankle: lower.tail,
                support: support[i],
            }
        });
        let torso =
            [UpperChest, LowerChest, UpperWaist, LowerWaist].map(|bone| &bones[bone.index()]);
        let chest = torso[0].length.0 + torso[1].length.0;
        let waist = torso[2].length.0 + torso[3].length.0;
        let ratio = 1.0 - gain / (chest + waist);
        let chest_ratio = ratio + p.chest_shift.0 / chest;
        let waist_ratio = ratio - p.chest_shift.0 / waist;
        if !(valid_lengths && chest > 0.0 && waist > 0.0 && chest_ratio > 0.0 && waist_ratio > 0.0)
        {
            self.limbs[2..].fill(Err(ArmReachError::Ambiguous));
            return;
        }
        let mut spans: [Span; 4] = std::array::from_fn(|i| {
            let factor = if i < 2 { chest_ratio } else { waist_ratio };
            (torso[i].tail - torso[i].head).scale(factor)
        });
        // Dividing by projected length amplifies corrections nearly parallel to the spine.
        let torso_length = (chest + waist - gain).max(0.01);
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
            spine[5] = spine[4] + (hip.tail - hip.head);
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
        self.points[5] = redirected(self.points[5], spine[0], spine[1]);
        let mut chains: [[Position; 3]; 2] = std::array::from_fn(|i| {
            let upper = self.points[3 + i];
            let [socket, knee, ankle] = placements[i].joints;
            [
                upper.head.lerp(socket, t),
                upper.tail.lerp(knee, t),
                legs[i].ankle.lerp(ankle, t),
            ]
        });
        let hip_right = hip.rotation.rotate_vector(Vector::X);
        let phys_ksep = hip_right.dot(legs[1].knee - legs[0].knee);
        let game_ksep = hip_right.dot(chains[1][1] - chains[0][1]);
        // Keep the measured gap through contact, then release as the legs cross.
        let gap = 0.04;
        let deficit = phys_ksep.min(gap) - game_ksep;
        if deficit > 0.0 && phys_ksep > -gap {
            let correction = deficit * smoothstep(-gap, 0.0, phys_ksep);
            restore_knee_separation(&mut chains, &legs, hip_right, correction);
        }
        for (i, [socket, knee, ankle]) in chains.into_iter().enumerate() {
            let upper = self.points[3 + i];
            self.points[3 + i] = redirected(upper, socket, knee);
            self.limbs[2 + i] = Ok(Some([socket, knee, ankle]));
            let foot = &mut self.points[1 + i];
            foot.tail = ankle + (foot.tail - foot.head);
            foot.head = ankle;
        }
    }
}

fn restore_knee_separation(
    chains: &mut [[Position; 3]; 2],
    legs: &[Leg; 2],
    hip_right: Span,
    correction: f32,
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
        let free_need = need * (1.0 - eff_foot[side]);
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

fn abduct_free_leg(chain: &mut [Position; 3], outward: Span, delta: f32) -> f32 {
    if delta <= 0.0 {
        return 0.0;
    }
    let thigh = chain[1] - chain[0];
    let len = thigh.length();
    if len < 1e-6 {
        return 0.0;
    }
    let shin = chain[2] - chain[1];
    let cur_out = thigh.dot(outward);
    let target_out = (cur_out + delta).min(0.99 * len);
    let achieved = target_out - cur_out;
    if achieved <= 1e-7 {
        return 0.0;
    }
    let perp = thigh - outward.scale(cur_out);
    let perp_len = perp.length();
    if perp_len < 1e-6 {
        return 0.0;
    }
    let new_perp_len = (len * len - target_out * target_out).max(0.0).sqrt();
    let new_knee = chain[0] + outward.scale(target_out) + perp.scale(new_perp_len / perp_len);
    chain[1] = new_knee;
    chain[2] = new_knee + shin;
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
        let thigh_dir = self.thigh.normalize_or_zero();
        let seated_hug =
            fold_weight(self.thigh, self.shin) * smoothstep(-0.08, 0.15, thigh_dir.0[1]);
        self.support.foot * (1.0 - seated_hug)
    }

    fn place(&self, pelvis: Position, pair: Span) -> Placement {
        let root = pelvis + self.socket;
        let knee = self.support.knee;
        let foot = self.effective_foot();
        let mut thigh = self.thigh;
        let mut shin = self.shin;
        let target = (self.pre_shift_reach + pair).lerp(self.ankle - root, foot);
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
        let knee_error = knee_target - thigh;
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
        let ref_reach = if self.pre_shift_reach.length_sq() > 1e-12 {
            self.pre_shift_reach
        } else {
            self.thigh + self.shin
        };
        let chord = (self.thigh + self.shin).length();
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
                // A tiny ankle correction must not replace the measured pole. Opposite
                // poles would cancel halfway and flip the knee across the chord.
                let adjustment = (target - self.thigh - self.shin).length();
                let weight = straight_pole
                    * smoothstep(0.0, 0.5 * radial.length(), adjustment)
                    * smoothstep(-1.0, 0.0, swung_bend.dot(sagittal_bend));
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
