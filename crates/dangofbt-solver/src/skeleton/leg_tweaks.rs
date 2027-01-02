use std::time::Duration;

use dangofbt_domain::{
    BONE_COUNT, Bone, BoneSpace, BoneState, GameSupport, MonoTime, Point, PoseTime, Vector,
};

use super::colliders::{
    BoneCollider, FloorContact, SUPPORT_COUNT, joint_slot, knee_radius, sphere_contact,
    visit_supports,
};
use super::input::InputSample;
use super::kinematics::{ANKLE_TOLERANCE, Geometry};
use super::{
    Displacement, LEGS, LocalRotation, Orientation, Position, SPINE, SkeletonOptions, Targets,
    fade, remap,
};

const MASSES: [(Bone, f32); 14] = {
    use Bone::*;
    [
        (Head, 0.0827),
        (LeftUpperArm, 0.0263),
        (RightUpperArm, 0.0263),
        (LeftLowerArm, 0.0224),
        (RightLowerArm, 0.0224),
        (UpperChest, 0.0935),
        (LowerChest, 0.0935),
        (UpperWaist, 0.0660),
        (LowerWaist, 0.0660),
        (Hip, 0.1525),
        (LeftUpperLeg, 0.1122),
        (RightUpperLeg, 0.1122),
        (LeftLowerLeg, 0.0620),
        (RightLowerLeg, 0.0620),
    ]
};

fn center_of_mass(bones: &[BoneState; BONE_COUNT]) -> Position {
    MASSES.iter().fold(Point::ORIGIN, |sum, &(part, mass)| {
        let bone = &bones[part.index()];
        sum + (bone.head.lerp(bone.tail, 0.5) - Point::ORIGIN).scale(mass)
    })
}

const SUPPORT_ENTER_M: f32 = 0.030;
const SUPPORT_EXIT_M: f32 = 0.043;
const SUPPORT_LOAD_S: f32 = 0.08;
const SUPPORT_MAX_GAP_S: f32 = 0.10;
const SLIP_MEMORY_S: f32 = 0.12;
const SLIP_HALF_WEIGHT_M: f32 = 0.004;
const SLIP_RELEASE_M: f32 = 0.012;
const SLIP_SETTLE_MPS: f32 = 0.06;
const SLIP_SETTLE_S: f32 = 0.06;

#[derive(Debug, Clone, Copy, bincode::Encode, bincode::Decode)]
struct Support {
    part: Bone,
    weight: f32,
    residual: Displacement,
    measured: bool,
    local_contact: Vector<BoneSpace>,
    world_anchor: Position,
    age: f32,
    slip: Displacement,
    rearm_in_s: f32,
}

#[derive(Clone, Copy)]
struct Motion {
    delta: Displacement,
    weight: f32,
}

impl Support {
    fn new(part: Bone, contact: FloorContact, measured: bool) -> Self {
        Self {
            part,
            weight: 0.0,
            residual: Vector::ZERO,
            measured,
            local_contact: contact.local_contact,
            world_anchor: contact.world_contact,
            age: 0.0,
            slip: Vector::ZERO,
            rearm_in_s: 0.0,
        }
    }

    fn observe(
        slot: &mut Option<Self>,
        part: Bone,
        contact: FloorContact,
        height: f32,
        input: &InputSample,
        bone: &BoneState,
        dt: f32,
    ) -> Option<Motion> {
        let measured = input.rotation_active;
        let previous = slot.take().filter(|s| s.measured == measured);
        let acceleration_sq = input.acceleration.length_sq();
        let clearance = if previous.is_some() {
            SUPPORT_EXIT_M
        } else {
            SUPPORT_ENTER_M
        };
        if height > clearance || input.acceleration.0[1] >= 7.8 || acceleration_sq >= 81.0 {
            return None;
        }

        let current = slot.insert(Self::new(part, contact, measured));
        let seed = Motion {
            delta: Vector::ZERO,
            weight: 0.0,
        };
        let Some(old) = previous else {
            return Some(seed);
        };

        // Follow the old material point through a roll, not the moving minimum of the surface.
        let moved = bone.head + bone.rotation.rotate_vector(old.local_contact);
        let delta = (old.world_anchor - moved).project_xz();
        if old.rearm_in_s > 0.0 {
            current.rearm_in_s = old.rearm_in_s;
            return Some(Motion { delta, weight: 0.0 });
        }
        if dt <= 0.0 || delta.length_sq() > (0.03 + 5.0 * dt).powi(2) {
            return Some(seed);
        }

        current.age = (old.age + dt).min(SUPPORT_LOAD_S);
        current.slip = old.slip.scale(1.0 - dt / SLIP_MEMORY_S);
        let reliability =
            if measured { 1.0 } else { 0.35 } * if input.acceleration_active { 1.0 } else { 0.75 };
        let load = remap(height, 0.0, SUPPORT_EXIT_M, 1.0, 0.05)
            * remap(current.age, 0.0, SUPPORT_LOAD_S, 0.2, 1.0);
        let activity = acceleration_sq / 9.0
            + bone.angular_velocity.length_sq() / 25.0
            + bone.linear_velocity.length_sq()
            + delta.length_sq() / (0.22 * dt).powi(2);
        let weight = reliability * load
            / ((1.0 + activity) * (1.0 + current.slip.length_sq() / SLIP_HALF_WEIGHT_M.powi(2)));
        Some(Motion { delta, weight })
    }

    fn advance(&mut self, motion: Motion, travel: Displacement, dt: f32) {
        self.world_anchor = self.world_anchor + travel;
        let residual = motion.delta - travel.project_xz();
        self.weight = motion.weight;
        self.residual = residual;
        if self.rearm_in_s > 0.0 {
            self.rearm_in_s = if residual.length_sq() <= (SLIP_SETTLE_MPS * dt).powi(2) {
                (self.rearm_in_s - dt).max(0.0)
            } else {
                SLIP_SETTLE_S
            };
        } else if motion.weight > 0.0 {
            // A single bad sample must not release a support.
            let limit = 0.5 * SLIP_RELEASE_M;
            self.slip = self.slip
                + if residual.length_sq() > limit * limit {
                    residual.normalize_or_zero().scale(limit)
                } else {
                    residual
                };
            if self.slip.length_sq() >= SLIP_RELEASE_M.powi(2) {
                self.rearm_in_s = SLIP_SETTLE_S;
            }
        }
    }
}

fn horizontal_travel(motions: &[Option<Motion>], dt: f32) -> Displacement {
    let mean = |center: Option<Displacement>| {
        let mut sum = Vector::ZERO;
        let mut total = 0.0;
        for motion in motions.iter().flatten().filter(|m| m.weight > 0.0) {
            let weight = match center {
                None => motion.weight,
                Some(center) => {
                    let residual = (motion.delta - center).length_sq();
                    motion.weight / (1.0 + residual / (0.10 * dt).powi(2))
                }
            };
            sum = sum + motion.delta.scale(weight);
            total += weight;
        }
        if total > 0.0 {
            sum.scale(total.recip())
        } else {
            Vector::ZERO
        }
    };
    // One robust reweighting rejects inconsistent motion without clipping a common stride.
    mean(Some(mean(None)))
}

#[derive(Debug, Default, Clone, Copy, bincode::Encode, bincode::Decode)]
pub(super) struct KneeContact {
    loaded: f32,
    grounded: bool,
    initialized: bool,
}

#[derive(Debug, Clone, bincode::Encode, bincode::Decode)]
pub(super) struct Localizer {
    pub(super) root: Option<Position>,
    supports: [Option<Support>; SUPPORT_COUNT],
    velocity: Displacement,
    sitting_since: Option<MonoTime>,
    hip_target: Option<Position>,
}

impl Default for Localizer {
    fn default() -> Self {
        Self {
            root: None,
            supports: [None; SUPPORT_COUNT],
            velocity: Vector::ZERO,
            sitting_since: None,
            hip_target: None,
        }
    }
}

impl Localizer {
    // Only a positional head leaves these joint slots free of mocap root constraints.
    pub(super) fn clear_raised_knees(&mut self) {
        if self.root.is_none() {
            self.supports[joint_slot(0)] = None;
            self.supports[joint_slot(1)] = None;
        }
    }

    pub(super) fn raised_knees(&self) -> Option<(f32, f32)> {
        if self.root.is_some() {
            return None;
        }
        let left = self.supports[joint_slot(0)].as_ref()?;
        let right = self.supports[joint_slot(1)].as_ref()?;
        let height = (left.world_anchor.0[1] + right.world_anchor.0[1]) * 0.5;
        (left.weight > 0.0).then_some((height, left.weight))
    }
}

fn contact_weight(height: f32, velocity: Displacement) -> f32 {
    fade(height, 0.010, SUPPORT_EXIT_M)
        * fade(velocity.project_xz().length(), 0.5 * SLIDE_SPEED, 0.15)
}

impl super::SkeletonSolver {
    pub(super) fn update_raised_knees(&mut self, inputs: &[InputSample; BONE_COUNT], dt: f32) {
        const SETTLE_S: f32 = 0.16;
        let bones = &self.published;
        if dt > SUPPORT_MAX_GAP_S
            || LEGS.iter().any(|[thigh, shin, _]| {
                !inputs[thigh.index()].rotation_active || !inputs[shin.index()].rotation_active
            })
        {
            if self.localizer.raised_knees().is_some() {
                self.knee_contacts = [KneeContact::default(); 2];
            }
            self.localizer.clear_raised_knees();
            return;
        }

        let ids = [joint_slot(0), joint_slot(1)];
        let slots = &mut self.localizer.supports;
        if slots[ids[0]].is_none()
            && LEGS.iter().any(|[_, shin, _]| {
                let lower = &bones[shin.index()];
                (lower.tail - lower.head).0[1] < -0.15 * lower.length.0
            })
        {
            return;
        }
        let hip = &bones[Bone::Hip.index()];
        let right = hip
            .rotation
            .rotate_vector(Vector::X)
            .project_xz()
            .normalize_or_zero();
        let back = right.cross(Vector::Y);
        let upright = (bones[Bone::UpperChest.index()].head - hip.head)
            .normalize_or_zero()
            .0[1];
        let ankles = LEGS.map(|[_, shin, _]| bones[shin.index()].tail);
        let mut kneeling = upright > 0.65 && (ankles[1] - ankles[0]).dot(right) > 0.0;
        let mut high = upright > 0.80;
        let contacts = LEGS.map(|[thigh, shin, _]| {
            let upper = &bones[thigh.index()];
            let lower = &bones[shin.index()];
            let down = (upper.head - upper.tail).0[1] / upper.length.0;
            let rear = (lower.tail - lower.head).dot(back) / lower.length.0;
            let rise = (lower.tail - lower.head).0[1] / lower.length.0;
            high &= down > 0.90 && rear > 0.65 && (-0.15..0.45).contains(&rise);
            kneeling &= down > 0.20 && rear > 0.40 && (-0.25..0.55).contains(&rise);
            let geo = &self.geometry[thigh.index()];
            let BoneCollider::Capsule { radius } = geo.collider else {
                unreachable!()
            };
            sphere_contact(
                upper,
                upper.tail,
                geo.tail,
                knee_radius(radius, upper, lower),
            )
        });
        let [left, right] = contacts.map(|c| c.min_y);
        let spread = (left - right).abs();
        kneeling &= left.min(right) - self.floor > 0.10 && spread < 0.065;
        high &= kneeling && spread < 0.032;

        if let [Some(a), Some(b)] = ids.map(|id| slots[id].as_ref()) {
            let dy = [left - a.world_anchor.0[1], right - b.world_anchor.0[1]];
            let loaded = a.age >= SETTLE_S;
            let stable = high
                && dy.iter().all(|d| d.abs() < 0.012)
                && contacts[0].world_contact.distance(a.world_anchor) < 0.035
                && contacts[1].world_contact.distance(b.world_anchor) < 0.035;
            if loaded || stable {
                // Keep the unloaded surface fixed as the user sits back onto their heels.
                // Require a wider average rise once loaded so minor knee jitter does not flicker bearing.
                let higher_threshold = if a.weight >= 0.5 { 0.050 } else { 0.030 };
                let higher = high && dy[0] + dy[1] > higher_threshold;
                let bearing = kneeling && !higher && dy.iter().all(|d| (-0.14..0.045).contains(d));
                let age = (a.age + dt).min(SETTLE_S);
                let weight = if age < SETTLE_S {
                    0.0
                } else if bearing {
                    (a.weight + dt / SUPPORT_LOAD_S).min(1.0)
                } else {
                    (a.weight - (dt / SUPPORT_LOAD_S).min(0.5)).max(0.0)
                };
                if !loaded || weight > 0.0 {
                    for (id, contact) in ids.into_iter().zip(contacts) {
                        if let Some(support) = &mut slots[id] {
                            if !loaded && age >= SETTLE_S {
                                support.world_anchor =
                                    support.world_anchor.lerp(contact.world_contact, 0.5);
                            }
                            support.age = age;
                            support.weight = weight;
                        }
                    }
                    return;
                }
            }
        }
        for (side, id) in ids.into_iter().enumerate() {
            slots[id] = high.then(|| Support::new(LEGS[side][0], contacts[side], true));
        }
    }

    fn foot_contact(&self, foot: Bone) -> (f32, f32) {
        let geo = &self.geometry[foot.index()];
        let state = &self.published[foot.index()];
        let sole = geo.collider.lowest_contact(state, geo.tail);
        // Published velocities are at bone tails. A pivot can move the ankle
        // and toes in opposite directions while the sole stays planted.
        let at_point = |point: Position| {
            let velocity = state.linear_velocity + state.angular_velocity.cross(point - state.tail);
            contact_weight(point.0[1] - self.floor, velocity)
        };
        let mut clearance = sole.min_y - self.floor;
        let mut plant = at_point(sole.world_contact);
        if plant < 1.0 && state.angular_velocity.length_sq() > 0.0 {
            let heel = state.head + state.rotation.rotate_vector(Vector::Y.scale(geo.tail.0[1]));
            plant = plant.max(at_point(heel)).max(at_point(state.tail));
        }
        for &toe in foot.children() {
            if plant >= 1.0 {
                break;
            }
            let active = self.frozen_body.as_ref().map_or_else(
                || self.inputs[toe.index()].is_active().0,
                |body| body[toe.index() - super::PAUSED_BODY_START].rotation_active,
            );
            if active {
                let tip = &self.published[toe.index()];
                let height = tip.tail.0[1] - self.floor;
                clearance = clearance.min(height);
                plant = plant.max(contact_weight(height, tip.linear_velocity));
            }
        }
        (plant, clearance)
    }

    fn foot_height_contact(&self, foot: Bone) -> (f32, f32) {
        let geo = &self.geometry[foot.index()];
        let state = &self.published[foot.index()];
        let sole = geo.collider.lowest_contact(state, geo.tail);
        let mut clearance = sole.min_y - self.floor;
        let mut plant = fade(sole.world_contact.0[1] - self.floor, 0.010, SUPPORT_EXIT_M);
        if plant < 1.0 && state.angular_velocity.length_sq() > 0.0 {
            let heel = state.head + state.rotation.rotate_vector(Vector::Y.scale(geo.tail.0[1]));
            plant = plant
                .max(fade(heel.0[1] - self.floor, 0.010, SUPPORT_EXIT_M))
                .max(fade(state.tail.0[1] - self.floor, 0.010, SUPPORT_EXIT_M));
        }
        for &toe in foot.children() {
            if plant >= 1.0 {
                break;
            }
            let active = self.frozen_body.as_ref().map_or_else(
                || self.inputs[toe.index()].is_active().0,
                |body| body[toe.index() - super::PAUSED_BODY_START].rotation_active,
            );
            if active {
                let tip = &self.published[toe.index()];
                let height = tip.tail.0[1] - self.floor;
                clearance = clearance.min(height);
                plant = plant.max(fade(height, 0.010, SUPPORT_EXIT_M));
            }
        }
        (plant, clearance)
    }

    fn tracks_contact(&self, side: usize) -> bool {
        !self.leg_tweaks_suppressed && !self.paused && self.skating.0[side].motion_origin.is_some()
    }

    pub(super) fn release_skating_locks(&mut self, at: MonoTime, dt: f32, targets: &Targets) {
        for (side, [_, shin, foot]) in LEGS.into_iter().enumerate() {
            let skate = &mut self.skating.0[side];
            skate.clear_lock();
            if !self.leg_tweaks_suppressed && !self.paused && dt > 0.0 {
                let geo = &self.geometry[foot.index()];
                let state = &self.published[foot.index()];
                let sole = geo.collider.lowest_contact(state, geo.tail);
                let ankle = targets[shin.index()].unwrap_or(self.published[shin.index()].tail);
                skate.observe_motion(at, ankle, state.rotation, sole.local_contact);
            }
        }
    }

    pub(super) fn update_foot_contacts(&mut self, dt: f32) {
        if self.leg_tweaks_suppressed || self.paused || dt <= 0.0 {
            return;
        }
        for (side, [_, _, foot]) in LEGS.into_iter().enumerate() {
            let state = &self.published[foot.index()];
            let (mut plant, clearance) = self.foot_height_contact(foot);
            let skate = &mut self.skating.0[side];
            if plant > 0.0 && skate.locked.is_none() {
                let speed =
                    skate.velocity().length() - state.angular_velocity.length() * state.length.0;
                plant *= fade(speed, SLIDE_SPEED, 0.15);
            }
            let change = (1.0 - plant) - skate.unloaded;
            skate.unloaded += change.clamp(-dt / SUPPORT_LOAD_S, dt / SUPPORT_LOAD_S);
            // A lifted foot must follow the swing immediately, even just after a reset.
            skate.unloaded = skate.unloaded.max(fade(clearance, SUPPORT_EXIT_M, 0.010));
        }
    }

    pub(super) fn update_knee_contacts(&mut self, dt: f32) {
        if self.paused {
            return;
        }
        if self.leg_tweaks_suppressed || dt <= 0.0 || dt > SUPPORT_MAX_GAP_S {
            self.knee_contacts = [KneeContact::default(); 2];
            return;
        }
        let bones = &self.published;
        let chest_height = bones[Bone::UpperChest.index()].head.0[1] - self.floor;
        let upright = fade(chest_height / self.eye_height, 0.25, 0.13);
        let raised_surface = self.localizer.raised_knees();
        for (side, [thigh, shin, _]) in LEGS.into_iter().enumerate() {
            if self.options.use_tracker_positions
                && (self.inputs[thigh.index()].position().is_some()
                    || self.inputs[shin.index()].position().is_some()
                    || self.inputs[LEGS[side][2].index()].position().is_some())
            {
                self.knee_contacts[side] = KneeContact::default();
                continue;
            }
            let upper = &bones[thigh.index()];
            let lower = &bones[shin.index()];
            let thigh_dir = (upper.tail - upper.head).normalize_or_zero();
            let shin_dir = (lower.tail - lower.head).normalize_or_zero();
            let BoneCollider::Capsule { radius } = self.geometry[thigh.index()].collider else {
                unreachable!()
            };
            let knee_height = upper.tail.0[1] - self.floor - knee_radius(radius, upper, lower);
            let raised = raised_surface.map_or(0.0, |(height, load)| {
                let gap = knee_height + self.floor - height;
                load * fade(gap, 0.020, 0.060) * fade(-gap, 0.10, 0.14)
            });
            let contact = &mut self.knee_contacts[side];
            if knee_height <= 0.020 {
                contact.grounded = true;
            } else if knee_height > SUPPORT_EXIT_M {
                contact.grounded = false;
            }
            let floor_load = if contact.grounded {
                fade(knee_height, 0.015, SUPPORT_EXIT_M)
            } else {
                fade(knee_height, 0.010, 0.025)
            };
            let bent = fade(thigh_dir.dot(shin_dir), 0.4, 0.9);
            let target = upright * bent * floor_load.max(raised);
            if !contact.initialized {
                contact.loaded = target;
                contact.initialized = true;
            } else {
                let change = target - contact.loaded;
                let unload_s = if target == 0.0
                    && raised == 0.0
                    && (knee_height > 0.055 || thigh_dir.dot(shin_dir) > 0.85)
                {
                    0.020
                } else {
                    0.100
                };
                let step = if change >= 0.0 {
                    change.min(dt / SUPPORT_LOAD_S)
                } else {
                    change.max(-dt / unload_s)
                };
                contact.loaded = (contact.loaded + step).clamp(0.0, 1.0);
            }
        }
    }

    /// Left and right load-bearing contacts in the published pose, including inferred limbs.
    #[must_use]
    pub fn game_support(&self) -> [GameSupport; 2] {
        let bones = &self.published;
        let chest_height = bones[Bone::UpperChest.index()].head.0[1] - self.floor;
        let upright = fade(chest_height / self.eye_height, 0.25, 0.13);
        std::array::from_fn(|side| {
            let [thigh, shin, foot] = LEGS[side];
            let upper = &bones[thigh.index()];
            let lower = &bones[shin.index()];
            let thigh_dir = (upper.tail - upper.head).normalize_or_zero();
            let shin_dir = (lower.tail - lower.head).normalize_or_zero();
            let BoneCollider::Capsule { radius } = self.geometry[thigh.index()].collider else {
                unreachable!()
            };
            let knee_height = upper.tail.0[1] - self.floor - knee_radius(radius, upper, lower);
            // The game knee follows the physical knee even as it slides along the floor.
            let raised = self.localizer.raised_knees().map_or(0.0, |(height, load)| {
                let gap = knee_height + self.floor - height;
                load * fade(gap, 0.020, 0.060) * fade(-gap, 0.10, 0.14)
            });
            let knee = if !self.leg_tweaks_suppressed && self.knee_contacts[side].initialized {
                self.knee_contacts[side].loaded
            } else {
                upright
                    * fade(thigh_dir.dot(shin_dir), 0.4, 0.9)
                    * fade(knee_height, 0.010, SUPPORT_EXIT_M).max(raised)
            };

            let mut plant = if self.tracks_contact(side) {
                1.0 - self.skating.0[side].unloaded
            } else {
                self.foot_contact(foot).0
            };
            if plant > 0.0
                && self.localizer.root.is_some()
                && let Some(contact) = self
                    .localizer
                    .supports
                    .iter()
                    .flatten()
                    .find(|s| s.part == foot)
            {
                plant *= fade(contact.slip.length(), SLIP_HALF_WEIGHT_M, SLIP_RELEASE_M)
                    * fade(contact.rearm_in_s, 0.0, SLIP_SETTLE_S);
            }
            let descent = -thigh_dir.0[1].min(shin_dir.0[1]);
            let seated_hug = super::kinematics::seated_hug_weight(upper, lower);
            GameSupport {
                foot: upright
                    * fade(descent, 0.55, 0.2)
                    * (1.0 - seated_hug)
                    * (1.0 - super::kinematics::heel_lift_weight(upper, lower))
                    * plant,
                knee,
            }
        })
    }

    pub fn recording_diagnostics(&self) -> String {
        use std::fmt::Write;

        let mut text = format!(
            "Root XYZ (m) {:.4?}  floor {:.4} m ({:?})\n",
            self.published[Bone::Head.index()].head.0,
            self.floor,
            self.floor_source
        );
        let opts = &self.options;
        writeln!(
            text,
            "Mocap {} · tracker positions {} · constraints {}",
            opts.mocap_mode, opts.use_tracker_positions, opts.enforce_constraints
        )
        .unwrap();
        writeln!(
            text,
            "Filter: smoothing {:.3} · adaptive {} · prediction {:.3}",
            opts.smoothing_strength, opts.adaptive_smoothing, opts.prediction_strength
        )
        .unwrap();
        writeln!(
            text,
            "Floor clip {} · skating {} ({:.3}) · foot plant {} · toe snap {}",
            opts.floor_clip,
            opts.skating_correction,
            opts.skating_strength,
            opts.foot_plant,
            opts.toe_snap
        )
        .unwrap();
        for (id, slot) in self.localizer.supports.iter().enumerate() {
            let Some(s) = slot else { continue };
            let state = if s.rearm_in_s > 0.0 {
                "released"
            } else if s.age < SUPPORT_LOAD_S {
                "loading"
            } else {
                "loaded"
            };
            writeln!(text, "#{id} {:?} {state} {}  weight {:.3}  residual {:.2} mm  slip {:.2} mm  rearm {:.0} ms",
                s.part, if s.measured { "measured" } else { "inferred" }, s.weight,
                s.residual.length() * 1000.0, s.slip.length() * 1000.0, s.rearm_in_s * 1000.0).unwrap();
        }
        for ([_, _, foot], contact) in LEGS.into_iter().zip(&self.skating.0) {
            writeln!(
                text,
                "{foot:?} locked={} supporting={} sliding={} offset={:.2} mm",
                contact.locked.is_some(),
                contact.locked.as_ref().is_some_and(|lock| lock.supporting),
                contact.sliding,
                contact.offset.length() * 1000.0
            )
            .unwrap();
        }
        for (bone, input) in Bone::ALL.into_iter().zip(&self.inputs) {
            if let Some(q) = input.active_rotation() {
                writeln!(text, "{bone:?} calibrated XYZW {:.5?}", q.xyzw()).unwrap();
            }
        }
        for (hand, input) in [Bone::LeftHand, Bone::RightHand]
            .into_iter()
            .zip(&self.hand_imu_inputs)
        {
            if let Some(q) = input.active_rotation() {
                writeln!(text, "{hand:?} IMU calibrated XYZW {:.5?}", q.xyzw()).unwrap();
            }
        }
        text
    }
}

impl Localizer {
    pub(super) fn travel(
        &mut self,
        at: PoseTime,
        dt: f32,
        floor: f32,
        geometry: &[Geometry; BONE_COUNT],
        inputs: &[InputSample; BONE_COUNT],
        bones: &[BoneState; BONE_COUNT],
    ) -> Displacement {
        let dt = if dt > SUPPORT_MAX_GAP_S {
            self.supports.fill(None);
            self.velocity = Vector::ZERO;
            self.sitting_since = None;
            self.hip_target = None;
            0.0
        } else {
            dt
        };
        let mut lowest = f32::INFINITY;
        let mut motions = [None; SUPPORT_COUNT];
        visit_supports(geometry, inputs, bones, |id, part, contact| {
            let height = contact.min_y - floor;
            lowest = lowest.min(height);
            let i = part.index();
            motions[id] = Support::observe(
                &mut self.supports[id],
                part,
                contact,
                height,
                &inputs[i],
                &bones[i],
                dt,
            );
        });
        let acceleration_h = MASSES.iter().fold(Vector::ZERO, |sum, &(part, mass)| {
            sum + inputs[part.index()].acceleration.project_xz().scale(mass)
        });
        let (acceleration_y, count) = SPINE
            .iter()
            .filter_map(|&part| {
                let input = inputs[part.index()];
                input.acceleration_active.then_some(input.acceleration.0[1])
            })
            .fold((0.0, 0_u8), |(sum, count), y| (sum + y, count + 1));
        let acceleration =
            acceleration_h + Vector::Y.scale(acceleration_y / f32::from(count.max(1)));
        let torso_up = (bones[Bone::UpperChest.index()].head - bones[Bone::Hip.index()].tail)
            .normalize_or_zero()
            .0[1];
        let sitting = torso_up > 0.5
            && LEGS.into_iter().all(|[thigh, _, _]| {
                let bone = &bones[thigh.index()];
                (bone.tail - bone.head).normalize_or_zero().0[1] > -0.4
            });
        let seated = if sitting {
            let since = *self.sitting_since.get_or_insert(at.0);
            at.0.checked_since(since) >= Some(Duration::from_millis(800))
        } else {
            self.sitting_since = None;
            false
        };
        let use_floor = !seated
            && (sitting || (acceleration.0[1] < 8.0 && motions.iter().any(Option::is_some)));
        let use_velocity = !seated && !use_floor;
        let current_hip = bones[Bone::Hip.index()].tail;
        let travel = if seated {
            let target = self.hip_target.get_or_insert(current_hip);
            target.0[1] -= lowest.min(0.0);
            *target - current_hip
        } else {
            self.hip_target = Some(current_hip);
            let height = lowest;
            if use_floor {
                let horizontal = horizontal_travel(&motions, dt);
                let vertical = if height > 0.0 {
                    (-1.5 * dt).max(-height)
                } else {
                    (2.75 * dt).min(-height)
                };
                horizontal + Vector::Y.scale(vertical * (height.abs() * 15.0).max(0.6))
            } else {
                let vertical = if height > 0.0 {
                    (-1.95 * dt).max(-height)
                } else {
                    -height
                };
                self.velocity.scale(dt)
                    + acceleration.scale(0.5 * dt * dt)
                    + Vector::Y.scale(vertical)
            }
        };
        for (slot, motion) in self.supports.iter_mut().zip(motions) {
            if use_floor && let (Some(support), Some(motion)) = (slot.as_mut(), motion) {
                support.advance(motion, travel, dt);
            } else {
                *slot = None;
            }
        }
        if !use_velocity {
            self.velocity = MASSES.iter().fold(Vector::ZERO, |sum, &(part, mass)| {
                sum + bones[part.index()].linear_velocity.project_xz().scale(mass)
            });
            self.velocity.0[1] = SPINE
                .iter()
                .map(|p| bones[p.index()].linear_velocity.0[1])
                .sum::<f32>()
                / 7.0;
        }
        self.velocity = self.velocity.scale((-3.8 * dt).exp()) + acceleration.scale(dt);
        travel
    }
}

pub(super) fn foot_attitude(
    geometry: &[Geometry; BONE_COUNT],
    inputs: &[InputSample; BONE_COUNT],
    bones: &[BoneState; BONE_COUNT],
    floor: f32,
    shin: Bone,
    foot: Bone,
    options: &SkeletonOptions,
) -> Option<Orientation> {
    if inputs[foot.index()].rotation_active || !(options.foot_plant || options.toe_snap) {
        return None;
    }
    let (ankle, foot_state) = (&bones[shin.index()], &bones[foot.index()]);
    let sole_height = geometry[foot.index()]
        .collider
        .lowest_contact(foot_state, geometry[foot.index()].tail)
        .min_y
        - floor;
    let ankle_down = -(ankle.tail - ankle.head).normalize_or_zero().0[1].min(0.0);
    let shin_fwd: Displacement = ankle
        .rotation
        .euler_heading()
        .into_space::<dangofbt_domain::WorldSpace, dangofbt_domain::WorldSpace>()
        .rotate_vector(Vector::new(0.0, 0.0, -1.0));
    let knee_forward_m = (ankle.head - ankle.tail).dot(shin_fwd);
    let squat_lean = remap(knee_forward_m, 0.10, 0.22, 0.0, 1.0);
    let input = inputs[foot.index()].rotation;
    let mut rotation = input;
    if options.foot_plant {
        let plant_range = 0.10 + 0.10 * squat_lean;
        let t = (sole_height / plant_range).clamp(0.0, 1.0);
        let height_weight = 1.0 - t * t * (3.0 - 2.0 * t);
        // An extended leg can rest on its heel even with the torso upright.
        let face_up = -inputs[Bone::UpperChest.index()]
            .rotation
            .rotate_vector(Vector::Z)
            .0[1];
        let heel_support =
            remap(face_up, 0.55, 0.85, 0.0, 1.0).max(remap(-knee_forward_m, 0.10, 0.22, 0.0, 1.0));
        let support = 1.0 - heel_support * remap(ankle_down, 0.5, 0.75, 1.0, 0.0);
        let ratio =
            support * height_weight * remap(ankle_down, 0.12, 0.32, 0.0, 1.0).max(squat_lean);
        if ratio > 0.0 {
            rotation = rotation.slerp(rotation.euler_heading().into_space(), ratio);
        }
    }
    let length = foot_state.length.0;
    if options.toe_snap && length > 0.0 {
        let start = if options.foot_plant {
            0.04_f32.min(0.5 * length)
        } else {
            0.0
        };
        let floor_ratio = ((sole_height - start) / (length - start)).clamp(0.0, 1.0);
        let range_ratio = ((sole_height - length) / (1.64 * length)).clamp(0.0, 1.0);
        let ratio = (1.0 - squat_lean)
            * (1.0 - range_ratio)
            * floor_ratio
            * remap(ankle_down, 0.75, 0.94, 0.0, 1.0);
        if ratio > 0.0 {
            let pitch = LocalRotation::from_axis_angle(Vector::X, -0.50);
            let target: Orientation = (rotation.euler_heading() * pitch).into_space();
            rotation = rotation.slerp(target, ratio);
        }
    }
    (rotation != input).then_some(rotation)
}

pub(super) fn separate_feet(
    targets: &mut Targets,
    positional_locked: [bool; 2],
    geometry: &[Geometry; BONE_COUNT],
    bones: &[BoneState; BONE_COUNT],
) {
    if positional_locked[0] || positional_locked[1] {
        return;
    }
    let mut posture_weight = 1.0_f32;
    for [thigh, shin, _] in LEGS {
        let thigh_dir = (bones[thigh.index()].tail - bones[thigh.index()].head).normalize_or_zero();
        let shin_dir = (bones[shin.index()].tail - bones[shin.index()].head).normalize_or_zero();
        let heel = super::kinematics::heel_lift_weight(&bones[thigh.index()], &bones[shin.index()]);
        posture_weight = posture_weight
            .min(fade(thigh_dir.0[1], -0.62, -0.50))
            .min(fade(shin_dir.0[1], -0.62, -0.50))
            .min(1.0 - heel);
        if posture_weight <= 0.0 {
            return;
        }
    }
    let hip_right = bones[Bone::Hip.index()]
        .rotation
        .rotate_vector(Vector::X)
        .project_xz()
        .normalize_or_zero();
    if hip_right.length_sq() < 1e-4 {
        return;
    }
    let hip_fwd = Vector::Y.cross(hip_right).normalize_or_zero();
    let left_shin = Bone::LeftLowerLeg.index();
    let right_shin = Bone::RightLowerLeg.index();
    let left_ankle = targets[left_shin].unwrap_or(bones[left_shin].tail);
    let right_ankle = targets[right_shin].unwrap_or(bones[right_shin].tail);
    let dy_weight = fade((left_ankle.0[1] - right_ankle.0[1]).abs(), 0.09, 0.13);
    let fwd_weight = fade((right_ankle - left_ankle).dot(hip_fwd).abs(), 0.11, 0.15);
    let envelope = posture_weight * dy_weight * fwd_weight;
    if envelope <= 0.0 {
        return;
    }

    let (foot_half_x, center_z) = match geometry[Bone::LeftFoot.index()].collider {
        BoneCollider::FootObb {
            center_local,
            half_extents,
        } => (half_extents.0[0], center_local.0[2]),
        _ => (0.043, -0.04),
    };
    let hip_spacing = bones[Bone::RightUpperLeg.index()]
        .head
        .distance(bones[Bone::LeftUpperLeg.index()].head);
    let min_sep = (2.0 * foot_half_x).min(hip_spacing.max(0.04));

    let ankle_sep = (right_ankle - left_ankle).dot(hip_right);
    let mid_local = Vector::new(0.0, 0.0, center_z);
    let mid_left = left_ankle
        + bones[Bone::LeftFoot.index()]
            .rotation
            .rotate_vector(mid_local);
    let mid_right = right_ankle
        + bones[Bone::RightFoot.index()]
            .rotation
            .rotate_vector(mid_local);
    let mid_sep = (mid_right - mid_left).dot(hip_right);
    let sep = ankle_sep.min(mid_sep);
    if sep <= -0.05 || sep >= min_sep {
        return;
    }

    let sep_fade = remap(sep, -0.05, -0.01, 0.0, 1.0);
    let push = (0.5 * (min_sep - sep) * sep_fade * envelope).min(0.05);
    if push > 1e-4 {
        targets[left_shin] = Some(left_ankle + hip_right.scale(-push));
        targets[right_shin] = Some(right_ankle + hip_right.scale(push));
    }
}

pub(super) fn ease_deep_floor_lift(
    targets: &mut Targets,
    bones: &[BoneState; BONE_COUNT],
    floor: f32,
    last_poles: &[Option<Displacement>; 4],
) {
    let [left, right] = LEGS.map(|[_, shin, _]| bones[shin.index()].tail.0[1]);
    let depth = floor - left.max(right);
    if depth <= 0.25 {
        return;
    }

    // Pinning XZ would lift the ankles through the hips and reverse the knee poles.
    // Give each leg room for a right-angle bend without changing the floor height.
    let weight = fade(depth, 0.60, 0.25);
    let entry = fade(weight, 0.1, 0.0);
    for (side, [thigh, shin, _]) in LEGS.into_iter().enumerate() {
        let upper = &bones[thigh.index()];
        let lower = &bones[shin.index()];
        let Some(ankle) = targets[shin.index()].as_mut() else {
            continue;
        };
        let forward = upper
            .rotation
            .rotate_vector(Vector::new(0.0, 0.0, -1.0))
            .project_xz()
            .normalize_or_zero();
        let offset = *ankle - upper.head;
        let radius = (upper.length.0.powi(2) + lower.length.0.powi(2) - offset.0[1].powi(2))
            .max(0.0)
            .sqrt();
        *ankle = *ankle + (forward.scale(radius) - offset.project_xz()).scale(weight);
        let previous = last_poles[side].unwrap_or(forward);
        let pole = forward.scale(1.0 - weight) + Vector::Y.scale(weight);
        targets[thigh.index()] = Some(upper.head + previous.scale(1.0 - entry) + pole.scale(entry));
    }
}

pub(super) fn floor_clip(
    targets: &mut Targets,
    geometry: &[Geometry; BONE_COUNT],
    inputs: &[InputSample; BONE_COUNT],
    bones: &[BoneState; BONE_COUNT],
    floor: f32,
    tolerance: f32,
) -> bool {
    let mut lifted = false;
    for [_, shin, foot] in LEGS {
        let index = shin.index();
        let current_ankle = bones[index].tail;
        let target = targets[index].unwrap_or(current_ankle);
        let dy = target.0[1] - current_ankle.0[1];
        let foot_geo = &geometry[foot.index()];
        let foot_bone = &bones[foot.index()];
        let fc = foot_geo.collider.lowest_contact(foot_bone, foot_geo.tail);
        let foot_min_y = target.0[1] + foot_bone.rotation.rotate_vector(fc.local_contact).0[1];
        let mut lowest = target.0[1].min(foot_min_y);
        for &toe in foot.children() {
            if inputs[toe.index()].rotation_active {
                let toe_y =
                    targets[toe.index()].map_or(bones[toe.index()].tail.0[1] + dy, |p| p.0[1]);
                lowest = lowest.min(toe_y);
            }
        }
        if lowest < floor - tolerance {
            targets[index] = Some(target + Vector::Y.scale(floor - lowest));
            lifted = true;
        }
    }
    lifted
}

#[derive(Debug, Clone, Copy, bincode::Encode, bincode::Decode)]
struct LockedFootContact {
    local_contact: Vector<BoneSpace>,
    world_anchor: Position,
    reach: Displacement,
    torso: Displacement,
    supporting: bool,
}

#[derive(Debug, Clone, bincode::Encode, bincode::Decode)]
struct SkateContact {
    locked: Option<LockedFootContact>,
    locking_since: Option<(MonoTime, Position, Vector<BoneSpace>)>,
    unlocking_since: Option<MonoTime>,
    drift_since: Option<MonoTime>,
    release_started: Option<MonoTime>,
    drag_limit: f32,
    offset: Displacement,
    release_gain: f32,
    motion_origin: Option<(MonoTime, Position, Orientation)>,
    // Keep the X/0/Z layout of recorded planar velocities. Zero means fully loaded.
    velocity_x: f32,
    unloaded: f32,
    velocity_z: f32,
    sliding: bool,
}

impl Default for SkateContact {
    fn default() -> Self {
        Self {
            locked: None,
            locking_since: None,
            unlocking_since: None,
            drift_since: None,
            release_started: None,
            drag_limit: MAX_DRAG,
            offset: Vector::ZERO,
            release_gain: 1.0,
            motion_origin: None,
            velocity_x: 0.0,
            unloaded: 0.0,
            velocity_z: 0.0,
            sliding: false,
        }
    }
}

const ANKLE_MULTIPLIER: f32 = 1.25;
const ANGULAR_VEL_LOCK_THRESHOLD: f32 = 2.2;
const ANGULAR_VEL_FAST_RELEASE: f32 = 4.5;
const SOLE_LOCK_HEIGHT: f32 = 0.025;
const SOLE_UNLOCK_HEIGHT: f32 = 0.040;
const HOLD_RADIUS: f32 = 0.015;
const MAX_DRAG: f32 = 0.080;
const MOTION_WINDOW_S: f32 = 0.032;
const SLIDE_SPEED: f32 = 0.060;

impl SkateContact {
    fn clear_lock(&mut self) {
        self.locked = None;
        self.locking_since = None;
        self.unlocking_since = None;
        self.drift_since = None;
        self.release_started = None;
        self.drag_limit = MAX_DRAG;
        self.offset = Vector::ZERO;
        self.release_gain = 1.0;
        self.sliding = false;
    }

    fn velocity(&self) -> Displacement {
        Vector::new(self.velocity_x, 0.0, self.velocity_z)
    }

    fn observe_motion(
        &mut self,
        now: MonoTime,
        ankle: Position,
        rotation: Orientation,
        local: Vector<BoneSpace>,
    ) {
        let (start, origin, initial_rotation) =
            *self.motion_origin.get_or_insert((now, ankle, rotation));
        let span = elapsed(now, start);
        if span < MOTION_WINDOW_S {
            return;
        }

        // Compare the same sole point even when the lowest corner changes mid-stride.
        let travel = (ankle - origin)
            + (rotation.rotate_vector(local) - initial_rotation.rotate_vector(local));
        let velocity = travel.project_xz().scale(span.recip());
        let previous = self.velocity();
        self.sliding = previous.length_sq() > SLIDE_SPEED * SLIDE_SPEED
            && velocity.dot(previous.normalize_or_zero()) > SLIDE_SPEED;
        self.velocity_x = velocity.0[0];
        self.velocity_z = velocity.0[2];
        self.motion_origin = Some((now, ankle, rotation));
    }

    fn update_offset(
        &mut self,
        frame: &SkatingFrame,
        error: Displacement,
        weight_shift: bool,
        preserve_anchor: bool,
        drag_limit: f32,
        horiz_speed: f32,
    ) -> f32 {
        let now = frame.at.0;
        let dt = frame.dt;
        let strength = frame.strength;
        let Some(lock) = &mut self.locked else {
            if self.offset != Vector::ZERO {
                let length = self.offset.length();
                let elapsed_s = self
                    .release_started
                    .map_or(0.0, |started| elapsed(now, started));
                let duration_rate = remap(elapsed_s, 0.0, 0.20, 14.0, 22.0);
                let dist_mult = remap(length, 0.010, 0.100, 0.25, 1.0);
                let small_fade = remap(length, 0.0015, 0.004, 0.0, 1.0);
                let velocity_rate = if small_fade > 0.0 {
                    ((horiz_speed * 2.0 * dist_mult) / length.max(0.010)).min(40.0) * small_fade
                } else {
                    0.0
                };
                let base_rate = duration_rate + velocity_rate;
                let rate = if self.locking_since.is_some() {
                    base_rate.max(32.0)
                } else {
                    base_rate
                };
                self.offset = self.offset.scale((-rate * dt).exp());
                if self.offset.length_sq() < ANKLE_TOLERANCE * ANKLE_TOLERANCE {
                    self.offset = Vector::ZERO;
                    self.release_started = None;
                }
            }
            return 0.0;
        };
        self.release_started = None;
        let distance = error.length();
        let prev_offset = self.offset;
        self.offset = error;
        if weight_shift {
            self.drift_since = None;
            if distance > drag_limit {
                self.offset = error.scale(drag_limit / distance);
                if !preserve_anchor {
                    lock.world_anchor = lock.world_anchor + (self.offset - error);
                } else {
                    let anchor_limit = 2.0 * drag_limit;
                    if distance > anchor_limit {
                        let clamped = error.scale(anchor_limit / distance);
                        lock.world_anchor = lock.world_anchor + (clamped - error);
                    }
                }
            }
            return distance;
        }
        // Once a previous drift has settled near zero, any outward jitter or new sway
        // re-arms the hold radius without snapping the residual offset.
        if let Some(started) = self.drift_since
            && elapsed(now, started) >= 0.040
            && distance <= 0.004
            && distance > prev_offset.length() + 1e-6
        {
            self.drift_since = None;
        }
        if distance <= HOLD_RADIUS && self.drift_since.is_none() {
            return distance;
        }

        let mut remaining = distance.min(drag_limit);
        if elapsed(now, *self.drift_since.get_or_insert(now)) >= 0.040 {
            let rate =
                remap(distance, HOLD_RADIUS, 0.040, 4.0, 7.0) * remap(strength, 0.0, 1.0, 1.2, 0.8);
            remaining *= (-rate * dt).exp();
        }
        if remaining < ANKLE_TOLERANCE {
            self.offset = Vector::ZERO;
            self.drift_since = None;
        } else {
            self.offset = error.scale(remaining / distance);
        }
        lock.world_anchor = lock.world_anchor + (self.offset - error);
        distance
    }
}

#[derive(Debug, Default, Clone, bincode::Encode, bincode::Decode)]
pub(super) struct SkatingCorrection([SkateContact; 2]);

/// Shared frame parameters for both skating correction targets.
pub(super) struct SkatingFrame {
    pub(super) at: PoseTime,
    pub(super) dt: f32,
    pub(super) floor: f32,
    pub(super) strength: f32,
}

impl SkatingCorrection {
    pub(super) fn clear(&mut self) {
        *self = Self::default();
    }

    pub(super) fn is_locked(&self, side: usize) -> bool {
        self.0[side].locked.is_some()
    }

    pub(super) fn apply(
        &mut self,
        targets: &mut Targets,
        geometry: &[Geometry; BONE_COUNT],
        inputs: &[InputSample; BONE_COUNT],
        bones: &[BoneState; BONE_COUNT],
        frame: SkatingFrame,
    ) {
        let SkatingFrame {
            at,
            dt,
            floor,
            strength,
        } = frame;
        let time = at.0;
        let accel_threshold =
            remap(strength, 0.0, 0.5, 0.5, 1.3) + remap(strength, 0.5, 1.0, 0.0, 0.2);
        let lock_warmup = remap(strength, 0.0, 1.0, 0.150, 0.080);
        let release_warmup = remap(strength, 0.0, 1.0, 0.030, 0.050);
        let com = center_of_mass(bones);
        let positions =
            LEGS.map(|[_, shin, _]| targets[shin.index()].unwrap_or(bones[shin.index()].tail));
        let foot_contacts = LEGS.map(|[_, _, foot]| {
            let foot_index = foot.index();
            let foot_geo = &geometry[foot_index];
            let foot_bone = &bones[foot_index];
            foot_geo.collider.lowest_contact(foot_bone, foot_geo.tail)
        });
        // Update both feet's FK motion windows before evaluating bilateral support/slide
        // relations so both sides share the same-frame velocity snapshot.
        for (side, [_, _, foot]) in LEGS.into_iter().enumerate() {
            let contact = &mut self.0[side];
            let foot_bone = &bones[foot.index()];
            let local = contact
                .locked
                .map_or(foot_contacts[side].local_contact, |lock| lock.local_contact);
            contact.observe_motion(time, positions[side], foot_bone.rotation, local);
        }
        let reaches = LEGS.map(|[thigh, shin, _]| {
            (bones[shin.index()].tail - bones[thigh.index()].head).project_xz()
        });
        let errors = [0, 1].map(|side| {
            let Some(lock) = &self.0[side].locked else {
                return Vector::ZERO;
            };
            let foot = &bones[LEGS[side][2].index()];
            let current = positions[side] + foot.rotation.rotate_vector(lock.local_contact);
            (lock.world_anchor - current).project_xz()
        });
        let torso = bones[Bone::Head.index()].head - bones[Bone::Hip.index()].tail;
        let chest_up_y = bones[Bone::UpperChest.index()]
            .rotation
            .rotate_vector(Vector::Y)
            .0[1];
        let torso_up_y = chest_up_y.abs();
        let both_foot_imus = LEGS.iter().all(|[_, _, foot]| {
            inputs[foot.index()].rotation_active && inputs[foot.index()].acceleration_active
        });
        let both_leg_imus = LEGS.iter().all(|[_, shin, foot]| {
            (inputs[foot.index()].rotation_active && inputs[foot.index()].acceleration_active)
                || (inputs[shin.index()].rotation_active
                    && inputs[shin.index()].acceleration_active)
        });
        let sway_imu_ok = both_foot_imus
            || (both_leg_imus
                && LEGS.iter().all(|[_, shin, _]| {
                    bones[shin.index()].angular_velocity.length_sq() < 1.5 * 1.5
                }));
        let no_pos_legs = LEGS
            .iter()
            .all(|[_, shin, _]| targets[shin.index()].is_none());
        let quiet = LEGS.map(|[_, shin, foot]| {
            let tracked_foot = inputs[foot.index()].rotation_active;
            let source = if tracked_foot { foot } else { shin };
            let input = &inputs[source.index()];
            let ang_sq = if tracked_foot {
                bones[foot.index()].angular_velocity.length_sq()
            } else {
                let yaw_rate = bones[shin.index()].angular_velocity.0[1];
                yaw_rate * yaw_rate
            };
            let quiet_accel = if tracked_foot {
                accel_threshold
            } else {
                accel_threshold * ANKLE_MULTIPLIER
            };
            input.rotation_active
                && input.acceleration_active
                && input.acceleration.length_sq() <= quiet_accel * quiet_accel
                && ang_sq < 1.0
        });
        // Both FK ankles inherit headset translation. Only their difference measures
        // a change in stance, even when the legs stay vertical during a lean.
        let mismatch = (errors[0] - errors[1]).length_sq();
        let aligned = errors[0].dot(errors[1]) > 0.0;
        let stationary = self
            .0
            .each_ref()
            .map(|c| c.locked.is_some() && c.velocity().length_sq() < 0.010 * 0.010);
        let (legs_lean, torso_lean, sway_lean) = if let [Some(left), Some(right)] =
            self.0.each_ref().map(|c| c.locked.as_ref())
            && no_pos_legs
        {
            let left_delta = reaches[0] - left.reach;
            let right_delta = reaches[1] - right.reach;
            let left_sq = left_delta.length_sq();
            let right_sq = right_delta.length_sq();
            let min_sq = left_sq.min(right_sq);
            let dot = left_delta.dot(right_delta);
            let legs_lean = dot > 0.0 && min_sq > 0.25 * HOLD_RADIUS * HOLD_RADIUS;
            let torso_d0 = (torso - left.torso).project_xz().length();
            let torso_d1 = (torso - right.torso).project_xz().length();
            let torso_lean = torso_d0 > HOLD_RADIUS && torso_d1 > HOLD_RADIUS;
            // True planted-foot sway/lean (both symmetric bilateral sway and asymmetric
            // hip-cock / torso-lean postures) displaces the pelvis or torso relative to both
            // locked anchors while articulating the legs/torso, rejecting stationary-pelvis
            // single-foot slides (zero pelvis/torso motion) and rigid bilateral parallel slides
            // (zero leg-reach and torso articulation).
            let reach_sum = left_sq.sqrt() + right_sq.sqrt();
            let err0 = errors[0].length();
            let err1 = errors[1].length();
            let err_sum = err0 + err1;
            let err_max = err0.max(err1);
            let min_lean = 1.5 * HOLD_RADIUS;
            let hip_disp0 = (left_delta + errors[0]).scale(-1.0);
            let hip_disp1 = (right_delta + errors[1]).scale(-1.0);
            let hip0 = hip_disp0.length();
            let hip1 = hip_disp1.length();
            let body_move0 = hip0.max(torso_d0);
            let body_move1 = hip1.max(torso_d1);
            let torso_avg = 0.5 * (torso_d0 + torso_d1);
            let sway_lean = body_move0.min(body_move1) > min_lean
                && body_move0.max(body_move1) >= 0.45 * err_max
                && reach_sum + torso_avg >= 0.80 * err_sum
                && (min_sq.sqrt() + torso_avg) > 2.0 * HOLD_RADIUS
                && reach_sum > 2.0 * HOLD_RADIUS;
            (legs_lean, torso_lean, sway_lean)
        } else {
            (false, false, false)
        };
        let standing_legs = LEGS.iter().all(|[thigh, shin, foot]| {
            let t_dir = (bones[thigh.index()].tail - bones[thigh.index()].head).normalize_or_zero();
            let s_dir = (bones[shin.index()].tail - bones[shin.index()].head).normalize_or_zero();
            let f_up = bones[foot.index()].rotation.rotate_vector(Vector::Y).0[1];
            let extended_forward =
                t_dir.project_xz().dot(s_dir.project_xz()) > 0.08 && t_dir.0[1] > -0.70;
            s_dir.0[1] < -0.45 && f_up > 0.80 && !extended_forward
        });
        let bowed_standing = chest_up_y > -0.20
            && LEGS.iter().all(|[thigh, shin, _]| {
                let t_y = (bones[thigh.index()].tail - bones[thigh.index()].head)
                    .normalize_or_zero()
                    .0[1];
                let s_y = (bones[shin.index()].tail - bones[shin.index()].head)
                    .normalize_or_zero()
                    .0[1];
                t_y < -0.52 && s_y < -0.55
            });
        let low_yaw_turn = if both_foot_imus {
            LEGS.iter()
                .all(|[_, _, foot]| bones[foot.index()].angular_velocity.0[1].abs() < 0.35)
        } else {
            bones[Bone::Hip.index()].angular_velocity.0[1].abs() < 0.70
        };
        let standing_feet = (torso_up_y > 0.45 || bowed_standing) && low_yaw_turn && standing_legs;
        let other_swaying = [0, 1].map(|side| {
            let other = &self.0[1 - side];
            let other_vel = other.velocity();
            let self_vel = self.0[side].velocity();
            other.locked.as_ref().is_some_and(|lock| {
                let reach_delta = reaches[1 - side] - lock.reach;
                let reach_sq = reach_delta.length_sq();
                let hip_disp = (reach_delta + errors[1 - side]).scale(-1.0);
                let hip_sq = hip_disp.length_sq();
                lock.supporting
                    && hip_sq > errors[1 - side].length_sq()
                    && reach_sq > 0.035 * 0.035
                    && hip_sq > 0.035 * 0.035
                    && reach_delta.dot(hip_disp) < 0.0
                    && other_vel.length_sq() > 0.025 * 0.025
                    && other_vel.dot(self_vel) > 0.0
            })
        });
        let bilateral_quiet = self.0.iter().all(|c| c.locked.is_some())
            && !aligned
            && quiet == [true; 2]
            && self.0.iter().any(|c| c.drift_since.is_none())
            && errors.iter().all(|e| e.length_sq() <= MAX_DRAG * MAX_DRAG)
            && !stationary[0]
            && !stationary[1]
            && errors[0].length_sq().min(errors[1].length_sq()) > 0.25 * HOLD_RADIUS * HOLD_RADIUS
            && no_pos_legs;
        let bilateral_sway = sway_imu_ok && quiet == [true; 2] && standing_feet && sway_lean;
        let shared_shift = if self.0.iter().all(|c| c.locked.is_some())
            && aligned
            && mismatch <= 0.040 * 0.040
            && (mismatch <= 4.0 * HOLD_RADIUS * HOLD_RADIUS
                || mismatch < errors[0].length_sq().min(errors[1].length_sq()))
            && no_pos_legs
        {
            legs_lean
                || torso_lean
                || (quiet == [true; 2]
                    // One foot can anchor a new lean while the other finishes settling.
                    && self.0.iter().any(|c| c.drift_since.is_none())
                    && errors.iter().all(|e| e.length_sq() <= MAX_DRAG * MAX_DRAG))
        } else {
            false
        };
        let distances = positions.map(|position| (position - com).project_xz().length() * 1.5);
        let average = (distances[0] + distances[1]) * 0.5;
        let locked_before = self.0.each_ref().map(|c| c.locked.is_some());
        let leg_squat = LEGS.map(|[thigh, shin, _]| {
            let upper = &bones[thigh.index()];
            let lower = &bones[shin.index()];
            let thigh_dir = (upper.tail - upper.head).normalize_or_zero();
            let shin_dir = (lower.tail - lower.head).normalize_or_zero();
            let knee_flex = remap(thigh_dir.dot(shin_dir), 0.985, 0.86, 0.0, 1.0);
            let shin_down = remap(shin_dir.0[1], -0.45, -0.65, 0.0, 1.0);
            let upright_squat = remap(torso_up_y, 0.52, 0.65, 0.0, 1.0).max(
                remap(torso_up_y, 0.15, 0.30, 0.0, 1.0)
                    * remap(thigh_dir.0[1], -0.45, -0.58, 0.0, 1.0),
            );
            let not_extending = remap(
                thigh_dir.project_xz().dot(shin_dir.project_xz()),
                0.08,
                -0.02,
                0.0,
                1.0,
            );
            let heel_lift = super::kinematics::heel_lift_weight(upper, lower);
            knee_flex * shin_down * upright_squat * not_extending * (1.0 - heel_lift)
        });
        let bilateral_squat_weight = if locked_before == [true, true] {
            leg_squat[0].min(leg_squat[1])
        } else {
            0.0
        };
        let squat_drag = remap(strength, 0.0, 1.0, 0.12, 0.18);
        let sway_drag = if both_foot_imus {
            remap(strength, 0.0, 1.0, 0.12, 0.22)
        } else {
            remap(strength, 0.0, 1.0, 0.12, 0.18)
        };
        let target_drag_limit = (MAX_DRAG + (squat_drag - MAX_DRAG) * bilateral_squat_weight)
            .max(if bilateral_sway { sway_drag } else { MAX_DRAG });
        let body_moving = bones[Bone::Hip.index()]
            .linear_velocity
            .project_xz()
            .length_sq()
            > 0.035 * 0.035
            || bones[Bone::Head.index()]
                .linear_velocity
                .project_xz()
                .length_sq()
                > 0.035 * 0.035;
        for (side, [thigh, shin, foot]) in LEGS.into_iter().enumerate() {
            let contact = &mut self.0[side];
            // Ramp drag_limit down smoothly if the opposite foot unlocks during a deep squat so
            // the remaining planted foot never suffers a single-frame offset clamp snap.
            if target_drag_limit >= contact.drag_limit {
                contact.drag_limit = target_drag_limit;
            } else {
                contact.drag_limit = (contact.drag_limit - 0.25 * dt).max(target_drag_limit);
            }
            let drag_limit = contact.drag_limit;
            let position = positions[side];
            let tracked =
                inputs[thigh.index()].rotation_active && inputs[shin.index()].rotation_active;
            let thigh = &bones[thigh.index()];
            let shin_bone = &bones[shin.index()];
            let folded = if tracked {
                super::kinematics::folded_leg_weight(thigh, shin_bone)
            } else {
                0.0
            };
            let seated_hug = if tracked {
                super::kinematics::seated_hug_weight(thigh, shin_bone)
            } else {
                0.0
            };
            let heel_lift = super::kinematics::heel_lift_weight(thigh, shin_bone);
            let thigh_y = (thigh.tail - thigh.head).normalize_or_zero().0[1];
            let shin_y = (shin_bone.tail - shin_bone.head).normalize_or_zero().0[1];
            let thigh_flat = remap(thigh_y, -0.52, -0.40, 0.0, 1.0);
            let shin_or_torso =
                remap(shin_y, -0.52, -0.40, 0.0, 1.0).max(remap(torso_up_y, 0.62, 0.50, 0.0, 1.0));
            let posture_raw = thigh_flat * shin_or_torso;
            let posture_release = posture_raw * posture_raw * (3.0 - 2.0 * posture_raw);
            let release_blend = folded.max(seated_hug).max(heel_lift).max(posture_release);
            let target_gain = 1.0 - release_blend;
            let foot_index = foot.index();
            let foot_bone = &bones[foot_index];
            let foot_contact = foot_contacts[side];
            if targets[shin.index()].is_some() {
                contact.clear_lock();
                continue;
            }
            if release_blend >= 1.0 {
                // Folded knees hand leg control directly to knee-support IK; do not feed a
                // residual shin target back into 2-bone leg IK. For upright torso/heel-lift
                // posture releases, ramp scalar `release_gain` smoothly through the exact same
                // rate limit used below 1.0 so crossing 59.9° <-> 60.1° is 100% continuous.
                if folded >= 1.0 {
                    contact.clear_lock();
                    continue;
                }
                contact.locked = None;
                contact.locking_since = None;
                contact.unlocking_since = None;
                contact.drift_since = None;
                contact.sliding = false;
                contact.release_gain = (contact.release_gain - dt / 0.045).max(0.0);
                let applied = contact.offset.scale(contact.release_gain);
                if contact.release_gain <= 0.0
                    || applied.length_sq() <= ANKLE_TOLERANCE * ANKLE_TOLERANCE
                {
                    contact.clear_lock();
                } else {
                    targets[shin.index()] = Some(position + applied);
                }
                continue;
            }
            let current_world_contact =
                position + foot_bone.rotation.rotate_vector(foot_contact.local_contact);
            let sole_height = position.0[1]
                + foot_bone
                    .rotation
                    .rotate_vector(foot_contact.local_contact)
                    .0[1]
                - floor;

            let thigh_dir = (thigh.tail - thigh.head).normalize_or_zero();
            let shin_dir = (shin_bone.tail - shin_bone.head).normalize_or_zero();
            let not_extending = remap(
                thigh_dir.project_xz().dot(shin_dir.project_xz()),
                0.08,
                -0.02,
                0.0,
                1.0,
            );
            let shin_supporting = remap(shin_y, -0.45, -0.75, 0.0, 1.0)
                * not_extending
                * (1.0 - heel_lift)
                * (1.0 - seated_hug);
            let lift = remap(thigh_y, -0.85, 0.4, 1.0, 0.0).max(0.75 * shin_supporting);
            let pressure = (average + HOLD_RADIUS) / (distances[side] + HOLD_RADIUS);
            let distance_multiplier = ((1.0 + average) * pressure).clamp(1.0, 2.0);
            let ankle_multiplier = if inputs[foot_index].acceleration_active {
                1.0
            } else {
                // Without a foot IMU, shin-mounted trackers see tangential acceleration as the
                // knee pivots forward/back over the stationary ankle during squats and stand-ups.
                ANKLE_MULTIPLIER + 1.85 * bilateral_squat_weight
            };
            let threshold = accel_threshold * distance_multiplier * lift * ankle_multiplier;
            let hysteresis = if contact.locked.is_some() { 1.1 } else { 1.0 };
            let ang_speed = if inputs[foot_index].rotation_active {
                foot_bone.angular_velocity.length()
            } else if not_extending > 0.5 && seated_hug < 0.5 {
                shin_bone.angular_velocity.0[1].abs()
            } else {
                shin_bone.angular_velocity.length()
            };
            let acceleration = inputs[foot_index].acceleration.length();
            let motion_ok = threshold > 0.0
                && acceleration <= threshold * hysteresis
                && ang_speed <= ANGULAR_VEL_LOCK_THRESHOLD * hysteresis;
            let other_lifted = !locked_before[1 - side];
            let velocity = contact.velocity();
            let independent_slide = contact.sliding
                && stationary[1 - side]
                && mismatch > HOLD_RADIUS * HOLD_RADIUS
                && !(bilateral_sway && body_moving);
            // Catch deliberate slow (< SLIDE_SPEED) single-foot pulls while sitting/squatting
            // once one foot moves steadily away from a stationary planted opposite foot.
            let slow_one_foot_slide = stationary[1 - side]
                && mismatch > HOLD_RADIUS * HOLD_RADIUS
                && !(bilateral_sway && body_moving)
                && ((velocity.length_sq() > 0.020 * 0.020 && velocity.dot(errors[side]) < 0.0)
                    || contact.drift_since.is_some());
            let single_stance = other_lifted
                && quiet[side]
                && errors[side].length_sq() <= (drag_limit + 0.005).powi(2);
            let bilateral_squat = bilateral_squat_weight > 0.15
                && !independent_slide
                && !slow_one_foot_slide
                && motion_ok;
            let sway_hold = bilateral_sway && !independent_slide && !slow_one_foot_slide;
            let weight_shift = contact.locked.as_mut().is_some_and(|lock| {
                let returning = velocity.dot(errors[side]) > 0.0;
                // One FK ankle can pause or stay inside the hold radius during a lean.
                // Keep the pair planted until an independent slide survives release debounce.
                let continuing_lean = aligned && quiet[1 - side];
                let distance_sq = errors[side].length_sq();
                let in_drag = distance_sq <= drag_limit * drag_limit;
                lock.supporting = shared_shift
                    || single_stance
                    || bilateral_quiet
                    || bilateral_squat
                    || sway_hold
                    || (lock.supporting
                        && !(slow_one_foot_slide && bilateral_squat_weight > 0.15)
                        && in_drag
                        && ((quiet[side]
                            && (continuing_lean
                                || (distance_sq > HOLD_RADIUS * HOLD_RADIUS
                                    && (!contact.sliding || returning))))
                            || (!independent_slide && returning && motion_ok)));
                lock.supporting
            });
            let horiz_speed = velocity
                .length()
                .max(foot_bone.linear_velocity.project_xz().length());
            let distance = contact.update_offset(
                &frame,
                errors[side],
                weight_shift,
                sway_hold || bilateral_squat,
                drag_limit,
                horiz_speed,
            );
            // When the opposite foot is already planted and leaning over quiet leg IMUs,
            // do not let FK-only sway drift block re-locking the returning sole.
            let sway_relock = sway_imu_ok
                && quiet == [true; 2]
                && standing_feet
                && no_pos_legs
                && other_swaying[side]
                && velocity.length_sq() <= 0.18 * 0.18;
            let sliding_distance = if contact.sliding && (!weight_shift || independent_slide) {
                distance
            } else {
                0.0
            };
            let quiet_vertical_margin = if quiet[side] {
                remap(thigh_y.max(shin_y), -0.65, -0.85, 0.0, 0.020)
                    .max(0.020 * bilateral_squat_weight)
            } else {
                0.015 * bilateral_squat_weight
            };
            let shortening = if let Some(lock) = contact.locked
                && (weight_shift || quiet[side] || bilateral_squat_weight > 0.0)
            {
                let cap = 0.020 + 0.015 * bilateral_squat_weight;
                (lock.torso.0[1] - torso.0[1]).clamp(0.0, cap)
            } else {
                0.0
            };
            // Keep total vertical unlock ceiling <= 72 mm (matching upstream v22's 71.5 mm) so
            // genuinely lifted feet release promptly instead of staying locked while airborne.
            let unlock_height =
                SOLE_UNLOCK_HEIGHT + (shortening + quiet_vertical_margin).min(0.032);
            let grounded = if contact.locked.is_some() {
                sole_height <= unlock_height && sliding_distance < HOLD_RADIUS
            } else {
                sole_height <= SOLE_LOCK_HEIGHT + quiet_vertical_margin
                    && (!contact.sliding || sway_relock)
            };
            let should_lock = grounded && motion_ok;

            if should_lock != contact.locked.is_some() {
                if should_lock {
                    let (started, origin, local) = *contact.locking_since.get_or_insert((
                        time,
                        current_world_contact,
                        foot_contact.local_contact,
                    ));
                    contact.unlocking_since = None;
                    let span = elapsed(time, started);
                    // Wait for any large residual release offset (> 3 mm) to settle before locking
                    // so re-acquisition never drops a visible offset in one frame.
                    if span > lock_warmup && contact.offset.length_sq() <= 0.003 * 0.003 {
                        // A vibrating sole can exceed slide speed for one sample and return.
                        let current = position + foot_bone.rotation.rotate_vector(local);
                        let travel = (current - origin).project_xz();
                        let speed_limit = if sway_relock { 0.18 } else { SLIDE_SPEED };
                        let limit = speed_limit * span;
                        if travel.length_sq() <= limit * limit {
                            contact.offset = Vector::ZERO;
                            contact.release_started = None;
                            contact.drag_limit = target_drag_limit;
                            contact.release_gain = target_gain;
                            contact.locked = Some(LockedFootContact {
                                local_contact: foot_contact.local_contact,
                                world_anchor: current_world_contact,
                                reach: reaches[side],
                                torso,
                                supporting: false,
                            });
                        }
                        contact.locking_since = None;
                    }
                } else {
                    let started = *contact.unlocking_since.get_or_insert(time);
                    contact.locking_since = None;
                    let fast_release = sole_height > unlock_height + 0.020
                        || sliding_distance >= drag_limit
                        || acceleration > threshold * 2.5
                        || ang_speed > ANGULAR_VEL_FAST_RELEASE;
                    let effective_warmup = if fast_release {
                        release_warmup * 0.5
                    } else if independent_slide && weight_shift && quiet[side] {
                        release_warmup.max(MOTION_WINDOW_S)
                    } else {
                        release_warmup
                    };
                    if elapsed(time, started) > effective_warmup {
                        contact.locked = None;
                        contact.drift_since = None;
                        contact.unlocking_since = None;
                        contact.release_started = Some(time);
                    }
                }
            } else {
                contact.locking_since = None;
                contact.unlocking_since = None;
            }

            if contact.locked.is_some() || contact.offset != Vector::ZERO {
                if target_gain < contact.release_gain {
                    contact.release_gain = (contact.release_gain - dt / 0.045).max(target_gain);
                } else if contact.locked.is_some() {
                    contact.release_gain = target_gain;
                }
                let applied = contact.offset.scale(contact.release_gain);
                if contact.locked.is_none()
                    && (contact.release_gain <= 0.0
                        || applied.length_sq() <= ANKLE_TOLERANCE * ANKLE_TOLERANCE)
                {
                    contact.offset = Vector::ZERO;
                    contact.release_gain = 1.0;
                } else {
                    targets[shin.index()] = Some(position + applied);
                }
            } else {
                contact.release_gain = 1.0;
            }
        }
    }
}

fn elapsed(now: MonoTime, earlier: MonoTime) -> f32 {
    now.checked_since(earlier)
        .map_or(0.0, |elapsed| elapsed.as_secs_f32())
}

#[cfg(test)]
mod tests {
    use dangofbt_domain::{Rotation, SkeletonProportions};

    use super::super::colliders::BoneCollider;
    use super::*;

    fn default_geometry() -> [Geometry; BONE_COUNT] {
        Bone::ALL.map(|b| Geometry::new(SkeletonProportions::DEFAULT, b))
    }

    fn frame(ms: u64) -> SkatingFrame {
        SkatingFrame {
            at: PoseTime(MonoTime::from_elapsed(Duration::from_millis(ms))),
            dt: 0.002,
            floor: 0.0,
            strength: 0.5,
        }
    }

    #[test]
    fn floor_clip_raises_ankle_for_foot_obb_and_active_toe() {
        let geometry = default_geometry();
        let mut targets = [None; BONE_COUNT];
        let mut inputs = [InputSample::default(); BONE_COUNT];
        let mut pose = [BoneState::DEFAULT; BONE_COUNT];
        let [_, shin, foot] = LEGS[0];
        let toe = foot.children()[0];
        let foot_dist = SkeletonProportions::DEFAULT.foot_distance;

        // Flat feet resting cleanly at floor (ankle at foot_distance) ignore inactive toes.
        for [_, leg_shin, leg_foot] in LEGS {
            let ankle = Point::new(0.1, foot_dist, 0.0);
            pose[leg_shin.index()].tail = ankle;
            pose[leg_foot.index()] = BoneState::new(
                ankle,
                Point::new(0.1, 0.0, -SkeletonProportions::DEFAULT.foot_length),
                Orientation::IDENTITY,
            );
        }
        pose[toe.index()].tail = Point::new(0.1, -0.1, -0.12);
        assert!(!floor_clip(
            &mut targets,
            &geometry,
            &inputs,
            &pose,
            0.0,
            0.0
        ));
        assert_eq!(targets[shin.index()], None);

        // Activating the toe raises the ankle to keep the toe at floor height.
        inputs[toe.index()].rotation_active = true;
        assert!(floor_clip(
            &mut targets,
            &geometry,
            &inputs,
            &pose,
            0.0,
            0.0
        ));
        assert_eq!(
            targets[shin.index()],
            Some(Point::new(0.1, foot_dist + 0.1, 0.0))
        );

        // Even with inactive foot tracker, an ankle below foot_distance sinks the FootObb sole and lifts it.
        targets[shin.index()] = None;
        inputs[toe.index()].rotation_active = false;
        pose[shin.index()].tail = Point::new(0.1, foot_dist - 0.02, 0.0);
        assert!(floor_clip(
            &mut targets,
            &geometry,
            &inputs,
            &pose,
            0.0,
            0.0
        ));
        assert!(
            (targets[shin.index()].unwrap().0[1] - foot_dist).abs() < 1e-5,
            "got {:?}",
            targets[shin.index()]
        );
    }

    #[test]
    fn skating_uses_pose_time_warmup_and_eases_release() {
        let geometry = default_geometry();
        let mut skating = SkatingCorrection::default();
        let mut inputs = [InputSample::default(); BONE_COUNT];
        let mut pose = [BoneState::DEFAULT; BONE_COUNT];
        let [thigh, shin, foot] = LEGS[0];
        pose[thigh.index()] = BoneState::new(
            Point::new(0.0, 1.0, 0.0),
            Point::new(0.0, 0.4, 0.0),
            Rotation::IDENTITY,
        );
        pose[shin.index()].tail = Point::new(0.0, 0.07, 0.0);
        let i = shin.index();
        let mut targets = [None; BONE_COUNT];
        for time in [0, 100] {
            skating.apply(&mut targets, &geometry, &inputs, &pose, frame(time));
            assert_eq!(targets[i], None);
        }
        skating.apply(&mut targets, &geometry, &inputs, &pose, frame(116));
        assert_eq!(targets[i], Some(pose[i].tail));
        pose[i].tail.0[0] = 0.075;
        targets[i] = None;
        skating.apply(&mut targets, &geometry, &inputs, &pose, frame(118));
        assert!((targets[i].unwrap().0[0]).abs() < 1e-6);
        inputs[foot.index()].acceleration = Vector::X.scale(50.0);
        targets[i] = None;
        skating.apply(&mut targets, &geometry, &inputs, &pose, frame(120));
        targets[i] = None;
        skating.apply(&mut targets, &geometry, &inputs, &pose, frame(162));
        assert!(skating.0[0].locked.is_none());
        let released = targets[i].expect("release starts near the last lock").0[0];
        assert!(released.abs() < 0.002);
        targets[i] = None;
        skating.apply(&mut targets, &geometry, &inputs, &pose, frame(224));
        assert!(targets[i].expect("release still smoothing").0[0] > released);
    }

    fn skate_step(
        skating: &mut SkatingCorrection,
        frame: SkatingFrame,
        x: f32,
        height: f32,
        target: Option<Position>,
    ) -> Option<Position> {
        let [thigh, shin, foot] = LEGS[0];
        let mut pose = [BoneState::DEFAULT; BONE_COUNT];
        let ankle = Point::new(x, SkeletonProportions::DEFAULT.foot_distance + height, 0.0);
        pose[thigh.index()].head = Point::new(0.0, 1.0, 0.0);
        pose[thigh.index()].tail = Point::new(0.0, 0.5, 0.0);
        pose[shin.index()].head = pose[thigh.index()].tail;
        pose[shin.index()].tail = ankle;
        pose[foot.index()].head = ankle;
        let mut targets = [None; BONE_COUNT];
        targets[shin.index()] = target;
        skating.apply(
            &mut targets,
            &default_geometry(),
            &[InputSample::default(); BONE_COUNT],
            &pose,
            frame,
        );
        targets[shin.index()]
    }

    #[test]
    fn skating_holds_small_drift_and_settles_without_an_acceleration_spike() {
        for step in [2, 4, 10, 20] {
            for shift in [0.012, 0.030, 0.050, 0.080, 0.120] {
                let mut skating = SkatingCorrection::default();
                let mut last = 0.0;
                let mut settled = None;
                for ms in (0..=700).step_by(step) {
                    let mut tick = frame(ms);
                    tick.dt = step as f32 / 1000.0;
                    let raw = if ms < 200 { 0.0 } else { shift };
                    let target = skate_step(&mut skating, tick, raw, 0.0, None);
                    if ms < 200 {
                        continue;
                    }
                    let x = target.expect("foot remains planted").0[0];
                    assert!(x >= last - 1e-6 && x <= raw + 1e-6);
                    assert!(raw - x <= 0.08001);
                    if shift < 0.015 {
                        assert!(x.abs() < 1e-6);
                    } else if ms == 200 {
                        assert!(raw - x > 0.015);
                    }
                    if raw - x <= 0.015 {
                        settled.get_or_insert(ms - 200);
                    }
                    last = x;
                }
                assert!(
                    shift - last <= 0.015,
                    "step={step} ms shift={shift} residual={}",
                    shift - last
                );
                eprintln!(
                    "step={step} ms shift={shift} m settled={} ms residual={} m",
                    settled.unwrap(),
                    shift - last
                );
            }
        }
    }

    #[test]
    fn skating_follows_a_slow_slide_and_relocks_only_after_stopping() {
        for start in [0_u64, 200] {
            let mut skating = SkatingCorrection::default();
            for ms in (0..=start + 800).step_by(4) {
                let mut tick = frame(ms);
                tick.dt = 0.004;
                let x = ms.saturating_sub(start).min(600) as f32 * 0.0001;
                let target = skate_step(&mut skating, tick, x, 0.0, None);
                if ms == 196 && start > 0 {
                    assert!(target.is_some());
                }
                if (start + 400..=start + 600).contains(&ms) {
                    assert!(skating.0[0].locked.is_none());
                    assert!(target.is_none_or(|p| (p.0[0] - x).abs() < 0.002));
                }
            }
            assert!(skating.0[0].locked.is_some());
        }
    }

    fn stance(hips: f32, ankles: [f32; 2]) -> [BoneState; BONE_COUNT] {
        let mut pose = [BoneState::DEFAULT; BONE_COUNT];
        for (side, [thigh, shin, foot]) in LEGS.into_iter().enumerate() {
            let x = [-0.1, 0.1][side];
            let hip = Point::new(x + hips, 1.0, 0.0);
            let ankle = Point::new(
                x + ankles[side],
                SkeletonProportions::DEFAULT.foot_distance,
                0.0,
            );
            let knee = hip.lerp(ankle, 0.5);
            pose[thigh.index()] = BoneState::new(hip, knee, Rotation::IDENTITY);
            pose[shin.index()] = BoneState::new(knee, ankle, Rotation::IDENTITY);
            pose[foot.index()].head = ankle;
        }
        pose
    }

    #[test]
    fn skating_acquires_vibrating_soles_and_holds_through_sway_at_default_strength() {
        let geometry = default_geometry();
        for (strength, jitter) in [(0.5, 0.00015), (0.8, 0.00015), (0.5, 0.0015)] {
            let mut skating = SkatingCorrection::default();
            let mut inputs = [InputSample::default(); BONE_COUNT];
            for ms in (0_u64..=640).step_by(4) {
                let phase = std::f32::consts::TAU * ms as f32 / 64.0;
                let sway = ms.saturating_sub(240) as f32 / 400.0;
                let pose = stance(0.15 * sway, [0.055 * sway + jitter * phase.cos(); 2]);
                for [_, _, foot] in LEGS {
                    let input = &mut inputs[foot.index()];
                    input.acceleration_active = true;
                    input.acceleration = Vector::X.scale(-1.45 * phase.cos() * (1.0 - sway));
                }
                let mut targets = [None; BONE_COUNT];
                let tick = SkatingFrame {
                    strength,
                    dt: 0.004,
                    ..frame(ms)
                };
                skating.apply(&mut targets, &geometry, &inputs, &pose, tick);
                if ms >= 160 {
                    for (side, [_, shin, _]) in LEGS.into_iter().enumerate() {
                        let x = targets[shin.index()].expect("planted sole").0[0];
                        assert!((x - [-0.1, 0.1][side]).abs() < 0.002, "ms={ms} x={x}");
                    }
                }
            }
        }
    }

    #[test]
    fn skating_strength_distinguishes_sustained_acceleration_but_yields_to_slides() {
        let geometry = default_geometry();
        let [_, shin, foot] = LEGS[0];
        for (strength, locks) in [(0.2, false), (0.5, false), (0.8, true)] {
            let mut skating = SkatingCorrection::default();
            let mut inputs = [InputSample::default(); BONE_COUNT];
            inputs[foot.index()].acceleration_active = true;
            for ms in (0_u64..=800).step_by(4) {
                let x = ms.saturating_sub(300) as f32 * 0.0001;
                let pose = stance(0.0, [x, 0.0]);
                inputs[foot.index()].acceleration =
                    Vector::X.scale(if ms < 160 { 1.56 } else { 0.0 });
                let mut targets = [None; BONE_COUNT];
                let tick = SkatingFrame {
                    strength,
                    dt: 0.004,
                    ..frame(ms)
                };
                skating.apply(&mut targets, &geometry, &inputs, &pose, tick);
                if ms == 156 {
                    assert_eq!(targets[shin.index()].is_some(), locks);
                } else if ms == 300 {
                    assert!(targets[shin.index()].is_some());
                } else if ms >= 700 {
                    let raw = pose[shin.index()].tail;
                    assert!(targets[shin.index()].is_none_or(|p| p.distance(raw) < 0.002));
                }
            }
        }
    }

    fn tracked_feet() -> [InputSample; BONE_COUNT] {
        let mut inputs = [InputSample::default(); BONE_COUNT];
        for [_, _, foot] in LEGS {
            inputs[foot.index()].rotation_active = true;
            inputs[foot.index()].acceleration_active = true;
        }
        inputs
    }

    #[test]
    fn quiet_foot_imus_do_not_hide_an_independent_slide() {
        let geometry = default_geometry();
        let mut skating = SkatingCorrection::default();
        let inputs = tracked_feet();
        for ms in (0_u64..=1100).step_by(2) {
            let slide = ms.saturating_sub(300) as f32 * 0.0001;
            let pose = stance(0.0, [-slide, 0.0]);
            let mut targets = [None; BONE_COUNT];
            skating.apply(&mut targets, &geometry, &inputs, &pose, frame(ms));
            if ms >= 1000 {
                let left = Bone::LeftLowerLeg.index();
                assert!(targets[left].is_none_or(|p| p.distance(pose[left].tail) < 0.002));
                let right = targets[Bone::RightLowerLeg.index()].unwrap();
                assert!((right.0[0] - 0.1).abs() < 1e-5);
            }
        }
    }

    #[test]
    fn a_settling_foot_can_support_the_next_weight_shift() {
        let geometry = default_geometry();
        let inputs = tracked_feet();
        let mut skating = SkatingCorrection::default();
        let mut planted = [0.0; 2];
        for ms in (0_u64..=900).step_by(2) {
            let drift = if ms < 200 { 0.0 } else { 0.024 };
            let sway = ms.saturating_sub(600) as f32 * 0.0001;
            let pose = stance(sway, [drift + sway, sway]);
            let mut targets = [None; BONE_COUNT];
            skating.apply(&mut targets, &geometry, &inputs, &pose, frame(ms));
            if ms >= 600 {
                for (side, [_, shin, _]) in LEGS.into_iter().enumerate() {
                    let x = targets[shin.index()].expect("planted ankle").0[0];
                    if ms == 600 {
                        planted[side] = x;
                    } else {
                        assert!((x - planted[side]).abs() < 0.0001, "{ms}: {x}");
                    }
                }
            }
        }
    }

    #[test]
    fn skating_keeps_both_anchors_when_one_ankle_pauses_mid_lean() {
        let geometry = default_geometry();
        let inputs = tracked_feet();
        let mut skating = SkatingCorrection::default();
        for ms in (0_u64..=560).step_by(2) {
            let lean = ms.saturating_sub(200) as f32;
            let left = 0.019 * (lean / 248.0).min(1.0) + 0.000035 * (lean - 280.0).max(0.0);
            let pose = stance(0.0004 * lean, [left, 0.0002 * lean]);
            let mut targets = [None; BONE_COUNT];
            skating.apply(&mut targets, &geometry, &inputs, &pose, frame(ms));
            if ms >= 200 {
                for (side, [_, shin, _]) in LEGS.into_iter().enumerate() {
                    let x = targets[shin.index()].expect("planted ankle").0[0];
                    assert!((x - [-0.1, 0.1][side]).abs() < 1e-5, "{ms}: {x}");
                }
            }
        }
    }

    #[test]
    fn skating_holds_asymmetric_sway_then_follows_an_independent_slide() {
        let geometry = default_geometry();
        let inputs = tracked_feet();
        let mut skating = SkatingCorrection::default();
        for ms in (0_u64..=1200).step_by(2) {
            let sway = 1.0 - (ms.abs_diff(520).min(320) as f32 / 320.0);
            let slide = ms.saturating_sub(840) as f32 * 0.0001;
            let pose = stance(0.12 * sway, [0.019 * sway, 0.060 * sway + slide]);
            let mut targets = [None; BONE_COUNT];
            skating.apply(&mut targets, &geometry, &inputs, &pose, frame(ms));
            if ms < 200 {
                continue;
            }
            let left = targets[Bone::LeftLowerLeg.index()].expect("support ankle");
            assert!((left.0[0] + 0.1).abs() < 1e-5, "{ms}: {left:?}");
            let right = Bone::RightLowerLeg.index();
            if ms <= 840 {
                let ankle = targets[right].expect("planted through sway");
                assert!((ankle.0[0] - 0.1).abs() < 1e-5, "{ms}: {ankle:?}");
            } else if ms >= 1180 {
                let raw = pose[right].tail;
                assert!(targets[right].unwrap_or(raw).distance(raw) < 0.002, "{ms}");
            }
        }
    }

    #[test]
    fn posture_release_does_not_turn_ik_displacement_into_a_slide() {
        let geometry = default_geometry();
        let inputs = tracked_feet();
        let [thigh, shin, foot] = LEGS[0];
        let mut standing = stance(0.0, [0.0; 2]);
        standing[Bone::UpperChest.index()].head = Point::new(0.0, 1.4, 0.0);
        let mut solver = super::super::SkeletonSolver::new(standing);
        for ms in (0..=94).step_by(2) {
            let mut pose = standing;
            let released = (32..64).contains(&ms);
            if released {
                let ankle = pose[shin.index()].tail;
                let segment = Vector::new(0.0, 0.12, 0.42);
                let knee = ankle + segment;
                pose[shin.index()] = BoneState::new(knee, ankle, Rotation::IDENTITY);
                pose[thigh.index()] = BoneState::new(knee + segment, knee, Rotation::IDENTITY);
            }
            let tick = frame(ms);
            let dt = tick.dt;
            let mut targets = [None; BONE_COUNT];
            solver
                .skating
                .apply(&mut targets, &geometry, &inputs, &pose, tick);
            solver.published = pose;
            if released {
                let correction = Vector::X.scale(0.01);
                let state = &mut solver.published[foot.index()];
                state.head = state.head + correction;
                state.tail = state.tail + correction;
            }
            solver.update_foot_contacts(dt);
            if ms >= 64 {
                let support = solver.game_support()[0].foot;
                assert!(support > 0.99, "{ms}: {support}");
            }
        }
    }

    #[test]
    fn game_support_stays_low_when_a_sliding_foot_reverses() {
        let mut solver = super::super::SkeletonSolver::new([BoneState::DEFAULT; BONE_COUNT]);
        let dt = Duration::from_millis(2);
        for ms in (0_u64..=1000).step_by(2) {
            let travel = 320 - ms.abs_diff(640).min(320);
            let x = travel as f32 * 0.0003;
            solver.set_position(Bone::Head, Point::new(x, solver.eye_height, 0.0));
            solver.step(frame(ms).at, dt);
            for support in solver.game_support() {
                if (200..=320).contains(&ms) {
                    assert!(support.foot > 0.95, "{ms}: {support:?}");
                } else if (600..=680).contains(&ms) {
                    assert!(support.foot < 0.05, "{ms}: {support:?}");
                }
            }
        }
    }

    #[test]
    fn skating_settles_without_snapping_the_last_millimetre() {
        for lifted in [false, true] {
            let mut skating = SkatingCorrection::default();
            let mut last = 0.0;
            for ms in (0..=2400).step_by(2) {
                let x = if ms < 200 { 0.0 } else { 0.03 };
                let height = if lifted && ms >= 200 { 0.1 } else { 0.0 };
                let target = skate_step(&mut skating, frame(ms), x, height, None);
                let ankle = target.map_or(x, |p| p.0[0]);
                if x - last < 0.002 {
                    assert!((ankle - last).abs() < 0.0001, "{ms}: {last} -> {ankle}");
                }
                last = ankle;
            }
            assert!((0.03 - last).abs() < 1e-5);
        }
    }

    #[test]
    fn skating_holds_close_feet_through_rocking_and_returns_to_stance() {
        let geometry = default_geometry();
        let mut skating = SkatingCorrection::default();
        let mut inputs = tracked_feet();
        for ms in (0_u64..=2400).step_by(2) {
            let phase = ms.saturating_sub(200).min(2000) as f32 * std::f32::consts::TAU / 2000.0;
            let x = 0.045 * (2.0 * phase).sin();
            let z = 0.055 * phase.sin();
            let mut pose = stance(x, [0.05 + x, -0.05 + x]);
            let floor = 0.107;
            let bend = 0.020 * phase.sin().abs();
            pose[Bone::Head.index()].head = Point::new(x, 1.6 - bend, z);
            pose[Bone::Hip.index()].tail = Point::new(x, 1.0, z);
            let mut targets = [None; BONE_COUNT];
            for [_, shin, foot] in LEGS {
                let ankle = pose[shin.index()].tail + Vector::new(0.0, floor + 2.5 * bend, z);
                pose[shin.index()].tail = ankle;
                pose[foot.index()].head = ankle;
                inputs[foot.index()].acceleration = Vector::X.scale(1.1);
            }
            skating.apply(
                &mut targets,
                &geometry,
                &inputs,
                &pose,
                SkatingFrame { floor, ..frame(ms) },
            );
            if ms >= 200 {
                for (side, [_, shin, _]) in LEGS.into_iter().enumerate() {
                    let ankle = targets[shin.index()].expect("planted sole");
                    assert!(
                        (ankle.0[0] - [-0.05, 0.05][side]).abs() < 1e-5,
                        "{ms}: {ankle:?}"
                    );
                    assert!(ankle.0[2].abs() < 1e-5, "{ms}: {ankle:?}");
                }
            }
        }
    }

    #[test]
    fn skating_releases_only_the_sliding_foot_during_a_lean() {
        let geometry = default_geometry();
        let inputs = tracked_feet();
        for moving in [0, 1] {
            let mut skating = SkatingCorrection::default();
            for ms in (0_u64..=1200).step_by(2) {
                let lean = ms.saturating_sub(200).min(300) as f32 / 300.0;
                let slide = ms.saturating_sub(600).min(350) as f32 * 0.0001;
                let mut ankles = [0.05 * lean; 2];
                ankles[moving] += slide;
                let pose = stance(0.12 * lean, ankles);
                let mut targets = [None; BONE_COUNT];
                skating.apply(&mut targets, &geometry, &inputs, &pose, frame(ms));
                if ms >= 200 {
                    let support = LEGS[1 - moving][1].index();
                    let x = targets[support].expect("support ankle").0[0];
                    assert!((x - [-0.1, 0.1][1 - moving]).abs() < 1e-5, "{ms}: {x}");
                }
                if ms == 900 {
                    assert!(skating.0[moving].locked.is_none());
                }
                if ms == 1200 {
                    let shin = LEGS[moving][1].index();
                    assert!(targets[shin].unwrap().distance(pose[shin].tail) < 1e-5);
                }
            }
        }
    }

    #[test]
    fn skating_recovers_a_rigid_shift_beyond_the_drag_limit_with_quiet_imus() {
        let geometry = default_geometry();
        let inputs = tracked_feet();
        let mut skating = SkatingCorrection::default();
        for ms in (0..=1600).step_by(2) {
            let shift = if ms < 200 { 0.0 } else { 0.12 };
            let pose = stance(shift, [shift; 2]);
            let mut targets = [None; BONE_COUNT];
            skating.apply(&mut targets, &geometry, &inputs, &pose, frame(ms));
            if ms == 1600 {
                for [_, shin, _] in LEGS {
                    let raw = pose[shin.index()].tail;
                    assert!(targets[shin.index()].unwrap_or(raw).distance(raw) < 0.001);
                }
            }
        }
    }

    #[test]
    fn skating_holds_both_soles_through_lateral_weight_shifts() {
        let geometry = default_geometry();
        let inputs = [InputSample::default(); BONE_COUNT];
        let mut skating = SkatingCorrection::default();
        for ms in (0..=2200).step_by(2) {
            let shift = match ms {
                0..=200 => 0.0,
                201..=600 => (ms - 200) as f32 / 400.0,
                601..=1000 => 1.0,
                1001..=1800 => 1.0 - (ms - 1000) as f32 / 400.0,
                _ => -1.0,
            };
            let pose = stance(0.15 * shift, [0.060 * shift, 0.055 * shift]);
            let mut targets = [None; BONE_COUNT];
            skating.apply(&mut targets, &geometry, &inputs, &pose, frame(ms));
            if ms >= 200 {
                for (side, [_, shin, _]) in LEGS.into_iter().enumerate() {
                    let x = targets[shin.index()].expect("planted ankle").0[0];
                    assert!((x - [-0.1, 0.1][side]).abs() < 1e-5, "ms={ms} x={x}");
                }
            }
        }
    }

    #[test]
    fn skating_recovers_rigid_translation_and_follows_one_sliding_foot() {
        let geometry = default_geometry();
        let inputs = [InputSample::default(); BONE_COUNT];
        for slide in [false, true] {
            let mut skating = SkatingCorrection::default();
            for ms in (0_u64..=800).step_by(2) {
                let pose = if ms < 200 {
                    stance(0.0, [0.0; 2])
                } else if slide {
                    let x = (ms - 200) as f32 * 0.0001;
                    stance(0.10, [x, 0.0])
                } else {
                    stance(0.06, [0.06; 2])
                };
                let mut targets = [None; BONE_COUNT];
                skating.apply(&mut targets, &geometry, &inputs, &pose, frame(ms));
                if ms == 800 {
                    for [_, shin, _] in LEGS {
                        let raw = pose[shin.index()].tail;
                        let solved = targets[shin.index()].unwrap_or(raw);
                        assert!((solved - raw).length() <= if slide { 0.002 } else { HOLD_RADIUS });
                    }
                }
            }
        }
    }

    #[test]
    fn skating_limits_drag_during_lean_and_releases_a_lifted_foot() {
        let geometry = default_geometry();
        let inputs = [InputSample::default(); BONE_COUNT];
        let mut skating = SkatingCorrection::default();
        let shin = LEGS[0][1].index();
        for ms in (0..=500).step_by(2) {
            let mut pose = if ms < 200 {
                stance(0.0, [0.0; 2])
            } else {
                stance(0.2, [0.12; 2])
            };
            if ms >= 400 {
                pose[shin].tail.0[1] += 0.1;
            }
            let mut targets = [None; BONE_COUNT];
            skating.apply(&mut targets, &geometry, &inputs, &pose, frame(ms));
            let raw = pose[shin].tail;
            let offset = (targets[shin].unwrap_or(raw) - raw).length();
            assert!(offset <= MAX_DRAG + 1e-6);
            if ms == 398 {
                assert!((offset - MAX_DRAG).abs() < 1e-6);
            } else if ms == 500 {
                assert!(offset < 0.025);
            }
        }
    }

    #[test]
    fn skating_rearms_hold_radius_under_jitter_after_settling() {
        let geometry = default_geometry();
        let inputs = [InputSample::default(); BONE_COUNT];
        let mut skating = SkatingCorrection::default();
        let left_shin = LEGS[0][1].index();
        for ms in (0..=2400).step_by(2) {
            let x = if ms < 200 {
                0.0
            } else if ms < 1800 {
                // Initial 30 mm shift triggers drift_since, then settles with 0.3 mm jitter.
                let jitter = if (ms / 20) % 2 == 0 { 0.0003 } else { -0.0003 };
                0.030 + jitter
            } else {
                // Fresh 10 mm sway inside HOLD_RADIUS after settling must hold cleanly.
                0.030 + 0.010 * ((ms - 1800) as f32 / 600.0).min(1.0)
            };
            let pose = stance(0.0, [x, 0.0]);
            let mut targets = [None; BONE_COUNT];
            skating.apply(&mut targets, &geometry, &inputs, &pose, frame(ms));
            if ms == 2400 {
                let raw = pose[left_shin].tail;
                let solved = targets[left_shin].expect("left ankle remains planted");
                assert!(
                    (solved.0[0] - raw.0[0]).abs() > 0.008,
                    "hold radius did not re-arm under jitter: offset={}",
                    solved.0[0] - raw.0[0]
                );
            }
        }
    }

    #[test]
    fn skating_holds_single_stance_foot_and_bilateral_turn_with_quiet_imus() {
        let geometry = default_geometry();
        let foot_inputs = tracked_feet();
        let mut shin_only_inputs = [InputSample::default(); BONE_COUNT];
        for [_, shin, _] in LEGS {
            shin_only_inputs[shin.index()].rotation_active = true;
            shin_only_inputs[shin.index()].acceleration_active = true;
        }
        // Single-leg stance: lift right foot, move left FK ankle forward at 10 cm/s up to 5 cm.
        for inputs in [foot_inputs, shin_only_inputs] {
            let mut skating = SkatingCorrection::default();
            let left_shin = LEGS[0][1].index();
            let right_shin = LEGS[1][1].index();
            for ms in (0..=900).step_by(2) {
                let mut pose = if ms < 200 {
                    stance(0.0, [0.0; 2])
                } else {
                    let shift = ((ms - 200) as f32 * 0.0001).min(0.05);
                    stance(shift, [shift, 0.0])
                };
                if ms >= 200 {
                    pose[right_shin].tail.0[1] += 0.12;
                }
                let mut targets = [None; BONE_COUNT];
                skating.apply(&mut targets, &geometry, &inputs, &pose, frame(ms));
                if ms == 900 {
                    let solved = targets[left_shin].expect("single stance foot stays planted");
                    assert!(
                        (solved.0[0] - (-0.1)).abs() < 0.002,
                        "single stance foot slid: x={}",
                        solved.0[0]
                    );
                }
            }
            // Bilateral opposing errors (turning in place / squatting) with quiet IMUs.
            let mut skating = SkatingCorrection::default();
            for ms in (0..=900).step_by(2) {
                let shift = if ms < 200 {
                    0.0
                } else {
                    ((ms - 200) as f32 * 0.00008).min(0.035)
                };
                let pose = stance(0.0, [shift, -shift]);
                let mut targets = [None; BONE_COUNT];
                skating.apply(&mut targets, &geometry, &inputs, &pose, frame(ms));
                if ms == 900 {
                    for (side, [_, shin, _]) in LEGS.into_iter().enumerate() {
                        let solved = targets[shin.index()].expect("bilateral quiet foot planted");
                        let expected_x = [-0.1, 0.1][side];
                        assert!(
                            (solved.0[0] - expected_x).abs() < 0.002,
                            "side {side} slid during bilateral quiet turn: x={}",
                            solved.0[0]
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn skating_blends_out_smoothly_across_heel_lift_onset() {
        let geometry = default_geometry();
        let inputs = tracked_feet();
        let mut skating = SkatingCorrection::default();
        let left_thigh = LEGS[0][0].index();
        let left_shin = LEGS[0][1].index();
        let mut prev_x: Option<f32> = None;
        let mut max_step = 0.0_f32;
        for ms in (0..=900).step_by(2) {
            let shift = if ms < 200 {
                0.0
            } else {
                ((ms - 200) as f32 * 0.0001).min(0.03)
            };
            let mut pose = stance(shift, [shift, shift]);
            if ms >= 500 {
                // Smoothly tilt leg into seated heel lift: thigh horizontal, shin angling forward.
                let u = ((ms - 500) as f32 / 300.0).clamp(0.0, 1.0);
                let pitch = (40.0 + 45.0 * u).to_radians();
                let dir = Vector::new(0.0, -pitch.cos(), -pitch.sin());
                let thigh_len = geometry[left_thigh].length.0;
                let shin_len = geometry[left_shin].length.0;
                let ankle = pose[left_shin].tail;
                let knee = ankle + dir.scale(-shin_len);
                pose[left_thigh] =
                    BoneState::new(knee + dir.scale(-thigh_len), knee, Orientation::IDENTITY);
                pose[left_shin] = BoneState::new(knee, ankle, Orientation::IDENTITY);
            }
            let mut targets = [None; BONE_COUNT];
            skating.apply(&mut targets, &geometry, &inputs, &pose, frame(ms));
            let x = targets[left_shin].unwrap_or(pose[left_shin].tail).0[0];
            if ms > 500
                && let Some(prev) = prev_x
            {
                max_step = max_step.max((x - prev).abs());
            }
            prev_x = Some(x);
        }
        assert!(
            max_step < 0.005,
            "heel lift caused a skating snap of {max_step:.4} m"
        );
    }

    #[test]
    fn skating_uses_sole_clearance_and_does_not_stack_releases() {
        let mut skating = SkatingCorrection::default();
        for ms in (0..=600).step_by(2) {
            let height = match ms {
                0..=160 | 300..=350 => 0.035,
                352..=400 => 0.050,
                _ => 0.020,
            };
            let x = if ms < 350 { 0.0 } else { 0.05 };
            let target = skate_step(&mut skating, frame(ms), x, height, None);
            if ms <= 160 {
                assert!(target.is_none());
            } else if ms == 350 {
                assert!(target.unwrap().0[0].abs() < 1e-6);
            } else if ms == 400 || ms == 516 {
                assert!(skating.0[0].locked.is_none());
            } else if ms >= 518 {
                let remaining = x - target.unwrap().0[0];
                assert!(skating.0[0].locked.is_some());
                assert!(remaining.abs() < 1e-6, "remaining={remaining}");
            }
        }
    }

    #[test]
    fn skating_yields_to_positional_ankles_without_losing_floor_clip() {
        let mut skating = SkatingCorrection::default();
        for ms in [0, 120, 122] {
            skate_step(
                &mut skating,
                frame(ms),
                if ms == 122 { 0.06 } else { 0.0 },
                0.0,
                None,
            );
        }
        let measured = Point::new(0.3, 0.01, -0.1);
        let mut targets = [None; BONE_COUNT];
        let shin = LEGS[0][1].index();
        targets[shin] = skate_step(&mut skating, frame(124), 0.06, 0.0, Some(measured));
        assert_eq!(targets[shin], Some(measured));
        floor_clip(
            &mut targets,
            &default_geometry(),
            &[InputSample::default(); BONE_COUNT],
            &[BoneState::DEFAULT; BONE_COUNT],
            0.0,
            0.0,
        );
        let clipped = targets[shin].unwrap();
        assert!((clipped - measured).project_xz().length() < 1e-6);
        assert!(clipped.0[1] > measured.0[1]);
        assert!(skate_step(&mut skating, frame(126), 0.06, 0.0, None).is_none());
    }

    #[test]
    fn skating_does_not_lock_when_lying_flat() {
        let geometry = default_geometry();
        let mut skating = SkatingCorrection::default();
        let inputs = [InputSample::default(); BONE_COUNT];
        let mut pose = [BoneState::DEFAULT; BONE_COUNT];
        let [thigh, shin, _] = LEGS[0];
        // Lying flat: both thigh and shin lie horizontally along -Z near floor.
        pose[thigh.index()] = BoneState::new(
            Point::new(0.0, 0.05, 0.0),
            Point::new(0.0, 0.04, -0.42),
            Rotation::IDENTITY,
        );
        pose[shin.index()] = BoneState::new(
            Point::new(0.0, 0.04, -0.42),
            Point::new(0.0, 0.02, -0.82),
            Rotation::IDENTITY,
        );
        let mut targets = [None; BONE_COUNT];
        for time in [0, 100, 250] {
            skating.apply(&mut targets, &geometry, &inputs, &pose, frame(time));
            assert_eq!(targets[shin.index()], None);
        }
    }

    #[test]
    fn skating_drops_standing_anchors_when_lying_with_raised_knees() {
        let geometry = default_geometry();
        let mut skating = SkatingCorrection::default();
        let inputs = [InputSample::default(); BONE_COUNT];
        for ms in [0, 120, 122, 250, 400, 402, 530] {
            let lying = (122..=400).contains(&ms);
            let mut pose = stance(0.0, [0.03, -0.03]);
            if lying {
                pose[Bone::UpperChest.index()].rotation =
                    Rotation::from_axis_angle(Vector::X, std::f32::consts::FRAC_PI_2);
                for [thigh, shin, _] in LEGS {
                    let ankle = pose[shin.index()].tail;
                    let knee = ankle + Vector::new(0.0, 0.32, 0.27);
                    let hip = ankle + Vector::new(0.0, 0.06, 0.59);
                    pose[thigh.index()] = BoneState::new(hip, knee, Rotation::IDENTITY);
                    pose[shin.index()] = BoneState::new(knee, ankle, Rotation::IDENTITY);
                }
            }
            let mut targets = [None; BONE_COUNT];
            skating.apply(&mut targets, &geometry, &inputs, &pose, frame(ms));
            for [_, shin, _] in LEGS {
                assert_eq!(targets[shin.index()].is_some(), matches!(ms, 120 | 530));
            }
        }
    }

    #[test]
    fn skating_releases_a_seated_extended_leg_even_with_the_heel_on_the_floor() {
        let geometry = default_geometry();
        let mut skating = SkatingCorrection::default();
        let inputs = [InputSample::default(); BONE_COUNT];
        let mut pose = stance(0.0, [0.0; 2]);
        let [thigh, shin, _] = LEGS[0];
        for ms in [0, 120, 124, 260] {
            if ms >= 124 {
                let ankle = pose[shin.index()].tail;
                let segment = Vector::new(0.0, 0.19, 0.41);
                let knee = ankle + segment;
                pose[shin.index()] = BoneState::new(knee, ankle, Rotation::IDENTITY);
                pose[thigh.index()] = BoneState::new(knee + segment, knee, Rotation::IDENTITY);
            }
            let mut targets = [None; BONE_COUNT];
            skating.apply(&mut targets, &geometry, &inputs, &pose, frame(ms));
            assert_eq!(targets[shin.index()].is_some(), ms == 120);
        }
    }

    #[test]
    fn skating_uses_higher_threshold_without_foot_acceleration() {
        let geometry = default_geometry();
        let mut inputs = [InputSample::default(); BONE_COUNT];
        let mut pose = [BoneState::DEFAULT; BONE_COUNT];
        let [thigh, shin, foot] = LEGS[0];
        pose[thigh.index()] = BoneState::new(
            Point::new(0.0, 1.0, 0.0),
            Point::new(0.0, 0.4, 0.0),
            Rotation::IDENTITY,
        );
        pose[shin.index()].tail = Point::new(0.0, 0.07, 0.0);
        inputs[foot.index()].acceleration = Vector::X.scale(1.45);

        let mut without_accel = SkatingCorrection::default();
        let mut with_accel = SkatingCorrection::default();
        for time in [0, 116] {
            let mut targets = [None; BONE_COUNT];
            inputs[foot.index()].acceleration_active = false;
            without_accel.apply(&mut targets, &geometry, &inputs, &pose, frame(time));
            targets = [None; BONE_COUNT];
            inputs[foot.index()].acceleration_active = true;
            with_accel.apply(&mut targets, &geometry, &inputs, &pose, frame(time));
        }

        assert!(without_accel.0[0].locked.is_some());
        assert!(with_accel.0[0].locked.is_none());
    }

    #[test]
    fn skating_resets_debounce_timers_after_transient_glitches() {
        let geometry = default_geometry();
        let mut skating = SkatingCorrection::default();
        let mut inputs = [InputSample::default(); BONE_COUNT];
        let mut pose = [BoneState::DEFAULT; BONE_COUNT];
        let [thigh, shin, foot] = LEGS[0];
        pose[thigh.index()] = BoneState::new(
            Point::new(0.0, 1.0, 0.0),
            Point::new(0.0, 0.4, 0.0),
            Rotation::IDENTITY,
        );
        let mut targets = [None; BONE_COUNT];

        // Single near-floor frame at t=0 followed by airborne frames must clear locking_since.
        pose[shin.index()].tail = Point::new(0.0, 0.07, 0.0);
        skating.apply(&mut targets, &geometry, &inputs, &pose, frame(0));
        pose[shin.index()].tail = Point::new(0.0, 0.25, 0.0);
        skating.apply(&mut targets, &geometry, &inputs, &pose, frame(10));
        // Touching down at t=500ms for one frame must NOT bypass lock_warmup (115ms).
        pose[shin.index()].tail = Point::new(0.0, 0.07, 0.0);
        skating.apply(&mut targets, &geometry, &inputs, &pose, frame(500));
        assert!(skating.0[0].locked.is_none());

        // Stay grounded past lock_warmup to lock.
        skating.apply(&mut targets, &geometry, &inputs, &pose, frame(620));
        assert!(skating.0[0].locked.is_some());

        // Single accel spike at t=700ms followed by rest must clear unlocking_since.
        inputs[foot.index()].acceleration = Vector::X.scale(10.0);
        targets = [None; BONE_COUNT];
        skating.apply(&mut targets, &geometry, &inputs, &pose, frame(700));
        inputs[foot.index()].acceleration = Vector::ZERO;
        targets = [None; BONE_COUNT];
        skating.apply(&mut targets, &geometry, &inputs, &pose, frame(710));
        // Another single-frame spike at t=1000ms must NOT instantly unlock.
        inputs[foot.index()].acceleration = Vector::X.scale(10.0);
        targets = [None; BONE_COUNT];
        skating.apply(&mut targets, &geometry, &inputs, &pose, frame(1000));
        assert!(skating.0[0].locked.is_some());
    }

    #[test]
    fn skating_clamps_com_distance_multiplier_when_support_foot_is_under_com() {
        let geometry = default_geometry();
        let mut skating = SkatingCorrection::default();
        let mut inputs = [InputSample::default(); BONE_COUNT];
        let mut pose = [BoneState::DEFAULT; BONE_COUNT];
        for [thigh, _, foot] in LEGS {
            pose[thigh.index()] = BoneState::new(
                Point::new(0.0, 1.0, 0.0),
                Point::new(0.0, 0.4, 0.0),
                Rotation::IDENTITY,
            );
            inputs[foot.index()].acceleration_active = true;
        }
        // Left foot directly under COM (x=0.005m), right foot extended far (x=0.50m).
        pose[LEGS[0][1].index()].tail = Point::new(0.005, 0.07, 0.0);
        pose[LEGS[1][1].index()].tail = Point::new(0.50, 0.07, 0.0);
        let mut targets = [None; BONE_COUNT];
        skating.apply(&mut targets, &geometry, &inputs, &pose, frame(0));
        skating.apply(&mut targets, &geometry, &inputs, &pose, frame(120));
        assert!(skating.0[0].locked.is_some());

        // A 5.0 m/s^2 lift must unlock the support foot instead of being pinned by an unbounded multiplier.
        inputs[LEGS[0][2].index()].acceleration = Vector::X.scale(5.0);
        targets = [None; BONE_COUNT];
        skating.apply(&mut targets, &geometry, &inputs, &pose, frame(130));
        assert!(skating.0[0].locked.is_some());
        targets = [None; BONE_COUNT];
        skating.apply(&mut targets, &geometry, &inputs, &pose, frame(180));
        assert!(skating.0[0].locked.is_none());
    }

    #[test]
    fn skating_blocks_lock_and_speeds_release_under_high_angular_velocity() {
        let geometry = default_geometry();
        let mut skating = SkatingCorrection::default();
        let mut inputs = [InputSample::default(); BONE_COUNT];
        let mut pose = [BoneState::DEFAULT; BONE_COUNT];
        let [thigh, shin, foot] = LEGS[0];
        inputs[foot.index()].rotation_active = true;
        pose[thigh.index()] = BoneState::new(
            Point::new(0.0, 1.0, 0.0),
            Point::new(0.0, 0.4, 0.0),
            Rotation::IDENTITY,
        );
        pose[shin.index()].tail = Point::new(0.0, 0.07, 0.0);
        pose[foot.index()].angular_velocity = Vector::Y.scale(3.0);

        let mut targets = [None; BONE_COUNT];
        skating.apply(&mut targets, &geometry, &inputs, &pose, frame(0));
        skating.apply(&mut targets, &geometry, &inputs, &pose, frame(140));
        assert!(skating.0[0].locked.is_none());

        // Stationary foot locks cleanly after warmup, then releases within ~25 ms at > 4.5 rad/s.
        pose[foot.index()].angular_velocity = Vector::ZERO;
        skating.apply(&mut targets, &geometry, &inputs, &pose, frame(200));
        skating.apply(&mut targets, &geometry, &inputs, &pose, frame(330));
        assert!(skating.0[0].locked.is_some());

        pose[foot.index()].angular_velocity = Vector::Y.scale(5.0);
        targets = [None; BONE_COUNT];
        skating.apply(&mut targets, &geometry, &inputs, &pose, frame(340));
        assert!(skating.0[0].locked.is_some());
        targets = [None; BONE_COUNT];
        skating.apply(&mut targets, &geometry, &inputs, &pose, frame(365));
        assert!(skating.0[0].locked.is_none());
    }

    #[test]
    fn planted_active_foot_ignores_high_shin_angular_velocity() {
        let geometry = default_geometry();
        let mut skating = SkatingCorrection::default();
        let mut inputs = [InputSample::default(); BONE_COUNT];
        let mut pose = [BoneState::DEFAULT; BONE_COUNT];
        let [thigh, shin, foot] = LEGS[0];
        inputs[foot.index()].rotation_active = true;
        pose[thigh.index()] = BoneState::new(
            Point::new(0.0, 1.0, 0.0),
            Point::new(0.0, 0.4, 0.0),
            Rotation::IDENTITY,
        );
        pose[shin.index()].tail = Point::new(0.0, 0.07, 0.0);
        pose[shin.index()].angular_velocity = Vector::X.scale(3.5);
        pose[foot.index()].angular_velocity = Vector::ZERO;

        let mut targets = [None; BONE_COUNT];
        skating.apply(&mut targets, &geometry, &inputs, &pose, frame(0));
        skating.apply(&mut targets, &geometry, &inputs, &pose, frame(140));
        assert!(
            skating.0[0].locked.is_some(),
            "planted physical foot should lock despite shin angular velocity"
        );
    }

    #[test]
    fn skating_locked_heel_lift_anchors_planted_contact_point() {
        let geometry = default_geometry();
        let mut skating = SkatingCorrection::default();
        let mut inputs = [InputSample::default(); BONE_COUNT];
        let mut pose = [BoneState::DEFAULT; BONE_COUNT];
        let [thigh, shin, foot] = LEGS[0];
        inputs[foot.index()].rotation_active = true;
        pose[thigh.index()] = BoneState::new(
            Point::new(0.0, 1.0, 0.0),
            Point::new(0.0, 0.4, 0.0),
            Rotation::IDENTITY,
        );
        let ankle = Point::new(0.0, SkeletonProportions::DEFAULT.foot_distance, 0.0);
        pose[shin.index()].tail = ankle;
        pose[foot.index()] = BoneState::new(
            ankle,
            ankle + geometry[foot.index()].tail.into_space(),
            Rotation::IDENTITY,
        );

        let mut targets = [None; BONE_COUNT];
        skating.apply(&mut targets, &geometry, &inputs, &pose, frame(0));
        skating.apply(&mut targets, &geometry, &inputs, &pose, frame(120));
        let locked = skating.0[0].locked.expect("flat foot must lock");

        // Pitch foot down (heel lift) with low angular velocity while ankle stays flat in world XZ.
        let tilt = Rotation::from_axis_angle(Vector::X, -0.35);
        pose[foot.index()] = BoneState::new(
            ankle,
            ankle + tilt.rotate_vector(geometry[foot.index()].tail),
            tilt,
        );
        targets[shin.index()] = None;
        skating.apply(&mut targets, &geometry, &inputs, &pose, frame(122));
        let solved_ankle = targets[shin.index()].expect("locked ankle target");
        let planted_world = solved_ankle + tilt.rotate_vector(locked.local_contact);
        assert!(
            (planted_world - locked.world_anchor).project_xz().length() < 1e-5,
            "planted sole point skated during heel lift"
        );
        assert!(
            (solved_ankle.0[2] - ankle.0[2]).abs() > 0.01,
            "ankle target should arc to keep forefoot anchored"
        );
    }

    fn sole_pose(
        geometry: &[Geometry; BONE_COUNT],
        soles: [[f32; 3]; 2],
    ) -> [BoneState; BONE_COUNT] {
        let raised = Point::new(0.0, 1.0, 0.0);
        let mut bones = [BoneState::new(raised, raised, Rotation::IDENTITY); BONE_COUNT];
        for ([_, _, foot], [x, height, z]) in LEGS.into_iter().zip(soles) {
            let ankle = Point::new(x, height + SkeletonProportions::DEFAULT.foot_distance, z);
            let toe = ankle + geometry[foot.index()].tail.into_space();
            bones[foot.index()] = BoneState::new(ankle, toe, Rotation::IDENTITY);
        }
        bones
    }

    #[test]
    fn localizer_shares_opposing_sole_errors_but_preserves_common_travel() {
        let geometry = default_geometry();
        let inputs = [InputSample::default(); BONE_COUNT];
        let mut localizer = Localizer::default();
        let start = sole_pose(&geometry, [[-0.1, 0.0, 0.0], [0.1, 0.0, 0.0]]);
        localizer.travel(frame(0).at, 0.01, 0.0, &geometry, &inputs, &start);
        let moving = sole_pose(&geometry, [[-0.101, 0.0, 0.006], [0.101, 0.0, 0.006]]);
        let travel = localizer.travel(frame(10).at, 0.01, 0.0, &geometry, &inputs, &moving);
        assert!(travel.project_xz().distance(Vector::new(0.0, 0.0, -0.006)) < 1e-5);
    }

    #[test]
    fn localizer_rejects_a_sliding_sole_and_follows_the_other_through_height_jitter() {
        let geometry = default_geometry();
        let mut localizer = Localizer::default();
        let mut inputs = [InputSample::default(); BONE_COUNT];
        for [_, _, foot] in LEGS {
            inputs[foot.index()].rotation_active = true;
            inputs[foot.index()].acceleration_active = true;
        }
        let mut x = 0.0;
        for tick in 0..=200 {
            let slide = 0.001 * tick as f32;
            let jitter = if tick % 2 == 0 { 0.028 } else { 0.032 };
            let bones = sole_pose(
                &geometry,
                [[x - 0.1 - slide, 0.0, 0.0], [x + 0.1, jitter, 0.0]],
            );
            let travel =
                localizer.travel(frame(2 * tick).at, 0.002, 0.0, &geometry, &inputs, &bones);
            x += travel.0[0];
        }
        assert!(x.abs() < 0.01, "20 cm slide dragged the root {x} m");

        inputs[Bone::LeftFoot.index()].acceleration = Vector::Y.scale(12.0);
        let bones = sole_pose(&geometry, [[x - 0.3, 0.0, 0.0], [x + 0.099, 0.032, 0.0]]);
        let travel = localizer.travel(frame(402).at, 0.002, 0.0, &geometry, &inputs, &bones);
        assert!((travel.0[0] - 0.001).abs() < 1e-5);
    }

    #[test]
    fn localizer_waits_for_a_sliding_foot_to_settle_after_the_other_lifts() {
        let geometry = default_geometry();
        let inputs = [InputSample::default(); BONE_COUNT];
        let mut localizer = Localizer::default();
        let mut x = 0.0;
        let mut at_lift = 0.0;
        for tick in 0_u64..=60 {
            let slide = 0.004 * tick.min(40) as f32;
            let lift = if tick > 20 { 0.1 } else { 0.0 };
            let bones = sole_pose(
                &geometry,
                [[x - 0.1 - slide, 0.0, 0.0], [x + 0.1, lift, 0.0]],
            );
            x += localizer
                .travel(frame(10 * tick).at, 0.01, 0.0, &geometry, &inputs, &bones)
                .0[0];
            if tick == 20 {
                at_lift = x;
            }
        }
        assert!(
            (x - at_lift).abs() < 0.001,
            "root drift after lift: {} m",
            x - at_lift
        );
        let bones = sole_pose(&geometry, [[x - 0.265, 0.0, 0.0], [x + 0.1, 0.1, 0.0]]);
        let step = localizer.travel(frame(610).at, 0.01, 0.0, &geometry, &inputs, &bones);
        assert!((step.0[0] - 0.005).abs() < 1e-5);
    }

    #[test]
    fn localizer_reseeds_after_a_long_frame_without_losing_the_next_stride() {
        let geometry = default_geometry();
        let inputs = [InputSample::default(); BONE_COUNT];
        let mut localizer = Localizer::default();
        let mut step = |ms, dt, z| {
            let bones = sole_pose(&geometry, [[-0.1, 0.0, z], [0.1, 0.0, z]]);
            localizer
                .travel(frame(ms).at, dt, 0.0, &geometry, &inputs, &bones)
                .0[2]
        };
        step(0, 0.002, 0.0);
        assert!(step(250, 0.25, 0.3).abs() < 1e-5);
        assert!((step(252, 0.002, 0.302) + 0.002).abs() < 1e-5);
    }

    #[test]
    fn localizer_transfers_load_without_replaying_swing_or_tracker_loss() {
        let geometry = default_geometry();
        let mut localizer = Localizer::default();
        let mut inputs = [InputSample::default(); BONE_COUNT];
        let mut step = |ms, left, right, tracked| {
            inputs[Bone::RightFoot.index()].rotation_active = tracked;
            let bones = sole_pose(&geometry, [left, right]);
            localizer
                .travel(frame(ms).at, 0.01, 0.0, &geometry, &inputs, &bones)
                .0[0]
        };
        step(0, [-0.1, 0.0, 0.0], [0.1, 0.1, 0.0], true);
        let landing = step(10, [-0.106, 0.0, 0.0], [0.14, 0.0, 0.0], true);
        assert!((landing - 0.006).abs() < 1e-5);
        let transfer = step(20, [-0.08, 0.08, 0.0], [0.15, 0.0, 0.0], true);
        assert!((transfer + 0.004).abs() < 1e-5);
        let dropout = step(30, [-0.08, 0.08, 0.0], [0.12, 0.0, 0.0], false);
        assert!(dropout.abs() < 1e-5);
        let airborne = step(40, [-0.08, 0.08, 0.0], [0.13, 0.09, 0.0], false);
        assert!(airborne.abs() < 1e-5);
        let relanding = step(50, [-0.08, 0.08, 0.0], [0.16, 0.0, 0.0], false);
        assert!(relanding.abs() < 1e-5);
    }

    #[test]
    fn localizer_chair_sitting_triggers_seated_after_800ms() {
        let geometry = default_geometry();
        let mut localizer = Localizer::default();
        let inputs = [InputSample::default(); BONE_COUNT];
        let mut bones = [BoneState::DEFAULT; BONE_COUNT];
        // Upright spine + horizontal thighs hovering above floor.
        for bone in SPINE {
            bones[bone.index()] = BoneState::new(
                Point::new(0.0, 1.1, 0.0),
                Point::new(0.0, 0.6, 0.0),
                Rotation::IDENTITY,
            );
        }
        bones[Bone::Hip.index()].tail = Point::new(0.0, 0.6, 0.0);
        bones[Bone::UpperChest.index()].head = Point::new(0.0, 1.1, 0.0);
        for [thigh, shin, foot] in LEGS {
            bones[thigh.index()] = BoneState::new(
                Point::new(0.0, 0.6, 0.0),
                Point::new(0.0, 0.58, -0.4),
                Rotation::IDENTITY,
            );
            bones[shin.index()] = BoneState::new(
                Point::new(0.0, 0.58, -0.4),
                Point::new(0.0, 0.15, -0.4),
                Rotation::IDENTITY,
            );
            bones[foot.index()] = BoneState::new(
                Point::new(0.0, 0.15, -0.4),
                Point::new(0.0, 0.08, -0.5),
                Rotation::IDENTITY,
            );
        }
        let travel_0 = localizer.travel(frame(0).at, 0.002, 0.0, &geometry, &inputs, &bones);
        assert!(localizer.sitting_since.is_some());
        assert!(travel_0.0[1] <= 0.0);

        // Shift pelvis artificially during seated hold: after 800ms localizer locks hip_target.
        localizer.travel(frame(805).at, 0.002, 0.0, &geometry, &inputs, &bones);
        assert!(localizer.hip_target.is_some());
        bones[Bone::Hip.index()].tail = Point::new(0.0, 0.65, 0.25);
        let travel_seated = localizer.travel(frame(810).at, 0.002, 0.0, &geometry, &inputs, &bones);
        assert!((travel_seated.0[2] - (-0.25)).abs() < 1e-5);
    }

    #[test]
    fn localizer_supine_lying_does_not_trigger_seated_and_rolls_continuously() {
        let geometry = default_geometry();
        let mut localizer = Localizer::default();
        let mut inputs = [InputSample::default(); BONE_COUNT];
        let mut bones = [BoneState::DEFAULT; BONE_COUNT];
        let hip = Bone::Hip.index();
        let BoneCollider::Capsule { radius } = geometry[hip].collider else {
            panic!("expected capsule on hip");
        };

        // Lying supine along -Z at capsule height so Hip capsule sits horizontally on floor (y=0).
        let set_supine_roll = |bones: &mut [BoneState; BONE_COUNT], roll_rad: f32, hip_x: f32| {
            let supine_pitch: Orientation =
                Rotation::from_axis_angle(Vector::X, std::f32::consts::FRAC_PI_2);
            let rot: Orientation = Rotation::<
                dangofbt_domain::WorldSpace,
                dangofbt_domain::WorldSpace,
            >::from_axis_angle(Vector::Z, roll_rad)
                * supine_pitch;
            for bone in SPINE {
                let y = radius + 0.05;
                bones[bone.index()] = BoneState::new(
                    Point::new(hip_x, y, 0.45),
                    Point::new(hip_x, y, 0.05),
                    Rotation::IDENTITY,
                );
            }
            let hip_head = Point::new(hip_x, radius, 0.0);
            let hip_tail = hip_head + rot.rotate_vector(geometry[hip].tail);
            bones[hip] = BoneState::new(hip_head, hip_tail, rot);
            bones[Bone::UpperChest.index()].head = Point::new(hip_x, radius + 0.05, 0.45);
            for [thigh, shin, foot] in LEGS {
                bones[thigh.index()] = BoneState::new(
                    Point::new(hip_x, radius + 0.05, -0.1),
                    Point::new(hip_x, radius + 0.05, -0.5),
                    Rotation::IDENTITY,
                );
                bones[shin.index()] = BoneState::new(
                    Point::new(hip_x, radius + 0.05, -0.5),
                    Point::new(hip_x, radius + 0.05, -0.9),
                    Rotation::IDENTITY,
                );
                bones[foot.index()] = BoneState::new(
                    Point::new(hip_x, radius + 0.05, -0.9),
                    Point::new(hip_x, radius + 0.05, -1.0),
                    Rotation::IDENTITY,
                );
            }
        };

        for b in [Bone::Hip, Bone::UpperChest] {
            inputs[b.index()].rotation_active = true;
        }
        let mut total_x = 0.0;
        set_supine_roll(&mut bones, 0.0, total_x);
        localizer.travel(frame(0).at, 0.01, 0.0, &geometry, &inputs, &bones);
        assert!(localizer.sitting_since.is_none());

        // Past 800 ms supine lying must NOT trigger sitting_since or seated mode.
        let steps = 90;
        let target_angle = std::f32::consts::PI;
        for step in 1..=steps {
            let ms = step as u64 * 10;
            let theta = target_angle * (step as f32 / steps as f32);
            set_supine_roll(&mut bones, theta, total_x);
            let travel = localizer.travel(frame(ms).at, 0.01, 0.0, &geometry, &inputs, &bones);
            assert!(localizer.sitting_since.is_none());
            total_x += travel.0[0];
        }
        // Cumulative rolling displacement across 180 degrees matches r * pi in magnitude.
        let expected = radius * target_angle;
        assert!(
            (total_x.abs() - expected).abs() < 0.015,
            "expected cumulative rolling displacement ~{expected}, got {}",
            total_x.abs()
        );
    }

    #[test]
    fn skating_decays_smoothly_across_sixty_degree_torso_bend_without_snap() {
        let geometry = default_geometry();
        let mut skating = SkatingCorrection::default();
        let mut inputs = [InputSample::default(); BONE_COUNT];
        let mut pose = [BoneState::DEFAULT; BONE_COUNT];
        let foot_dist = SkeletonProportions::DEFAULT.foot_distance;

        for (side, [thigh, shin, foot]) in LEGS.into_iter().enumerate() {
            let x = if side == 0 { -0.10 } else { 0.10 };
            inputs[thigh.index()].rotation_active = true;
            inputs[shin.index()].rotation_active = true;
            inputs[foot.index()].rotation_active = true;
            inputs[foot.index()].acceleration_active = true;
            let ankle = Point::new(x, foot_dist, 0.0);
            pose[thigh.index()] = BoneState::new(
                Point::new(x, 0.90, 0.0),
                Point::new(x, 0.50, 0.0),
                Orientation::IDENTITY,
            );
            pose[shin.index()] =
                BoneState::new(Point::new(x, 0.50, 0.0), ankle, Orientation::IDENTITY);
            pose[foot.index()] = BoneState::new(
                ankle,
                ankle + Orientation::IDENTITY.rotate_vector(geometry[foot.index()].tail),
                Orientation::IDENTITY,
            );
        }
        pose[Bone::UpperChest.index()].rotation = Orientation::IDENTITY;
        pose[Bone::Head.index()].head = Point::new(0.0, 1.55, 0.0);
        pose[Bone::Hip.index()].tail = Point::new(0.0, 0.90, 0.0);

        for tick in 0..80 {
            let mut targets = [None; BONE_COUNT];
            skating.apply(&mut targets, &geometry, &inputs, &pose, frame(tick * 2));
        }
        assert!(skating.0[0].locked.is_some());

        pose[Bone::Head.index()].head = Point::new(0.0, 1.30, -0.25);
        for [thigh, shin, foot] in LEGS {
            let ankle = pose[shin.index()].tail + Vector::new(0.0, 0.0, -0.04);
            pose[thigh.index()] = BoneState::new(
                Point::new(ankle.0[0], 0.65, 0.30),
                Point::new(ankle.0[0], 0.50, -0.05),
                Orientation::IDENTITY,
            );
            pose[shin.index()] = BoneState::new(
                Point::new(ankle.0[0], 0.50, -0.05),
                ankle,
                Orientation::IDENTITY,
            );
            pose[foot.index()] = BoneState::new(
                ankle,
                ankle + Orientation::IDENTITY.rotate_vector(geometry[foot.index()].tail),
                Orientation::IDENTITY,
            );
        }
        // Verify offset actually built up to ~40 mm before torso bend begins.
        let mut pre_targets = [None; BONE_COUNT];
        skating.apply(&mut pre_targets, &geometry, &inputs, &pose, frame(160));
        let pre_offset_mm = (pre_targets[Bone::LeftLowerLeg.index()].unwrap()
            - pose[Bone::LeftLowerLeg.index()].tail)
            .length()
            * 1000.0;
        assert!(
            pre_offset_mm > 30.0,
            "expected >30 mm offset before bend, got {pre_offset_mm:.2} mm"
        );

        // Sudden single-frame jump to 59.9° vs 60.1° must produce nearly identical outputs.
        let mut s_below = skating.clone();
        let mut s_above = skating.clone();
        let mut p_below = pose;
        let mut p_above = pose;
        p_below[Bone::UpperChest.index()].rotation =
            Orientation::from_axis_angle(Vector::X, -59.9_f32.to_radians());
        p_above[Bone::UpperChest.index()].rotation =
            Orientation::from_axis_angle(Vector::X, -60.1_f32.to_radians());
        let mut t_below = [None; BONE_COUNT];
        let mut t_above = [None; BONE_COUNT];
        s_below.apply(&mut t_below, &geometry, &inputs, &p_below, frame(162));
        s_above.apply(&mut t_above, &geometry, &inputs, &p_above, frame(162));
        let gap_mm = (t_below[Bone::LeftLowerLeg.index()].unwrap()
            - t_above[Bone::LeftLowerLeg.index()].unwrap())
        .length()
            * 1000.0;
        assert!(
            gap_mm < 1.0,
            "59.9 deg vs 60.1 deg boundary must be continuous, gap={gap_mm:.2} mm"
        );

        // Chatter 60.1° -> 59.9° -> 0° after unlock must decay monotonically and never re-amplify.
        let mut prev_mag = (t_above[Bone::LeftLowerLeg.index()].unwrap()
            - p_above[Bone::LeftLowerLeg.index()].tail)
            .length();
        for (i, deg) in [59.9_f32, 0.0, 60.1, 0.0, 0.0, 0.0].into_iter().enumerate() {
            p_above[Bone::UpperChest.index()].rotation =
                Orientation::from_axis_angle(Vector::X, -deg.to_radians());
            let mut t = [None; BONE_COUNT];
            s_above.apply(
                &mut t,
                &geometry,
                &inputs,
                &p_above,
                frame(164 + i as u64 * 2),
            );
            let mag = t[Bone::LeftLowerLeg.index()].map_or(0.0, |p| {
                (p - p_above[Bone::LeftLowerLeg.index()].tail).length()
            });
            assert!(
                mag <= prev_mag + 1e-5,
                "post-unlock chatter re-amplified offset at step {i} ({deg} deg): {mag} > {prev_mag}"
            );
            prev_mag = mag;
        }

        // Smooth 200 deg/s bend past 60° decays cleanly with <3 mm/frame step.
        let mut prev_target = pre_targets[Bone::LeftLowerLeg.index()].unwrap();
        let mut max_step_mm = 0.0_f32;
        for step in 1..200 {
            let angle = (step as f32 / 175.0).clamp(0.0, 1.0) * 70.0_f32.to_radians();
            pose[Bone::UpperChest.index()].rotation =
                Orientation::from_axis_angle(Vector::X, -angle);
            let mut targets = [None; BONE_COUNT];
            skating.apply(
                &mut targets,
                &geometry,
                &inputs,
                &pose,
                frame(160 + step * 2),
            );
            let cur = targets[Bone::LeftLowerLeg.index()]
                .unwrap_or(pose[Bone::LeftLowerLeg.index()].tail);
            max_step_mm = max_step_mm.max((cur - prev_target).length() * 1000.0);
            prev_target = cur;
        }
        assert!(
            max_step_mm < 3.0,
            "60 deg torso bend must not snap skating offset, max_step={max_step_mm:.2} mm"
        );
        assert!(skating.0[0].locked.is_none());
    }

    #[test]
    fn skating_release_scales_catchup_with_foot_velocity_without_landing_whip() {
        let geometry = default_geometry();
        let inputs = tracked_feet();
        let run = |swing_speed_mps: f32| -> f32 {
            let mut skating = SkatingCorrection::default();
            for ms in (0_u64..=160).step_by(2) {
                let pose = stance(0.0, [0.0; 2]);
                let mut targets = [None; BONE_COUNT];
                skating.apply(&mut targets, &geometry, &inputs, &pose, frame(ms));
            }
            assert!(skating.0[0].locked.is_some());
            // Build a 5 cm offset smoothly and pause so pre-lift velocity settles to zero.
            for ms in (162_u64..=300).step_by(2) {
                let shift = 0.05 * ((ms - 160) as f32 / 80.0).min(1.0);
                let pose = stance(shift, [shift, shift]);
                let mut targets = [None; BONE_COUNT];
                skating.apply(&mut targets, &geometry, &inputs, &pose, frame(ms));
            }
            assert!(skating.0[0].locked.is_some());

            let mut ratio_after_40ms = None::<f32>;
            let mut unlocked_at = None::<(u64, f32)>;
            for ms in (302_u64..=460).step_by(2) {
                let t = (ms - 302) as f32 / 1000.0;
                let x = 0.05 + swing_speed_mps * t;
                let mut pose = stance(x, [x, 0.05]);
                pose[Bone::LeftLowerLeg.index()].tail.0[1] += 0.12;
                pose[Bone::LeftFoot.index()].head.0[1] += 0.12;
                pose[Bone::LeftFoot.index()].linear_velocity = Vector::X.scale(swing_speed_mps);
                let mut targets = [None; BONE_COUNT];
                skating.apply(&mut targets, &geometry, &inputs, &pose, frame(ms));
                if skating.0[0].locked.is_none() {
                    let (start, initial) =
                        *unlocked_at.get_or_insert((ms, skating.0[0].offset.length().max(1e-4)));
                    if ms == start + 40 {
                        ratio_after_40ms = Some(skating.0[0].offset.length() / initial);
                        break;
                    }
                }
            }
            ratio_after_40ms.expect("foot must unlock and sample residual at +40 ms")
        };

        let slow_remaining = run(0.02);
        let fast_remaining = run(0.90);
        assert!(
            fast_remaining < slow_remaining * 0.65,
            "fast step should release faster than stationary lift: fast={:.1} mm slow={:.1} mm",
            fast_remaining * 1000.0,
            slow_remaining * 1000.0
        );

        // Landing while a large residual offset remains must finish smoothing without a snap on relock.
        let mut land = SkatingCorrection::default();
        for ms in (0_u64..=160).step_by(2) {
            let mut targets = [None; BONE_COUNT];
            land.apply(
                &mut targets,
                &geometry,
                &inputs,
                &stance(0.0, [0.0; 2]),
                frame(ms),
            );
        }
        let mut prev_x = -0.1_f32;
        let mut max_step_mm = 0.0_f32;
        for ms in (162_u64..=420).step_by(2) {
            let mut pose = stance(0.08, [0.08, 0.0]);
            if (162..=204).contains(&ms) {
                pose[Bone::LeftLowerLeg.index()].tail.0[1] += 0.10;
                pose[Bone::LeftFoot.index()].head.0[1] += 0.10;
            }
            let mut targets = [None; BONE_COUNT];
            land.apply(&mut targets, &geometry, &inputs, &pose, frame(ms));
            let cur_x = targets[Bone::LeftLowerLeg.index()]
                .unwrap_or(pose[Bone::LeftLowerLeg.index()].tail)
                .0[0];
            if ms > 206 {
                max_step_mm = max_step_mm.max((cur_x - prev_x).abs() * 1000.0);
            }
            prev_x = cur_x;
        }
        assert!(
            land.0[0].locked.is_some(),
            "foot should relock after landing"
        );
        assert!(
            max_step_mm < 5.5,
            "landing relock snapped by {max_step_mm:.2} mm in one 2 ms frame"
        );
    }

    #[test]
    fn squat_single_foot_unlock_asian_squat_and_seated_slow_slide_behave_cleanly() {
        let geometry = default_geometry();
        let inputs = tracked_feet();
        let rad = f32::to_radians;
        let make_squat_pose =
            |ankles_z: [f32; 2], left_lift: f32, thigh_deg: f32, shin_deg: f32| {
                let mut pose = [BoneState::DEFAULT; BONE_COUNT];
                pose[Bone::UpperChest.index()].rotation = Orientation::IDENTITY;
                pose[Bone::Head.index()].head = Point::new(0.0, 1.05, 0.0);
                pose[Bone::Hip.index()].tail = Point::new(0.0, 0.50, 0.0);
                let t_rot = Orientation::from_axis_angle(Vector::X, rad(thigh_deg));
                let s_rot = Orientation::from_axis_angle(Vector::X, rad(shin_deg));
                for (side, [thigh, shin, foot]) in LEGS.into_iter().enumerate() {
                    let x = [-0.1, 0.1][side];
                    let lift = if side == 0 { left_lift } else { 0.0 };
                    let ankle = Point::new(
                        x,
                        SkeletonProportions::DEFAULT.foot_distance + lift,
                        ankles_z[side],
                    );
                    let knee = ankle + s_rot.rotate_vector(Vector::new(0.0, 0.43, 0.0));
                    let hip = knee + t_rot.rotate_vector(Vector::new(0.0, 0.42, 0.0));
                    pose[thigh.index()] = BoneState::new(hip, knee, t_rot);
                    pose[shin.index()] = BoneState::new(knee, ankle, s_rot);
                    pose[foot.index()] = BoneState::new(
                        ankle,
                        ankle + Orientation::IDENTITY.rotate_vector(geometry[foot.index()].tail),
                        Orientation::IDENTITY,
                    );
                }
                pose
            };

        // P1-1: 114-deg Asian squat stays locked and does not trigger seated_hug or collapse lift.
        let mut asian = SkatingCorrection::default();
        let mut asian_inputs = [InputSample::default(); BONE_COUNT];
        for [thigh, shin, _] in LEGS {
            asian_inputs[thigh.index()].rotation_active = true;
            asian_inputs[shin.index()].rotation_active = true;
            asian_inputs[shin.index()].acceleration_active = true;
        }
        for ms in (0_u64..=360).step_by(4) {
            let tick = SkatingFrame {
                dt: 0.004,
                ..frame(ms)
            };
            let u = (ms.saturating_sub(140) as f32 / 140.0).min(1.0);
            let pose = make_squat_pose([-0.05 * u, -0.05 * u], 0.0, 114.0 * u, -35.0 * u);
            // P1-5: 3.0 m/s^2 brisk shin acceleration without foot trackers stays locked in squat.
            let accel = if (220..=320).contains(&ms) { 3.0 } else { 0.0 };
            for [_, _, foot] in LEGS {
                asian_inputs[foot.index()].acceleration = Vector::Z.scale(accel);
            }
            let mut targets = [None; BONE_COUNT];
            asian.apply(&mut targets, &geometry, &asian_inputs, &pose, tick);
        }
        assert!(
            asian.0[0].locked.is_some() && asian.0[1].locked.is_some(),
            "114-deg Asian squat with 3.0 m/s^2 untracked shin accel must stay anchored"
        );

        // P1-2: deep squat with 120 mm offset -> lifting left foot must NOT snap right foot by 40 mm.
        let mut skating = SkatingCorrection::default();
        let mut prev_right_z = 0.0_f32;
        let mut max_right_step_mm = 0.0_f32;
        for ms in (0_u64..=520).step_by(4) {
            let tick = SkatingFrame {
                dt: 0.004,
                ..frame(ms)
            };
            let (z, lift) = if ms < 160 {
                ([0.0, 0.0], 0.0)
            } else if ms < 320 {
                let u = ((ms - 160) as f32 / 120.0).min(1.0);
                ([-0.12 * u, -0.12 * u], 0.0)
            } else {
                ([-0.12, -0.12], 0.12)
            };
            let pose = make_squat_pose(z, lift, 100.0, -35.0);
            let mut targets = [None; BONE_COUNT];
            skating.apply(&mut targets, &geometry, &inputs, &pose, tick);
            let rz = targets[Bone::RightLowerLeg.index()]
                .unwrap_or(pose[Bone::RightLowerLeg.index()].tail)
                .0[2];
            if ms > 320 {
                max_right_step_mm = max_right_step_mm.max((rz - prev_right_z).abs() * 1000.0);
            }
            prev_right_z = rz;
        }
        assert!(
            skating.0[0].locked.is_none() && skating.0[1].locked.is_some(),
            "left should unlock while right remains planted"
        );
        assert!(
            max_right_step_mm < 3.0,
            "lifting left foot snapped planted right foot by {max_right_step_mm:.2} mm in one frame"
        );

        // P1-4: seated in a chair (90 deg thighs, vertical shins), pulling left foot slowly back at
        // 4 cm/s for 1.5 s (60 mm) must release instead of sticking permanently at the old anchor.
        let mut chair = SkatingCorrection::default();
        for ms in (0_u64..=2000).step_by(4) {
            let tick = SkatingFrame {
                dt: 0.004,
                ..frame(ms)
            };
            let pull = if ms < 200 {
                0.0
            } else {
                (((ms - 200) as f32 / 1000.0) * 0.04).min(0.06)
            };
            let pose = make_squat_pose([pull, 0.0], 0.0, 90.0, 0.0);
            let mut targets = [None; BONE_COUNT];
            chair.apply(&mut targets, &geometry, &inputs, &pose, tick);
            if ms == 2000 {
                let left_raw = pose[Bone::LeftLowerLeg.index()].tail.0[2];
                let left_out = targets[Bone::LeftLowerLeg.index()].map_or(left_raw, |p| p.0[2]);
                assert!(
                    (left_out - left_raw).abs() < 0.025,
                    "slow seated foot pull stayed stuck: out={left_out:.4} raw={left_raw:.4}"
                );
            }
        }
    }

    #[test]
    fn skating_holds_wide_bilateral_sway_past_drag_limit_without_anchor_creep() {
        let geometry = default_geometry();
        let inputs = tracked_feet();
        // Cover both FK ankles dragging with the pelvis (+0.11 m) and FK ankles overshooting
        // opposite to the pelvis (-0.095 m, e.g. spine lean underestimated relative to legs).
        for (label, hip_peak, fk_peaks) in [
            ("drag_with_pelvis", 0.32_f32, [0.110_f32, 0.095]),
            ("overshoot_opposite", 0.22_f32, [-0.085_f32, -0.095]),
        ] {
            let mut skating = SkatingCorrection::default();
            for ms in (0_u64..=2400).step_by(2) {
                let sway = match ms {
                    0..=200 => 0.0,
                    201..=1100 => (ms - 200) as f32 / 900.0,
                    1101..=1400 => 1.0,
                    1401..=2200 => 1.0 - (ms - 1400) as f32 / 800.0,
                    _ => 0.0,
                };
                let pose = stance(hip_peak * sway, [fk_peaks[0] * sway, fk_peaks[1] * sway]);
                let mut targets = [None; BONE_COUNT];
                skating.apply(&mut targets, &geometry, &inputs, &pose, frame(ms));
                if ms >= 200 {
                    for (side, contact) in skating.0.iter().enumerate() {
                        assert!(
                            contact.locked.is_some(),
                            "{label}: side {side} unlocked during wide bilateral sway at ms={ms}"
                        );
                    }
                }
                if ms == 2400 {
                    for (side, [_, shin, _]) in LEGS.into_iter().enumerate() {
                        let solved = targets[shin.index()].expect("planted ankle after return");
                        let expected_x = [-0.1, 0.1][side];
                        assert!(
                            (solved.0[0] - expected_x).abs() < 0.001,
                            "{label}: side {side} anchor crept during wide sway: x={} vs {expected_x}",
                            solved.0[0]
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn skating_holds_asymmetric_sway_and_forward_bow_squat_without_anchor_creep() {
        let geometry = default_geometry();
        let inputs = tracked_feet();

        // 1. Asymmetric contralateral hip sway (left reach changes 3x less than right, FK error
        // reaches 110 mm > MAX_DRAG) with quiet foot IMUs stays locked and returns without creep.
        let mut asym = SkatingCorrection::default();
        for ms in (0_u64..=2400).step_by(2) {
            let sway = match ms {
                0..=200 => 0.0,
                201..=1100 => (ms - 200) as f32 / 900.0,
                1101..=1400 => 1.0,
                1401..=2200 => 1.0 - (ms - 1400) as f32 / 800.0,
                _ => 0.0,
            };
            let mut pose = stance(0.24 * sway, [0.110 * sway, 0.025 * sway]);
            pose[Bone::Head.index()].head = Point::new(0.28 * sway, 1.6, 0.0);
            pose[Bone::Hip.index()].tail = Point::new(0.24 * sway, 1.0, 0.0);
            let mut targets = [None; BONE_COUNT];
            asym.apply(&mut targets, &geometry, &inputs, &pose, frame(ms));
            if ms >= 200 {
                for (side, contact) in asym.0.iter().enumerate() {
                    assert!(
                        contact.locked.is_some(),
                        "asymmetric sway unlocked side {side} at ms={ms}"
                    );
                }
            }
            if ms == 2400 {
                for (side, [_, shin, _]) in LEGS.into_iter().enumerate() {
                    let solved = targets[shin.index()].expect("planted ankle after return");
                    let expected_x = [-0.1, 0.1][side];
                    assert!(
                        (solved.0[0] - expected_x).abs() < 0.001,
                        "asymmetric sway side {side} anchor crept: x={} vs {expected_x}",
                        solved.0[0]
                    );
                }
            }
        }

        // 2. Deep forward-leaning squat (UpperChest pitched ~70 deg -> torso_up_y ~ 0.34,
        // vertical shins, flat feet, quiet foot IMUs, FK error 120 mm > MAX_DRAG) stays locked
        // and preserves anchors without dragging drag_limit down to 80 mm.
        let mut squat = SkatingCorrection::default();
        for ms in (0_u64..=2600).step_by(2) {
            let depth = match ms {
                0..=200 => 0.0,
                201..=1100 => (ms - 200) as f32 / 900.0,
                1101..=1500 => 1.0,
                1501..=2400 => 1.0 - (ms - 1500) as f32 / 900.0,
                _ => 0.0,
            };
            let mut pose = [BoneState::DEFAULT; BONE_COUNT];
            let foot_y = SkeletonProportions::DEFAULT.foot_distance;
            let hip_y = 1.0 - 0.25 * depth;
            let hip_z = 0.14 * depth;
            let fk_z = 0.12 * depth;
            let pitch = -70.0_f32.to_radians() * depth;
            pose[Bone::UpperChest.index()].rotation = Rotation::from_axis_angle(Vector::X, pitch);
            pose[Bone::Head.index()].head =
                Point::new(0.0, hip_y + 0.6 * pitch.cos(), hip_z + 0.6 * pitch.sin());
            pose[Bone::Hip.index()].tail = Point::new(0.0, hip_y, hip_z);
            for (side, [thigh, shin, foot]) in LEGS.into_iter().enumerate() {
                let x = [-0.1, 0.1][side];
                let hip = Point::new(x, hip_y, hip_z);
                let ankle = Point::new(x, foot_y, fk_z);
                let knee = Point::new(x, foot_y + 0.41, fk_z - 0.12 * depth);
                pose[thigh.index()] = BoneState::new(hip, knee, Rotation::IDENTITY);
                pose[shin.index()] = BoneState::new(knee, ankle, Rotation::IDENTITY);
                pose[foot.index()].head = ankle;
                pose[foot.index()].rotation = Rotation::IDENTITY;
            }
            let mut targets = [None; BONE_COUNT];
            squat.apply(&mut targets, &geometry, &inputs, &pose, frame(ms));
            if ms >= 200 {
                for (side, contact) in squat.0.iter().enumerate() {
                    assert!(
                        contact.locked.is_some(),
                        "forward-bow squat unlocked side {side} at ms={ms}"
                    );
                }
            }
            if ms == 2600 {
                for (side, [_, shin, _]) in LEGS.into_iter().enumerate() {
                    let solved = targets[shin.index()].expect("planted ankle after squat return");
                    assert!(
                        solved.0[2].abs() < 0.002,
                        "forward-bow squat side {side} anchor crept: z={}",
                        solved.0[2]
                    );
                }
            }
        }
    }

    #[test]
    fn skating_relocks_returning_foot_during_active_sway_but_not_single_foot_slide() {
        let geometry = default_geometry();
        let inputs = tracked_feet();

        // 1. Active bilateral sway where right foot is unlocked mid-sway (FK > SLIDE_SPEED):
        // opposite foot is locked, leaning, and drifting in the same direction -> right re-locks.
        let mut sway_skating = SkatingCorrection::default();
        for ms in (0_u64..=1400).step_by(2) {
            let sway = ms.saturating_sub(200).min(1200) as f32 / 1200.0;
            let pose = stance(0.32 * sway, [0.110 * sway, 0.110 * sway]);
            if ms == 500 {
                sway_skating.0[1].clear_lock();
            }
            let mut targets = [None; BONE_COUNT];
            sway_skating.apply(&mut targets, &geometry, &inputs, &pose, frame(ms));
        }
        assert!(
            sway_skating.0[1].locked.is_some(),
            "returning foot with quiet IMU should re-lock during active bilateral sway"
        );

        // 2. Single-foot slide while opposite foot stays stationary after a lean: must NOT re-lock.
        let mut slide_skating = SkatingCorrection::default();
        for ms in (0_u64..=1200).step_by(2) {
            let lean = ms.saturating_sub(200).min(300) as f32 / 300.0;
            let slide = ms.saturating_sub(600) as f32 * 0.00012;
            let pose = stance(0.14 * lean, [0.05 * lean, 0.05 * lean + slide]);
            if ms == 620 {
                slide_skating.0[1].clear_lock();
            }
            let mut targets = [None; BONE_COUNT];
            slide_skating.apply(&mut targets, &geometry, &inputs, &pose, frame(ms));
            if ms >= 700 {
                assert!(
                    slide_skating.0[1].locked.is_none(),
                    "actively sliding single foot falsely re-locked at ms={ms}"
                );
            }
        }

        // 3. Asymmetric parallel slide with stationary pelvis (0.07 & 0.15 m/s, mismatch > 40 mm
        // before MAX_DRAG) and quiet foot IMUs must release instead of latching under sway_hold.
        let mut parallel_skating = SkatingCorrection::default();
        for ms in (0_u64..=1200).step_by(2) {
            let t = ms.saturating_sub(200) as f32 * 0.001;
            let pose = stance(0.0, [0.07 * t, 0.15 * t]);
            let mut targets = [None; BONE_COUNT];
            parallel_skating.apply(&mut targets, &geometry, &inputs, &pose, frame(ms));
        }
        assert!(
            parallel_skating.0[1].locked.is_none(),
            "faster sliding foot under stationary pelvis stayed falsely locked"
        );
    }

    #[test]
    fn skating_holds_six_point_bilateral_sway_and_deep_bow_without_false_slide_lock() {
        let geometry = default_geometry();
        let mut shin_only = [InputSample::default(); BONE_COUNT];
        for [thigh, shin, _] in LEGS {
            shin_only[thigh.index()].rotation_active = true;
            shin_only[shin.index()].rotation_active = true;
            shin_only[shin.index()].acceleration_active = true;
        }

        // 1. Wide bilateral sway (> MAX_DRAG = 80 mm) on 6-point (no foot IMUs) holds anchors.
        let mut sway_skating = SkatingCorrection::default();
        for ms in (0_u64..=2400).step_by(2) {
            let sway = match ms {
                0..=200 => 0.0,
                201..=1100 => (ms - 200) as f32 / 900.0,
                1101..=1400 => 1.0,
                1401..=2200 => 1.0 - (ms - 1400) as f32 / 800.0,
                _ => 0.0,
            };
            let mut pose = stance(0.28 * sway, [0.115 * sway, 0.105 * sway]);
            for [_, shin, _] in LEGS {
                pose[shin.index()].angular_velocity = Vector::Z.scale(0.35);
            }
            let mut targets = [None; BONE_COUNT];
            sway_skating.apply(&mut targets, &geometry, &shin_only, &pose, frame(ms));
            if ms >= 200 {
                for (side, contact) in sway_skating.0.iter().enumerate() {
                    assert!(
                        contact.locked.is_some(),
                        "6-point bilateral sway unlocked side {side} at ms={ms}"
                    );
                }
            }
            if ms == 2400 {
                for (side, [_, shin, _]) in LEGS.into_iter().enumerate() {
                    let solved = targets[shin.index()].expect("planted ankle after 6-point sway");
                    let expected_x = [-0.1, 0.1][side];
                    assert!(
                        (solved.0[0] - expected_x).abs() < 0.001,
                        "6-point sway side {side} anchor crept: x={} vs {expected_x}",
                        solved.0[0]
                    );
                }
            }
        }

        // 2. Deep 85-deg forward desk bow (chest_up_y ~ 0.09, vertical legs, FK error 110 mm)
        // on 6-point IMUs stays anchored without hitting MAX_DRAG unlock snap.
        let mut bow_skating = SkatingCorrection::default();
        for ms in (0_u64..=2600).step_by(2) {
            let depth = match ms {
                0..=200 => 0.0,
                201..=1100 => (ms - 200) as f32 / 900.0,
                1101..=1500 => 1.0,
                1501..=2400 => 1.0 - (ms - 1500) as f32 / 900.0,
                _ => 0.0,
            };
            let mut pose = [BoneState::DEFAULT; BONE_COUNT];
            let foot_y = SkeletonProportions::DEFAULT.foot_distance;
            let hip_z = 0.22 * depth;
            let fk_z = 0.11 * depth;
            let pitch = -85.0_f32.to_radians() * depth;
            pose[Bone::UpperChest.index()].rotation = Rotation::from_axis_angle(Vector::X, pitch);
            pose[Bone::Head.index()].head =
                Point::new(0.0, 1.0 + 0.6 * pitch.cos(), hip_z + 0.6 * pitch.sin());
            pose[Bone::Hip.index()].tail = Point::new(0.0, 1.0, hip_z);
            for (side, [thigh, shin, foot]) in LEGS.into_iter().enumerate() {
                let x = [-0.1, 0.1][side];
                let hip = Point::new(x, 1.0, hip_z);
                let ankle = Point::new(x, foot_y, fk_z);
                let knee = hip.lerp(ankle, 0.5);
                pose[thigh.index()] = BoneState::new(hip, knee, Rotation::IDENTITY);
                pose[shin.index()] = BoneState::new(knee, ankle, Rotation::IDENTITY);
                pose[foot.index()].head = ankle;
                pose[foot.index()].rotation = Rotation::IDENTITY;
            }
            let mut targets = [None; BONE_COUNT];
            bow_skating.apply(&mut targets, &geometry, &shin_only, &pose, frame(ms));
            if ms >= 200 {
                for (side, contact) in bow_skating.0.iter().enumerate() {
                    assert!(
                        contact.locked.is_some(),
                        "6-point 85-deg bow unlocked side {side} at ms={ms}"
                    );
                }
            }
            if ms == 2600 {
                for (side, [_, shin, _]) in LEGS.into_iter().enumerate() {
                    let solved = targets[shin.index()].expect("planted ankle after 85-deg bow");
                    assert!(
                        solved.0[2].abs() < 0.002,
                        "6-point bow side {side} anchor crept: z={}",
                        solved.0[2]
                    );
                }
            }
        }

        // 3. Returning foot re-locks during active 6-point bilateral sway.
        let mut relock = SkatingCorrection::default();
        for ms in (0_u64..=1400).step_by(2) {
            let sway = ms.saturating_sub(200).min(1200) as f32 / 1200.0;
            let pose = stance(0.30 * sway, [0.105 * sway, 0.105 * sway]);
            if ms == 500 {
                relock.0[1].clear_lock();
            }
            let mut targets = [None; BONE_COUNT];
            relock.apply(&mut targets, &geometry, &shin_only, &pose, frame(ms));
        }
        assert!(
            relock.0[1].locked.is_some(),
            "returning quiet shin foot should re-lock during 6-point bilateral sway"
        );

        // 4. Negative guards on 6-point: fast shin swing (> 1.5 rad/s) and stationary-pelvis
        // single-foot slide must NOT falsely stay locked past MAX_DRAG.
        let mut slide = SkatingCorrection::default();
        for ms in (0_u64..=1100).step_by(2) {
            let d = ms.saturating_sub(300) as f32 * 0.0001;
            let pose = stance(0.0, [-d, 0.0]);
            let mut targets = [None; BONE_COUNT];
            slide.apply(&mut targets, &geometry, &shin_only, &pose, frame(ms));
            if ms >= 1000 {
                let left = Bone::LeftLowerLeg.index();
                assert!(targets[left].is_none_or(|p| p.distance(pose[left].tail) < 0.002));
            }
        }
        let mut swing = SkatingCorrection::default();
        let mut max_swing_offset = 0.0_f32;
        for ms in (0_u64..=1100).step_by(2) {
            let u = ms.saturating_sub(200) as f32 / 900.0;
            let mut pose = stance(0.28 * u, [0.14 * u, 0.14 * u]);
            if ms >= 200 {
                for [_, shin, _] in LEGS {
                    pose[shin.index()].angular_velocity = Vector::X.scale(2.5);
                }
            }
            let mut targets = [None; BONE_COUNT];
            swing.apply(&mut targets, &geometry, &shin_only, &pose, frame(ms));
            if let Some(target) = targets[LEGS[0][1].index()] {
                max_swing_offset =
                    max_swing_offset.max((target - pose[LEGS[0][1].index()].tail).length());
            }
        }
        assert!(
            max_swing_offset <= MAX_DRAG + 1e-5,
            "fast shin swing (> 1.5 rad/s) latched 6-point bilateral_sway: offset={max_swing_offset:.4}"
        );
        // Fast shin swing also must not trigger 6-point sway_relock.
        let mut swing_relock = SkatingCorrection::default();
        for ms in (0_u64..=1400).step_by(2) {
            let sway = ms.saturating_sub(200).min(1200) as f32 / 1200.0;
            let mut pose = stance(0.30 * sway, [0.105 * sway, 0.105 * sway]);
            if ms >= 500 {
                pose[LEGS[1][1].index()].angular_velocity = Vector::X.scale(2.5);
            }
            if ms == 500 {
                swing_relock.0[1].clear_lock();
            }
            let mut targets = [None; BONE_COUNT];
            swing_relock.apply(&mut targets, &geometry, &shin_only, &pose, frame(ms));
        }
        assert!(
            swing_relock.0[1].locked.is_none(),
            "fast swinging shin must not re-lock via 6-point sway_relock"
        );
    }
}

#[cfg(test)]
mod attitude_tests {
    use dangofbt_domain::SkeletonProportions;

    use super::*;

    #[test]
    fn foot_plant_and_toe_snap_adjust_only_an_untracked_foot() {
        let geometry = Bone::ALL.map(|b| Geometry::new(SkeletonProportions::DEFAULT, b));
        let [_, shin, foot] = LEGS[0];
        let mut inputs = [InputSample::default(); BONE_COUNT];
        let mut bones = [BoneState::DEFAULT; BONE_COUNT];
        let i = foot.index();
        let ankle = Point::new(0.0, SkeletonProportions::DEFAULT.foot_distance, 0.0);
        let slope = Orientation::from_axis_angle(Vector::X, 0.3);
        bones[shin.index()] =
            BoneState::new(ankle + Vector::Y.scale(0.5), ankle, Orientation::IDENTITY);
        bones[i] = BoneState::new(ankle, ankle + slope.rotate_vector(geometry[i].tail), slope);
        bones[i].length = geometry[i].length;
        inputs[i].rotation = slope;
        let mut options = SkeletonOptions {
            toe_snap: false,
            ..SkeletonOptions::default()
        };
        let planted = foot_attitude(&geometry, &inputs, &bones, 0.0, shin, foot, &options)
            .expect("near-floor foot plants");
        assert!(planted.angle_between(Orientation::IDENTITY) < 1e-6);

        options.foot_plant = false;
        options.toe_snap = true;
        let sample_ankle = Point::new(0.0, 1.0, 0.0);
        let sample_foot = BoneState::new(
            sample_ankle,
            sample_ankle + slope.rotate_vector(geometry[i].tail),
            slope,
        );
        let sole_drop = sample_ankle.0[1]
            - geometry[i]
                .collider
                .lowest_contact(&sample_foot, geometry[i].tail)
                .min_y;
        let raised_ankle = Point::new(0.0, sole_drop + geometry[i].length.0, 0.0);
        bones[i] = BoneState::new(
            raised_ankle,
            raised_ankle + slope.rotate_vector(geometry[i].tail),
            slope,
        );
        bones[i].length = geometry[i].length;
        let tipped = foot_attitude(&geometry, &inputs, &bones, 0.0, shin, foot, &options)
            .expect("raised ankle tilts the foot");
        assert!(tipped.angle_between(Orientation::from_axis_angle(Vector::X, -0.50)) < 1e-6);

        inputs[i].rotation_active = true;
        assert_eq!(
            foot_attitude(&geometry, &inputs, &bones, 0.0, shin, foot, &options),
            None
        );
    }

    #[test]
    fn foot_plant_uses_smoothstep_height_falloff() {
        let geometry = Bone::ALL.map(|b| Geometry::new(SkeletonProportions::DEFAULT, b));
        let [_, shin, foot] = LEGS[0];
        let mut inputs = [InputSample::default(); BONE_COUNT];
        let mut bones = [BoneState::DEFAULT; BONE_COUNT];
        let i = foot.index();
        let slope = Orientation::from_axis_angle(Vector::X, 0.4);
        inputs[i].rotation = slope;
        let options = SkeletonOptions {
            toe_snap: false,
            ..SkeletonOptions::default()
        };
        let mut eval_at_sole_height = |sole_h: f32| {
            let sample_ankle = Point::new(0.0, 1.0, 0.0);
            let sample_foot = BoneState::new(
                sample_ankle,
                sample_ankle + slope.rotate_vector(geometry[i].tail),
                slope,
            );
            let sole_drop = sample_ankle.0[1]
                - geometry[i]
                    .collider
                    .lowest_contact(&sample_foot, geometry[i].tail)
                    .min_y;
            let ankle = Point::new(0.0, sole_drop + sole_h, 0.0);
            bones[shin.index()] =
                BoneState::new(ankle + Vector::Y.scale(0.5), ankle, Orientation::IDENTITY);
            bones[i] = BoneState::new(ankle, ankle + slope.rotate_vector(geometry[i].tail), slope);
            bones[i].length = geometry[i].length;
            let out = foot_attitude(&geometry, &inputs, &bones, 0.0, shin, foot, &options);
            out.map_or(0.4, |rot| rot.angle_between(Orientation::IDENTITY))
        };

        // At 0.02 m (t = 0.2), smoothstep keeps weight at 0.896 vs linear 0.8 -> closer to flat (0).
        let rem_2cm = eval_at_sole_height(0.02);
        assert!((rem_2cm - 0.4 * (1.0 - 0.896)).abs() < 1e-3);
        // At 0.05 m (t = 0.5), smoothstep weight is 0.5.
        let rem_5cm = eval_at_sole_height(0.05);
        assert!((rem_5cm - 0.2).abs() < 1e-3);
        // At 0.08 m (t = 0.8), smoothstep eases out faster (weight 0.104 vs linear 0.2).
        let rem_8cm = eval_at_sole_height(0.08);
        assert!((rem_8cm - 0.4 * (1.0 - 0.104)).abs() < 1e-3);
    }

    #[test]
    fn foot_attitude_keeps_near_floor_squat_and_side_lunge_feet_flat() {
        let geometry = Bone::ALL.map(|b| Geometry::new(SkeletonProportions::DEFAULT, b));
        let [_, shin, foot] = LEGS[1];
        let mut inputs = [InputSample::default(); BONE_COUNT];
        let mut bones = [BoneState::DEFAULT; BONE_COUNT];
        let i = foot.index();
        let options = SkeletonOptions::default();

        // Squat with 3 cm floor-height discrepancy: toe_snap must stay quiet while foot_plant dominates.
        let shin_squat = Orientation::from_axis_angle(Vector::X, (-30.0_f32).to_radians());
        inputs[i].rotation = shin_squat;
        let sample_ankle = Point::new(0.0, 1.0, 0.0);
        let sample_foot = BoneState::new(
            sample_ankle,
            sample_ankle + shin_squat.rotate_vector(geometry[i].tail),
            shin_squat,
        );
        let sole_drop = sample_ankle.0[1]
            - geometry[i]
                .collider
                .lowest_contact(&sample_foot, geometry[i].tail)
                .min_y;
        let ankle = Point::new(0.0, sole_drop + 0.03, 0.0);
        bones[shin.index()] = BoneState::new(
            ankle
                + shin_squat
                    .rotate_vector(geometry[shin.index()].tail)
                    .scale(-1.0),
            ankle,
            shin_squat,
        );
        bones[i] = BoneState::new(
            ankle,
            ankle + shin_squat.rotate_vector(geometry[i].tail),
            shin_squat,
        );
        bones[i].length = geometry[i].length;
        let out = foot_attitude(&geometry, &inputs, &bones, 0.0, shin, foot, &options)
            .expect("near-floor squat foot should plant");
        assert!(
            out.angle_between(Orientation::IDENTITY).to_degrees() < 8.0,
            "near-floor squat foot should stay nearly flat, got {} deg",
            out.angle_between(Orientation::IDENTITY).to_degrees()
        );

        // Wide side-lunge (55° lateral shin abduction) resting on floor must plant 100% flat.
        let shin_side = Orientation::from_axis_angle(Vector::Z, 55.0_f32.to_radians());
        inputs[i].rotation = shin_side;
        let side_ankle = Point::new(0.0, SkeletonProportions::DEFAULT.foot_distance, 0.0);
        bones[shin.index()] = BoneState::new(
            side_ankle
                + shin_side
                    .rotate_vector(geometry[shin.index()].tail)
                    .scale(-1.0),
            side_ankle,
            shin_side,
        );
        bones[i] = BoneState::new(
            side_ankle,
            side_ankle + shin_side.rotate_vector(geometry[i].tail),
            shin_side,
        );
        bones[i].length = geometry[i].length;
        let planted_side = foot_attitude(&geometry, &inputs, &bones, 0.0, shin, foot, &options)
            .expect("grounded side-lunge foot should plant");
        assert!(
            planted_side
                .angle_between(Orientation::IDENTITY)
                .to_degrees()
                < 0.1,
            "grounded side-lunge foot should plant flat, got {} deg",
            planted_side
                .angle_between(Orientation::IDENTITY)
                .to_degrees()
        );
    }

    #[test]
    fn separate_feet_pushes_overlapping_standing_feet_apart_and_skips_exceptions() {
        let geometry = Bone::ALL.map(|b| Geometry::new(SkeletonProportions::DEFAULT, b));
        let hip_yaw = Orientation::from_axis_angle(Vector::Y, 45.0_f32.to_radians());
        let hip_right = hip_yaw.rotate_vector(Vector::X);
        let hip_fwd = Vector::Y.cross(hip_right).normalize_or_zero();
        let make_bones =
            |sep: f32, forward_offset: f32, thigh_dir: Vector<dangofbt_domain::WorldSpace>| {
                let mut bones = [BoneState::DEFAULT; BONE_COUNT];
                bones[Bone::Hip.index()].rotation = hip_yaw;
                let l_hip = Point::ORIGIN + hip_right.scale(-0.115);
                let r_hip = Point::ORIGIN + hip_right.scale(0.115);
                bones[Bone::LeftUpperLeg.index()] =
                    BoneState::new(l_hip, l_hip + thigh_dir.scale(0.4), hip_yaw);
                bones[Bone::RightUpperLeg.index()] =
                    BoneState::new(r_hip, r_hip + thigh_dir.scale(0.4), hip_yaw);
                let l_ankle = Point::new(0.0, 0.07, 0.0) + hip_right.scale(-0.5 * sep);
                let r_ankle = Point::new(0.0, 0.07, 0.0)
                    + hip_right.scale(0.5 * sep)
                    + hip_fwd.scale(forward_offset);
                bones[Bone::LeftLowerLeg.index()] =
                    BoneState::new(l_ankle + Vector::Y.scale(0.43), l_ankle, hip_yaw);
                bones[Bone::RightLowerLeg.index()] =
                    BoneState::new(r_ankle + Vector::Y.scale(0.43), r_ankle, hip_yaw);
                bones[Bone::LeftFoot.index()] = BoneState::new(
                    l_ankle,
                    l_ankle + hip_yaw.rotate_vector(geometry[Bone::LeftFoot.index()].tail),
                    hip_yaw,
                );
                bones[Bone::RightFoot.index()] = BoneState::new(
                    r_ankle,
                    r_ankle + hip_yaw.rotate_vector(geometry[Bone::RightFoot.index()].tail),
                    hip_yaw,
                );
                bones
            };

        let foot_half_x = match geometry[Bone::LeftFoot.index()].collider {
            BoneCollider::FootObb { half_extents, .. } => half_extents.0[0],
            _ => panic!("expected FootObb"),
        };

        // Standing overlapping feet at 45 deg yaw separate to >= 2 * foot_half_x.
        let down = Vector::new(0.0, -1.0, 0.0);
        let bones = make_bones(0.02, 0.0, down);
        let mut targets = [None; BONE_COUNT];
        separate_feet(&mut targets, [false, false], &geometry, &bones);
        let l_out = targets[Bone::LeftLowerLeg.index()].expect("left foot separated");
        let r_out = targets[Bone::RightLowerLeg.index()].expect("right foot separated");
        let sep_after = (r_out - l_out).dot(hip_right);
        assert!(
            sep_after >= 2.0 * foot_half_x - 1e-4,
            "expected sep >= {}, got {sep_after}",
            2.0 * foot_half_x
        );

        // Deep intentional crossing (sep = -0.08), sitting, stepped (dz = 0.20), and 6DoF locked stay untouched.
        for (sep, fwd, thigh_dir, locked) in [
            (-0.08, 0.0, down, [false, false]),
            (0.02, 0.0, Vector::new(0.0, -0.2, -0.98), [false, false]),
            (0.02, 0.20, down, [false, false]),
            (0.02, 0.0, down, [true, false]),
        ] {
            let b = make_bones(sep, fwd, thigh_dir);
            let mut t = [None; BONE_COUNT];
            separate_feet(&mut t, locked, &geometry, &b);
            assert_eq!(t[Bone::LeftLowerLeg.index()], None);
            assert_eq!(t[Bone::RightLowerLeg.index()], None);
        }
    }

    #[test]
    fn separate_feet_fades_smoothly_across_fore_aft_and_vertical_cutoffs() {
        let geometry = Bone::ALL.map(|b| Geometry::new(SkeletonProportions::DEFAULT, b));
        let make_bones = |dy: f32, fwd: f32| {
            let mut bones = [BoneState::DEFAULT; BONE_COUNT];
            bones[Bone::Hip.index()].rotation = Orientation::IDENTITY;
            let l_hip = Point::new(-0.115, 0.9, 0.0);
            let r_hip = Point::new(0.115, 0.9, 0.0);
            bones[Bone::LeftUpperLeg.index()] =
                BoneState::new(l_hip, Point::new(-0.05, 0.5, 0.0), Orientation::IDENTITY);
            bones[Bone::RightUpperLeg.index()] =
                BoneState::new(r_hip, Point::new(0.05, 0.5, 0.0), Orientation::IDENTITY);
            let l_ankle = Point::new(-0.01, 0.07, 0.0);
            let r_ankle = Point::new(0.01, 0.07 + dy, -fwd);
            bones[Bone::LeftLowerLeg.index()] = BoneState::new(
                l_ankle + Vector::Y.scale(0.43),
                l_ankle,
                Orientation::IDENTITY,
            );
            bones[Bone::RightLowerLeg.index()] = BoneState::new(
                r_ankle + Vector::Y.scale(0.43),
                r_ankle,
                Orientation::IDENTITY,
            );
            bones[Bone::LeftFoot.index()] = BoneState::new(
                l_ankle,
                l_ankle
                    + Orientation::IDENTITY.rotate_vector(geometry[Bone::LeftFoot.index()].tail),
                Orientation::IDENTITY,
            );
            bones[Bone::RightFoot.index()] = BoneState::new(
                r_ankle,
                r_ankle
                    + Orientation::IDENTITY.rotate_vector(geometry[Bone::RightFoot.index()].tail),
                Orientation::IDENTITY,
            );
            bones
        };
        let push_at = |dy: f32, fwd: f32| {
            let bones = make_bones(dy, fwd);
            let mut targets = [None; BONE_COUNT];
            separate_feet(&mut targets, [false, false], &geometry, &bones);
            targets[Bone::RightLowerLeg.index()].map_or(0.0, |p| {
                p.0[0] - bones[Bone::RightLowerLeg.index()].tail.0[0]
            })
        };

        // Monotonic smooth fade across fwd in [0.11..0.15] and dy in [0.09..0.13].
        let mut prev = push_at(0.0, 0.11);
        assert!(
            prev > 0.01,
            "expected separation inside envelope, got {prev}"
        );
        for step in 1..=8 {
            let fwd = 0.11 + step as f32 * 0.005;
            let cur = push_at(0.0, fwd);
            assert!(
                cur <= prev + 1e-6,
                "non-monotonic fwd fade at {fwd}: {cur} > {prev}"
            );
            assert!(
                prev - cur < 0.008,
                "cliff in fwd fade at {fwd}: drop={}",
                prev - cur
            );
            prev = cur;
        }
        assert_eq!(prev, 0.0);

        let mut prev_dy = push_at(0.09, 0.0);
        for step in 1..=8 {
            let dy = 0.09 + step as f32 * 0.005;
            let cur = push_at(dy, 0.0);
            assert!(
                cur <= prev_dy + 1e-6,
                "non-monotonic dy fade at {dy}: {cur} > {prev_dy}"
            );
            assert!(
                prev_dy - cur < 0.008,
                "cliff in dy fade at {dy}: drop={}",
                prev_dy - cur
            );
            prev_dy = cur;
        }
        assert_eq!(prev_dy, 0.0);
    }
}
