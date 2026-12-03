use std::time::Duration;

use slimevr_domain::{BONE_COUNT, Bone, BoneState, MonoTime, Point, PoseTime, Vector};

use super::input::InputSample;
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

#[derive(Debug)]
pub(super) struct Localizer {
    pub(super) root: Option<Position>,
    planted: Option<(Bone, Position)>,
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
                )
        };
        let mut lowest = None::<(f32, Displacement)>;
        let mut planted = None::<(Bone, Position, f32)>;
        for part in Bone::ALL {
            let i = part.index();
            if !inputs[i].rotation_active && !torso_and_legs(part) {
                continue;
            }
            let tail = bones[i].tail;
            let height = tail.0[1] - floor;
            let acceleration = inputs[i].acceleration;
            if lowest.is_none_or(|(previous, _)| height < previous) {
                lowest = Some((height, acceleration));
            }
            let strength = acceleration.length_sq();
            if grounded(height, acceleration) && planted.is_none_or(|(_, _, best)| strength < best)
            {
                planted = Some((part, tail, strength));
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
        let sitting = LEGS.into_iter().all(|[thigh, _, _]| {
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
            let target = self.hip_target.get_or_insert(current_hip);
            target.0[1] -= lowest.map_or(0.0, |(height, _)| height.min(0.0));
            *target - current_hip
        } else {
            self.hip_target = Some(current_hip);
            let height = lowest.map_or(0.0, |(height, _)| height);
            if use_floor {
                let horizontal = if let Some((part, tail, _)) = planted {
                    let target = if let Some((previous, target)) =
                        self.planted.filter(|(old, _)| *old == part)
                    {
                        (previous, target)
                    } else {
                        (part, tail)
                    };
                    self.planted = Some(target);
                    (target.1 - tail).project_xz()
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
                self.planted = planted.map(|(part, point, _)| (part, point));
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
    let ankle_height = foot_state.head.0[1] - floor;
    let ankle_down = -(ankle.tail - ankle.head).normalize_or_zero().0[1].min(0.0);
    let input = inputs[foot.index()].rotation;
    let mut rotation = input;
    if options.foot_plant {
        let ratio =
            (1.0 - (ankle_height / 0.1).clamp(0.0, 1.0)) * remap(ankle_down, 0.35, 0.63, 0.0, 1.0);
        if ratio > 0.0 {
            rotation = rotation.slerp(rotation.euler_heading().into_space(), ratio);
        }
    }
    let length = foot_state.length.0;
    if options.toe_snap && length > 0.0 {
        let floor_ratio = (ankle_height / length).clamp(0.0, 1.0);
        let range_ratio = ((ankle_height - length) / (1.64 * length)).clamp(0.0, 1.0);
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
    inputs: &[InputSample; BONE_COUNT],
    bones: &[BoneState; BONE_COUNT],
    floor: f32,
) {
    for [_, shin, foot] in LEGS {
        let index = shin.index();
        let target = targets[index].unwrap_or(bones[index].tail);
        let lowest = std::iter::once(foot)
            .chain(foot.children().iter().copied())
            .filter(|bone| inputs[bone.index()].rotation_active)
            .fold(target.0[1], |y, bone| {
                let i = bone.index();
                y.min(targets[i].unwrap_or(bones[i].tail).0[1])
            });
        if lowest < floor {
            targets[index] = Some(target + Vector::Y.scale(floor - lowest));
        }
    }
}

#[derive(Debug, Default)]
struct SkateContact {
    locked: Option<Position>,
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
                bones[foot_index].angular_velocity.length()
            } else {
                bones[shin.index()].angular_velocity.length()
            };
            let should_lock = position.0[1] - floor <= 0.065 * hysteresis
                && inputs[foot_index].acceleration.length() <= threshold * hysteresis
                && ang_speed <= ANGULAR_VEL_LOCK_THRESHOLD * hysteresis;

            if let Some(locked) = &mut contact.locked {
                locked.0[1] = position.0[1];
                let delta = position - *locked;
                let d = delta.length();
                if d > offset_limit {
                    *locked = *locked + delta.scale((d - offset_limit) / d);
                }
            }

            let old_lock = contact.locked;
            if should_lock != old_lock.is_some() {
                if should_lock {
                    let started = *contact.locking_since.get_or_insert(time);
                    contact.unlocking_since = None;
                    if elapsed(time, started) > lock_warmup {
                        contact.locked = Some(position);
                        contact.locking_since = None;
                    }
                } else {
                    let started = *contact.unlocking_since.get_or_insert(time);
                    contact.locking_since = None;
                    let fast_release = position.0[1] - floor > 0.09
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
                let speed = bones[foot_index].linear_velocity.project_xz().length();
                let duration_speed = 2.0 * (elapsed(time, *start) / 0.7).min(1.0);
                let remaining = length - (speed + duration_speed) * distance * dt.min(1.0);
                if remaining > 0.001 {
                    *offset = offset.scale(remaining / length);
                } else {
                    contact.release = None;
                }
            }
            if let Some(locked) = old_lock.filter(|_| contact.locked.is_none()) {
                let existing_offset = contact.release.map_or(Vector::ZERO, |(_, offset)| offset);
                contact.release = Some((time, (locked - position).project_xz() + existing_offset));
            }
            let offset = contact.release.map(|(_, offset)| offset);
            if contact.locked.is_some() || offset.is_some() {
                targets[shin.index()] =
                    Some(contact.locked.unwrap_or(position) + offset.unwrap_or(Vector::ZERO));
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
    use slimevr_domain::Rotation;

    use super::*;

    fn frame(ms: u64) -> SkatingFrame {
        SkatingFrame {
            at: PoseTime(MonoTime::from_elapsed(Duration::from_millis(ms))),
            dt: 0.002,
            floor: 0.0,
            strength: 0.5,
        }
    }

    #[test]
    fn floor_clip_raises_ankle_for_active_child_only() {
        let mut targets = [None; BONE_COUNT];
        let mut inputs = [InputSample::default(); BONE_COUNT];
        let mut pose = [BoneState::DEFAULT; BONE_COUNT];
        let [_, shin, foot] = LEGS[0];
        let toe = foot.children()[0];
        pose[shin.index()].tail = Point::new(0.1, 0.05, 0.0);
        pose[foot.index()].tail = Point::new(0.1, -0.08, -0.1);
        pose[toe.index()].tail = Point::new(0.1, -0.1, -0.12);
        floor_clip(&mut targets, &inputs, &pose, 0.0);
        assert_eq!(targets[shin.index()], None);
        inputs[foot.index()].rotation_active = true;
        floor_clip(&mut targets, &inputs, &pose, 0.0);
        assert_eq!(targets[shin.index()], Some(Point::new(0.1, 0.13, 0.0)));
        targets[shin.index()] = None;
        inputs[toe.index()].rotation_active = true;
        floor_clip(&mut targets, &inputs, &pose, 0.0);
        assert_eq!(targets[shin.index()], Some(Point::new(0.1, 0.15, 0.0)));
    }

    #[test]
    fn skating_uses_pose_time_warmup_and_eases_release() {
        let mut skating = SkatingCorrection::default();
        let mut inputs = [InputSample::default(); BONE_COUNT];
        let mut pose = [BoneState::DEFAULT; BONE_COUNT];
        let [thigh, shin, foot] = LEGS[0];
        pose[thigh.index()] = BoneState::new(
            Point::new(0.0, 1.0, 0.0),
            Point::new(0.0, 0.4, 0.0),
            Rotation::IDENTITY,
        );
        pose[shin.index()].tail = Point::new(0.0, 0.02, 0.0);
        let i = shin.index();
        let mut targets = [None; BONE_COUNT];
        for time in [0, 100] {
            skating.apply(&mut targets, &inputs, &pose, frame(time));
            assert_eq!(targets[i], None);
        }
        skating.apply(&mut targets, &inputs, &pose, frame(116));
        assert_eq!(targets[i], Some(pose[i].tail));
        pose[i].tail.0[0] = 0.075;
        targets[i] = None;
        skating.apply(&mut targets, &inputs, &pose, frame(118));
        assert_eq!(targets[i], Some(Point::new(0.0, 0.02, 0.0)));
        inputs[foot.index()].acceleration = Vector::X.scale(50.0);
        targets[i] = None;
        skating.apply(&mut targets, &inputs, &pose, frame(120));
        targets[i] = None;
        skating.apply(&mut targets, &inputs, &pose, frame(162));
        assert!(skating.0[0].locked.is_none());
        assert!((targets[i].expect("release starts from last lock").0[0]).abs() < 1e-6);
        targets[i] = None;
        skating.apply(&mut targets, &inputs, &pose, frame(224));
        assert!(targets[i].expect("release still smoothing").0[0] > 0.0);
    }

    #[test]
    fn skating_does_not_lock_when_lying_flat() {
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
            skating.apply(&mut targets, &inputs, &pose, frame(time));
            assert_eq!(targets[shin.index()], None);
        }
    }

    #[test]
    fn skating_uses_higher_threshold_without_foot_acceleration() {
        let mut inputs = [InputSample::default(); BONE_COUNT];
        let mut pose = [BoneState::DEFAULT; BONE_COUNT];
        let [thigh, shin, foot] = LEGS[0];
        pose[thigh.index()] = BoneState::new(
            Point::new(0.0, 1.0, 0.0),
            Point::new(0.0, 0.4, 0.0),
            Rotation::IDENTITY,
        );
        pose[shin.index()].tail = Point::new(0.0, 0.02, 0.0);
        inputs[foot.index()].acceleration = Vector::X.scale(1.15);

        let mut without_accel = SkatingCorrection::default();
        let mut with_accel = SkatingCorrection::default();
        let mut targets = [None; BONE_COUNT];
        for time in [0, 116] {
            inputs[foot.index()].acceleration_active = false;
            without_accel.apply(&mut targets, &inputs, &pose, frame(time));
            inputs[foot.index()].acceleration_active = true;
            with_accel.apply(&mut targets, &inputs, &pose, frame(time));
        }

        assert!(without_accel.0[0].locked.is_some());
        assert!(with_accel.0[0].locked.is_none());
    }

    #[test]
    fn skating_resets_debounce_timers_after_transient_glitches() {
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
        pose[shin.index()].tail = Point::new(0.0, 0.02, 0.0);
        skating.apply(&mut targets, &inputs, &pose, frame(0));
        pose[shin.index()].tail = Point::new(0.0, 0.20, 0.0);
        skating.apply(&mut targets, &inputs, &pose, frame(10));
        // Touching down at t=500ms for one frame must NOT bypass lock_warmup (115ms).
        pose[shin.index()].tail = Point::new(0.0, 0.02, 0.0);
        skating.apply(&mut targets, &inputs, &pose, frame(500));
        assert!(skating.0[0].locked.is_none());

        // Stay grounded past lock_warmup to lock.
        skating.apply(&mut targets, &inputs, &pose, frame(620));
        assert!(skating.0[0].locked.is_some());

        // Single accel spike at t=700ms followed by rest must clear unlocking_since.
        inputs[foot.index()].acceleration = Vector::X.scale(10.0);
        skating.apply(&mut targets, &inputs, &pose, frame(700));
        inputs[foot.index()].acceleration = Vector::ZERO;
        skating.apply(&mut targets, &inputs, &pose, frame(710));
        // Another single-frame spike at t=1000ms must NOT instantly unlock.
        inputs[foot.index()].acceleration = Vector::X.scale(10.0);
        skating.apply(&mut targets, &inputs, &pose, frame(1000));
        assert!(skating.0[0].locked.is_some());
    }

    #[test]
    fn skating_clamps_com_distance_multiplier_when_support_foot_is_under_com() {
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
        pose[LEGS[0][1].index()].tail = Point::new(0.005, 0.02, 0.0);
        pose[LEGS[1][1].index()].tail = Point::new(0.50, 0.02, 0.0);
        let mut targets = [None; BONE_COUNT];
        skating.apply(&mut targets, &inputs, &pose, frame(0));
        skating.apply(&mut targets, &inputs, &pose, frame(120));
        assert!(skating.0[0].locked.is_some());

        // A 5.0 m/s^2 lift must unlock the support foot instead of being pinned by an unbounded multiplier.
        inputs[LEGS[0][2].index()].acceleration = Vector::X.scale(5.0);
        skating.apply(&mut targets, &inputs, &pose, frame(130));
        skating.apply(&mut targets, &inputs, &pose, frame(180));
        assert!(skating.0[0].locked.is_none());
    }

    #[test]
    fn skating_blocks_lock_and_speeds_release_under_high_angular_velocity() {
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
        pose[shin.index()].tail = Point::new(0.0, 0.02, 0.0);
        pose[foot.index()].angular_velocity = Vector::Y.scale(3.0);

        let mut targets = [None; BONE_COUNT];
        skating.apply(&mut targets, &inputs, &pose, frame(0));
        skating.apply(&mut targets, &inputs, &pose, frame(140));
        assert!(skating.0[0].locked.is_none());

        // Stationary foot locks cleanly after warmup, then releases within ~25 ms at > 4.5 rad/s.
        pose[foot.index()].angular_velocity = Vector::ZERO;
        skating.apply(&mut targets, &inputs, &pose, frame(200));
        skating.apply(&mut targets, &inputs, &pose, frame(330));
        assert!(skating.0[0].locked.is_some());

        pose[foot.index()].angular_velocity = Vector::Y.scale(5.0);
        skating.apply(&mut targets, &inputs, &pose, frame(340));
        skating.apply(&mut targets, &inputs, &pose, frame(365));
        assert!(skating.0[0].locked.is_none());
    }

    #[test]
    fn planted_active_foot_ignores_high_shin_angular_velocity() {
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
        pose[shin.index()].tail = Point::new(0.0, 0.02, 0.0);
        pose[shin.index()].angular_velocity = Vector::X.scale(3.5);
        pose[foot.index()].angular_velocity = Vector::ZERO;

        let mut targets = [None; BONE_COUNT];
        skating.apply(&mut targets, &inputs, &pose, frame(0));
        skating.apply(&mut targets, &inputs, &pose, frame(140));
        assert!(
            skating.0[0].locked.is_some(),
            "planted physical foot should lock despite shin angular velocity"
        );
    }
}

#[cfg(test)]
mod attitude_tests {
    use super::*;

    #[test]
    fn foot_plant_and_toe_snap_adjust_only_an_untracked_foot() {
        let [_, shin, foot] = LEGS[0];
        let mut inputs = [InputSample::default(); BONE_COUNT];
        let mut bones = [BoneState::DEFAULT; BONE_COUNT];
        let i = foot.index();
        let ankle = Point::ORIGIN;
        let slope = Orientation::from_axis_angle(Vector::X, 0.3);
        bones[shin.index()] =
            BoneState::new(ankle + Vector::Y.scale(0.5), ankle, Orientation::IDENTITY);
        bones[i] = BoneState::new(ankle, ankle + Vector::Z.scale(-0.12), slope);
        inputs[i].rotation = slope;
        let mut options = SkeletonOptions {
            toe_snap: false,
            ..SkeletonOptions::default()
        };
        let planted = foot_attitude(&inputs, &bones, 0.0, shin, foot, &options)
            .expect("near-floor foot plants");
        assert!(planted.angle_between(Orientation::IDENTITY) < 1e-6);

        options.foot_plant = false;
        options.toe_snap = true;
        bones[i].head.0[1] = 0.12;
        let tipped = foot_attitude(&inputs, &bones, 0.0, shin, foot, &options)
            .expect("raised ankle tilts the foot");
        assert!(tipped.angle_between(Orientation::from_axis_angle(Vector::X, -0.8)) < 1e-6);

        inputs[i].rotation_active = true;
        assert_eq!(
            foot_attitude(&inputs, &bones, 0.0, shin, foot, &options),
            None
        );
    }
}
