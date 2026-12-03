use std::time::Duration;

use slimevr_domain::{BONE_COUNT, Bone, BoneSpace, BoneState, MonoTime, Point, PoseTime, Vector};

use super::input::InputSample;
use super::kinematics::Geometry;
use super::{
    Displacement, LEGS, LocalRotation, Orientation, Position, SPINE, SkeletonOptions, Targets,
    remap,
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

#[derive(Debug, Clone, Copy)]
struct PlantedContact {
    bone: Bone,
    local_contact: Vector<BoneSpace>,
    world_anchor: Position,
}

#[derive(Debug)]
pub(super) struct Localizer {
    pub(super) root: Option<Position>,
    planted: Option<PlantedContact>,
    velocity: Displacement,
    sitting_since: Option<MonoTime>,
    hip_target: Option<Position>,
}

impl Default for Localizer {
    fn default() -> Self {
        Self {
            root: None,
            planted: None,
            velocity: Vector::ZERO,
            sitting_since: None,
            hip_target: None,
        }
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
        let torso_and_legs = |bone| {
            SPINE.contains(&bone)
                || matches!(
                    bone,
                    Bone::LeftUpperLeg
                        | Bone::RightUpperLeg
                        | Bone::LeftLowerLeg
                        | Bone::RightLowerLeg
                        | Bone::LeftFoot
                        | Bone::RightFoot
                )
        };
        let mut lowest = None::<(f32, Displacement)>;
        let mut planted = None::<(Bone, super::colliders::FloorContact, f32)>;
        for part in Bone::ALL {
            let i = part.index();
            if !inputs[i].rotation_active && !torso_and_legs(part) {
                continue;
            }
            let contact = geometry[i]
                .collider
                .lowest_contact(&bones[i], geometry[i].tail);
            let height = contact.min_y - floor;
            let acceleration = inputs[i].acceleration;
            if lowest.is_none_or(|(previous, _)| height < previous) {
                lowest = Some((height, acceleration));
            }
            let strength = acceleration.length_sq();
            if grounded(height, acceleration) && planted.is_none_or(|(_, _, best)| strength < best)
            {
                planted = Some((part, contact, strength));
            }
        }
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
        let use_floor = (sitting && !seated)
            || (acceleration.0[1] < 8.0
                && lowest.is_some_and(|(height, accel)| grounded(height, accel)));
        let use_velocity = !seated && !use_floor;
        let current_hip = bones[Bone::Hip.index()].tail;
        let travel = if seated {
            self.planted = None;
            let target = self.hip_target.get_or_insert(current_hip);
            target.0[1] -= lowest.map_or(0.0, |(height, _)| height.min(0.0));
            *target - current_hip
        } else {
            self.hip_target = Some(current_hip);
            let height = lowest.map_or(0.0, |(height, _)| height);
            if use_floor {
                let horizontal = if let Some((part, contact, _)) = planted {
                    if let Some(prev) = self.planted.filter(|old| old.bone == part) {
                        let moved_prev = bones[part.index()].head
                            + bones[part.index()]
                                .rotation
                                .rotate_vector(prev.local_contact);
                        let horizontal = (prev.world_anchor - moved_prev).project_xz();
                        self.planted = Some(PlantedContact {
                            bone: part,
                            local_contact: contact.local_contact,
                            world_anchor: contact.world_contact + horizontal,
                        });
                        horizontal
                    } else {
                        self.planted = Some(PlantedContact {
                            bone: part,
                            local_contact: contact.local_contact,
                            world_anchor: contact.world_contact,
                        });
                        Vector::ZERO
                    }
                } else {
                    self.planted = None;
                    Vector::ZERO
                };
                let vertical = if height > 0.0 {
                    (-1.5 * dt).max(-height)
                } else {
                    (2.75 * dt).min(-height)
                };
                horizontal + Vector::Y.scale(vertical * (height.abs() * 15.0).max(0.6))
            } else {
                self.planted = None;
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

fn grounded(height: f32, acceleration: Displacement) -> bool {
    height <= 0.03 && acceleration.0[1] < 7.8 && acceleration.length_sq() < 81.0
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
    let input = inputs[foot.index()].rotation;
    let mut rotation = input;
    if options.foot_plant {
        let ratio =
            (1.0 - (sole_height / 0.1).clamp(0.0, 1.0)) * remap(ankle_down, 0.35, 0.63, 0.0, 1.0);
        if ratio > 0.0 {
            rotation = rotation.slerp(rotation.euler_heading().into_space(), ratio);
        }
    }
    let length = foot_state.length.0;
    if options.toe_snap && length > 0.0 {
        let floor_ratio = (sole_height / length).clamp(0.0, 1.0);
        let range_ratio = ((sole_height - length) / (1.64 * length)).clamp(0.0, 1.0);
        let ratio = (1.0 - range_ratio) * floor_ratio * remap(ankle_down, 0.75, 0.94, 0.0, 1.0);
        if ratio > 0.0 {
            let pitch = LocalRotation::from_axis_angle(Vector::X, -0.8);
            let target: Orientation = (rotation.euler_heading() * pitch).into_space();
            rotation = rotation.slerp(target, ratio);
        }
    }
    (rotation != input).then_some(rotation)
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

#[derive(Debug, Clone, Copy)]
struct LockedFootContact {
    local_contact: Vector<BoneSpace>,
    world_anchor: Position,
}

#[derive(Debug, Default)]
struct SkateContact {
    locked: Option<LockedFootContact>,
    locking_since: Option<MonoTime>,
    unlocking_since: Option<MonoTime>,
    release: Option<(MonoTime, Displacement)>,
}

const ANKLE_MULTIPLIER: f32 = 1.25;
const ANGULAR_VEL_LOCK_THRESHOLD: f32 = 2.2;
const ANGULAR_VEL_FAST_RELEASE: f32 = 4.5;

#[derive(Debug, Default)]
pub(super) struct SkatingCorrection([SkateContact; 2]);

/// Shared frame parameters for both skating correction targets.
pub(super) struct SkatingFrame {
    pub(super) at: PoseTime,
    pub(super) dt: f32,
    pub(super) floor: f32,
    pub(super) strength: f32,
}

impl SkatingCorrection {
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
        let offset_limit = remap(strength, 0.0, 1.0, 0.12, 0.20);
        let accel_threshold = remap(strength, 0.0, 1.0, 0.5, 1.5);
        let lock_warmup = remap(strength, 0.0, 1.0, 0.150, 0.080);
        let release_warmup = remap(strength, 0.0, 1.0, 0.030, 0.050);
        let com = center_of_mass(bones);
        let positions =
            LEGS.map(|[_, shin, _]| targets[shin.index()].unwrap_or(bones[shin.index()].tail));
        let distances = positions.map(|position| (position - com).project_xz().length() * 1.5);
        let average = (distances[0] + distances[1]) * 0.5;
        for (side, [thigh, shin, foot]) in LEGS.into_iter().enumerate() {
            let contact = &mut self.0[side];
            let position = positions[side];
            let thigh = &bones[thigh.index()];
            let shin_bone = &bones[shin.index()];
            let thigh_y = (thigh.tail - thigh.head).normalize_or_zero().0[1];
            let shin_y = (shin_bone.tail - shin_bone.head).normalize_or_zero().0[1];
            if thigh_y > -0.4 && shin_y > -0.4 {
                contact.locked = None;
                contact.locking_since = None;
                contact.unlocking_since = None;
                contact.release = None;
                continue;
            }
            let foot_index = foot.index();
            let foot_geo = &geometry[foot_index];
            let foot_bone = &bones[foot_index];
            let foot_contact = foot_geo.collider.lowest_contact(foot_bone, foot_geo.tail);
            let current_world_contact =
                position + foot_bone.rotation.rotate_vector(foot_contact.local_contact);
            let sole_height = current_world_contact.0[1] - floor;

            let lift = remap(thigh_y, -0.85, 0.4, 1.0, 0.0);
            let distance_multiplier = if distances[side] > 0.0 {
                ((1.0 + average) * (average / distances[side])).min(3.0)
            } else {
                1.0
            };
            let ankle_multiplier = if inputs[foot_index].acceleration_active {
                1.0
            } else {
                ANKLE_MULTIPLIER
            };
            let threshold = accel_threshold * distance_multiplier * lift * ankle_multiplier;
            let hysteresis = if contact.locked.is_some() { 1.1 } else { 1.0 };
            let ang_speed = if inputs[foot_index].rotation_active {
                foot_bone.angular_velocity.length()
            } else {
                shin_bone.angular_velocity.length()
            };
            let should_lock = sole_height <= 0.065 * hysteresis
                && inputs[foot_index].acceleration.length() <= threshold * hysteresis
                && ang_speed <= ANGULAR_VEL_LOCK_THRESHOLD * hysteresis;

            if let Some(lock) = &mut contact.locked {
                let current_anchor =
                    position + foot_bone.rotation.rotate_vector(lock.local_contact);
                let delta = (current_anchor - lock.world_anchor).project_xz();
                let d = delta.length();
                if d > offset_limit {
                    lock.world_anchor = lock.world_anchor + delta.scale((d - offset_limit) / d);
                }
            }

            let old_lock = contact.locked;
            if should_lock != old_lock.is_some() {
                if should_lock {
                    let started = *contact.locking_since.get_or_insert(time);
                    contact.unlocking_since = None;
                    if elapsed(time, started) > lock_warmup {
                        contact.locked = Some(LockedFootContact {
                            local_contact: foot_contact.local_contact,
                            world_anchor: current_world_contact,
                        });
                        contact.locking_since = None;
                    }
                } else {
                    let started = *contact.unlocking_since.get_or_insert(time);
                    contact.locking_since = None;
                    let fast_release = sole_height > 0.09
                        || inputs[foot_index].acceleration.length() > threshold * 2.5
                        || ang_speed > ANGULAR_VEL_FAST_RELEASE;
                    let effective_warmup = if fast_release {
                        release_warmup * 0.5
                    } else {
                        release_warmup
                    };
                    if elapsed(time, started) > effective_warmup {
                        contact.locked = None;
                        contact.unlocking_since = None;
                    }
                }
            } else {
                contact.locking_since = None;
                contact.unlocking_since = None;
            }

            if let Some((start, offset)) = &mut contact.release {
                let length = offset.length();
                let distance = remap(length, 0.01, 0.1, 0.05, 1.0);
                let speed = foot_bone.linear_velocity.project_xz().length();
                let duration_speed = 2.0 * (elapsed(time, *start) / 0.7).min(1.0);
                let remaining = length - (speed + duration_speed) * distance * dt.min(1.0);
                if remaining > 0.001 {
                    *offset = offset.scale(remaining / length);
                } else {
                    contact.release = None;
                }
            }
            if let Some(locked) = old_lock.filter(|_| contact.locked.is_none()) {
                let current_anchor =
                    position + foot_bone.rotation.rotate_vector(locked.local_contact);
                let lock_shift = (locked.world_anchor - current_anchor).project_xz();
                let existing_offset = contact.release.map_or(Vector::ZERO, |(_, offset)| offset);
                contact.release = Some((time, lock_shift + existing_offset));
            }
            let offset = contact.release.map(|(_, offset)| offset);
            if contact.locked.is_some() || offset.is_some() {
                let base_pos = if let Some(lock) = contact.locked {
                    let current_anchor =
                        position + foot_bone.rotation.rotate_vector(lock.local_contact);
                    position + (lock.world_anchor - current_anchor).project_xz()
                } else {
                    position
                };
                targets[shin.index()] = Some(base_pos + offset.unwrap_or(Vector::ZERO));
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
    use slimevr_domain::{Rotation, SkeletonProportions};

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
        assert!((targets[i].expect("release starts from last lock").0[0]).abs() < 1e-6);
        targets[i] = None;
        skating.apply(&mut targets, &geometry, &inputs, &pose, frame(224));
        assert!(targets[i].expect("release still smoothing").0[0] > 0.0);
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
        inputs[foot.index()].acceleration = Vector::X.scale(1.15);

        let mut without_accel = SkatingCorrection::default();
        let mut with_accel = SkatingCorrection::default();
        let mut targets = [None; BONE_COUNT];
        for time in [0, 116] {
            inputs[foot.index()].acceleration_active = false;
            without_accel.apply(&mut targets, &geometry, &inputs, &pose, frame(time));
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
        skating.apply(&mut targets, &geometry, &inputs, &pose, frame(700));
        inputs[foot.index()].acceleration = Vector::ZERO;
        skating.apply(&mut targets, &geometry, &inputs, &pose, frame(710));
        // Another single-frame spike at t=1000ms must NOT instantly unlock.
        inputs[foot.index()].acceleration = Vector::X.scale(10.0);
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
        skating.apply(&mut targets, &geometry, &inputs, &pose, frame(130));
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
        skating.apply(&mut targets, &geometry, &inputs, &pose, frame(340));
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
            let rot: Orientation =
                Rotation::<slimevr_domain::WorldSpace, slimevr_domain::WorldSpace>::from_axis_angle(
                    Vector::Z,
                    roll_rad,
                ) * supine_pitch;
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
}

#[cfg(test)]
mod attitude_tests {
    use slimevr_domain::SkeletonProportions;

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
        assert!(tipped.angle_between(Orientation::from_axis_angle(Vector::X, -0.8)) < 1e-6);

        inputs[i].rotation_active = true;
        assert_eq!(
            foot_attitude(&geometry, &inputs, &bones, 0.0, shin, foot, &options),
            None
        );
    }
}
