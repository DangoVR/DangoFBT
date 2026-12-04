use std::time::Duration;

use slimevr_domain::{
    ActiveStatus, Angle, Bone, BoneSide, BoneSpace, CaptureTime, RawRotation, Rotation, WorldSpace,
};

use crate::TrackerCalibration;

type Orientation = Rotation<BoneSpace, WorldSpace>;

/// An active tracker available to the moving branch of Stay Aligned.
#[derive(Debug, Clone, Copy)]
pub struct YawNeighbor {
    pub bone: Bone,
    pub status: ActiveStatus,
    pub calibrated_world: Orientation,
    pub age: Duration,
}

/// Motion classification from the tracker, including its captured resting reference.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum YawMotion {
    Resting(Orientation),
    StartedRotating,
    #[default]
    Rotating,
}

/// Mirrored outward yaw offsets for the legs in a calibrated relaxed pose.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct RelaxedPose {
    pub upper_leg: Angle,
    pub lower_leg: Angle,
    pub foot: Angle,
}

/// `None` disables correction while moving in the corresponding pose.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RelaxedPoses {
    pub standing: Option<RelaxedPose>,
    pub sitting: Option<RelaxedPose>,
    pub flat: Option<RelaxedPose>,
    pub kneeling: Option<RelaxedPose>,
}

impl Default for RelaxedPoses {
    fn default() -> Self {
        Self {
            standing: None,
            sitting: None,
            flat: None,
            kneeling: Some(RelaxedPose::default()),
        }
    }
}

/// Context used to score each yaw candidate against a calibrated tracker observation.
#[derive(Debug, Clone, Copy, Default)]
pub struct YawObservation {
    pub bone: Option<Bone>,
    pub motion: YawMotion,
    pub calibration: TrackerCalibration,
    pub poses: RelaxedPoses,
    pub pause_centering_when_not_upright: bool,
}

/// Per-tracker Stay Aligned yaw correction, sampled on the capture clock.
#[derive(Debug, Default)]
pub struct StayAlignedTrackerState {
    last_distinct_raw: Option<(CaptureTime, RawRotation)>,
    accumulated_yaw_rad: f32,
    active_posture: Option<Posture>,
    pending_posture: Option<(Posture, CaptureTime)>,
}

impl StayAlignedTrackerState {
    /// Maximum elapsed interval credited per update, preventing sleep time from accumulating.
    pub const MAX_DELTA_TIME: Duration = Duration::from_millis(500);
    const POSTURE_SWITCH_HOLD: Duration = Duration::from_millis(150);

    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Updates an unbound, already aligned rotation using the supplied body yaw observations.
    /// Use [`Self::on_observation`] when the tracker's mounting, motion or role is known.
    pub fn on_raw_rotation<'a>(
        &mut self,
        captured_at: CaptureTime,
        raw: RawRotation,
        rate_rad_per_s: f32,
        neighbors: impl FnOnce() -> &'a [YawNeighbor],
    ) -> f32 {
        let Some(elapsed) = self.advance(captured_at, raw) else {
            return self.accumulated_yaw_rad;
        };
        let budget = rate_rad_per_s * elapsed.as_secs_f32();
        if budget == 0.0 {
            return self.accumulated_yaw_rad;
        }
        let mut center = CircularMean::default();
        for neighbor in neighbors() {
            let freshness = neighbor_freshness(neighbor.status, neighbor.age);
            let weight = center_weight(neighbor.bone) * freshness;
            if weight > 0.0 && has_yaw(neighbor.calibrated_world) {
                center.add(tracker_yaw(neighbor.calibrated_world), weight);
            }
        }
        if let Some(yaw) = center.angle() {
            let attitude = raw.attitude().into_space();
            if !has_yaw(attitude) {
                return self.accumulated_yaw_rad;
            }
            self.choose(budget, |candidate| {
                2.0 * residual(yaw - tracker_yaw(yaw_rotation(candidate) * attitude))
            });
        }
        self.accumulated_yaw_rad
    }

    /// Evaluates each distinct raw value against `rate_rad_per_s * min(dt, MAX_DELTA_TIME)`,
    /// scoring zero and both signed steps on their own fully calibrated rotations.
    /// Neighbor snapshots are only read while rotating.
    pub fn on_observation<'a>(
        &mut self,
        captured_at: CaptureTime,
        raw: RawRotation,
        rate_rad_per_s: f32,
        observation: YawObservation,
        neighbors: impl FnOnce() -> &'a [YawNeighbor],
    ) -> f32 {
        if let Some(elapsed) = self.advance(captured_at, raw) {
            let budget = rate_rad_per_s * elapsed.as_secs_f32();
            if budget != 0.0 {
                self.correct_at(Some(captured_at), raw, budget, observation, neighbors);
            }
        }
        self.accumulated_yaw_rad
    }

    fn advance(&mut self, at: CaptureTime, raw: RawRotation) -> Option<Duration> {
        let Some((previous_at, previous_raw)) = self.last_distinct_raw else {
            self.last_distinct_raw = Some((at, raw));
            return None;
        };
        if !raw.is_distinct_from(previous_raw) {
            return None;
        }
        self.last_distinct_raw = Some((at, raw));
        let gap = at.0.checked_since(previous_at.0)?;
        (!gap.is_zero()).then(|| gap.min(Self::MAX_DELTA_TIME))
    }

    #[cfg_attr(
        not(test),
        allow(dead_code, reason = "unit tests invoke correct without capture clock")
    )]
    fn correct<'a>(
        &mut self,
        raw: RawRotation,
        budget: f32,
        observation: YawObservation,
        neighbors: impl FnOnce() -> &'a [YawNeighbor],
    ) {
        self.correct_at(None, raw, budget, observation, neighbors);
    }

    fn correct_at<'a>(
        &mut self,
        captured_at: Option<CaptureTime>,
        raw: RawRotation,
        budget: f32,
        observation: YawObservation,
        neighbors: impl FnOnce() -> &'a [YawNeighbor],
    ) {
        let calibrated = |yaw| observation.calibration.calibrated(raw, yaw);
        match observation.motion {
            YawMotion::Resting(locked) => {
                let matrix = locked.to_mat3();
                let [x, y, z] = matrix[1].map(f32::abs);
                let axis = if x <= y && x <= z {
                    0
                } else if y <= z {
                    1
                } else {
                    2
                };
                let target = planar_angle(matrix, axis);
                self.choose(budget, |yaw| {
                    10.0 * residual(target - planar_angle(calibrated(yaw).to_mat3(), axis))
                });
            }
            YawMotion::StartedRotating => {}
            YawMotion::Rotating => {
                let Some(bone) = observation.bone else { return };
                if !has_yaw(calibrated(self.accumulated_yaw_rad)) {
                    self.pending_posture = None;
                    return;
                }
                let observations = neighbors();
                let Some(raw_posture) = detect_posture(observations) else {
                    self.pending_posture = None;
                    return;
                };
                let posture = self.stabilize_posture(captured_at, raw_posture);
                if observation.pause_centering_when_not_upright
                    && !matches!(posture, Posture::Standing | Posture::Sitting)
                {
                    return;
                }
                let Some(cost) =
                    MovingCost::with_posture(bone, posture, observation.poses, observations)
                else {
                    return;
                };
                self.choose(budget, |yaw| {
                    let candidate = calibrated(yaw);
                    if has_yaw(candidate) {
                        cost.evaluate(tracker_yaw(candidate))
                    } else {
                        f32::INFINITY
                    }
                });
            }
        }
    }

    fn stabilize_posture(&mut self, captured_at: Option<CaptureTime>, raw: Posture) -> Posture {
        match (self.active_posture, captured_at) {
            (Some(active), Some(at)) if active != raw => {
                let started = match self.pending_posture {
                    Some((pending, since)) if pending == raw => since,
                    _ => {
                        self.pending_posture = Some((raw, at));
                        return active;
                    }
                };
                if at.0.checked_since(started.0) >= Some(Self::POSTURE_SWITCH_HOLD) {
                    self.active_posture = Some(raw);
                    self.pending_posture = None;
                    raw
                } else {
                    active
                }
            }
            _ => {
                self.active_posture = Some(raw);
                self.pending_posture = None;
                raw
            }
        }
    }

    fn choose(&mut self, budget: f32, cost: impl Fn(f32) -> f32) {
        let current = self.accumulated_yaw_rad;
        let positive = Angle::from_radians(current + budget).radians();
        let negative = Angle::from_radians(current - budget).radians();
        let (base, pos, neg) = (cost(current), cost(positive), cost(negative));
        if pos < base && pos < neg {
            self.accumulated_yaw_rad = positive;
        } else if neg < base {
            self.accumulated_yaw_rad = negative;
        }
    }

    /// Drops timing history without discarding the correction already applied.
    pub fn on_continuity_gap(&mut self) {
        self.last_distinct_raw = None;
        self.pending_posture = None;
    }

    /// Clears the accumulated correction when the underlying calibration changes.
    pub fn reset_calibration(&mut self) {
        *self = Self::default();
    }

    #[inline]
    #[must_use]
    pub const fn accumulated_yaw_rad(&self) -> f32 {
        self.accumulated_yaw_rad
    }
}

fn yaw_rotation(rad: f32) -> Rotation<WorldSpace, WorldSpace> {
    Rotation::from_euler_yxz(0.0, rad, 0.0)
}

pub fn tracker_yaw(rotation: Orientation) -> Angle {
    let [_, y, _, w] = rotation.euler_heading().xyzw();
    Angle::from_radians(2.0 * y.atan2(w))
}

fn residual(angle: Angle) -> f32 {
    angle.radians().abs()
}

// Both poles (+X within 30° of world ±Y) sit near the Euler YZX singularity.
pub fn has_yaw(rotation: Orientation) -> bool {
    rotation.to_mat3()[1][0].abs() < 0.866_025_4
}

fn planar_angle(matrix: [[f32; 3]; 3], axis: usize) -> Angle {
    Angle::from_radians(matrix[2][axis].atan2(matrix[0][axis]))
}

#[derive(Default)]
struct CircularMean {
    sin: f32,
    cos: f32,
    weight: f32,
}

impl CircularMean {
    fn add(&mut self, angle: Angle, weight: f32) {
        let (sin, cos) = angle.radians().sin_cos();
        self.sin += sin * weight;
        self.cos += cos * weight;
        self.weight += weight;
    }

    fn angle(&self) -> Option<Angle> {
        const MIN_RESULTANT_CONCENTRATION: f32 = 0.25;
        (self.weight > 0.0 && self.sin.hypot(self.cos) >= MIN_RESULTANT_CONCENTRATION * self.weight)
            .then(|| Angle::from_radians(self.sin.atan2(self.cos)))
    }
}

const UPPER: [Bone; 6] = [
    Bone::Neck,
    Bone::UpperChest,
    Bone::LowerChest,
    Bone::UpperWaist,
    Bone::LowerWaist,
    Bone::Hip,
];
const LEGS: [Bone; 4] = [
    Bone::LeftUpperLeg,
    Bone::RightUpperLeg,
    Bone::LeftLowerLeg,
    Bone::RightLowerLeg,
];

fn center_weight(bone: Bone) -> f32 {
    match bone {
        Bone::Head => 0.5,
        Bone::LeftUpperLeg | Bone::RightUpperLeg => 0.4,
        Bone::LeftLowerLeg | Bone::RightLowerLeg => 0.3,
        _ if UPPER.contains(&bone) => 1.0,
        _ => 0.0,
    }
}

fn pose_offset(bone: Bone, pose: RelaxedPose) -> Angle {
    let clamp_deg =
        |angle: Angle, min: f32, max: f32| Angle::from_degrees(angle.degrees().clamp(min, max));
    let upper = clamp_deg(pose.upper_leg, -5.0, 35.0);
    let lower = clamp_deg(pose.lower_leg, -5.0, 35.0);
    let foot = clamp_deg(pose.foot, -5.0, 40.0);
    match bone {
        Bone::LeftUpperLeg => upper,
        Bone::RightUpperLeg => -upper,
        Bone::LeftLowerLeg => lower,
        Bone::RightLowerLeg => -lower,
        Bone::LeftFoot => foot,
        Bone::RightFoot => -foot,
        _ => Angle::ZERO,
    }
}

fn neighbor_freshness(status: ActiveStatus, age: Duration) -> f32 {
    const FRESH_FULL_AGE: Duration = Duration::from_millis(250);
    const FRESH_ZERO_AGE: Duration = Duration::from_millis(2000);
    const SLEEPING_FRESHNESS: f32 = 0.5;
    match status {
        ActiveStatus::TimedOut => 0.0,
        ActiveStatus::Sleeping => SLEEPING_FRESHNESS,
        ActiveStatus::Ok => {
            if age <= FRESH_FULL_AGE {
                1.0
            } else if age >= FRESH_ZERO_AGE {
                0.0
            } else {
                let span = (FRESH_ZERO_AGE - FRESH_FULL_AGE).as_secs_f32();
                let over = (age - FRESH_FULL_AGE).as_secs_f32();
                (1.0 - over / span).clamp(0.0, 1.0)
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Posture {
    Standing,
    Sitting,
    Flat,
    Kneeling,
}

impl Posture {
    fn relaxed(self, poses: RelaxedPoses) -> Option<RelaxedPose> {
        match self {
            Self::Standing => poses.standing,
            Self::Sitting => poses.sitting,
            Self::Flat => poses.flat,
            Self::Kneeling => poses.kneeling,
        }
    }
}

fn detect_posture(observations: &[YawNeighbor]) -> Option<Posture> {
    let first = |bone| {
        observations
            .iter()
            .find(|it| it.bone == bone)
            .filter(|it| neighbor_freshness(it.status, it.age) > 0.0)
    };
    let mut first_upper_pose = None;
    let mut all_upper_up = true;
    let mut all_upper_front = true;
    let mut all_upper_up_or_front = true;
    for part in UPPER {
        for observation in observations
            .iter()
            .filter(|it| it.bone == part && neighbor_freshness(it.status, it.age) > 0.0)
        {
            let q = observation.calibrated_world;
            if !has_yaw(q) {
                return None;
            }
            let direction = Facing::of(q);
            first_upper_pose.get_or_insert(direction);
            all_upper_up &= direction == Facing::Up;
            all_upper_front &= direction == Facing::FrontUp;
            all_upper_up_or_front &= matches!(direction, Facing::Up | Facing::FrontUp);
        }
    }
    let first_upper_pose = first_upper_pose?;
    let mut facing = [Facing::Side; 4];
    for (i, part) in LEGS.into_iter().enumerate() {
        let q = first(part)
            .map(|it| it.calibrated_world)
            .filter(|q| has_yaw(*q))?;
        facing[i] = Facing::of(q);
    }
    let [a, b, c, d] = facing;
    let tops_up = a == Facing::Up && b == Facing::Up;
    let knees_up = c == Facing::Up && d == Facing::Up;
    let upright = first_upper_pose == Facing::Up && all_upper_up_or_front;
    let flat_thigh = |dir| matches!(dir, Facing::FrontUp | Facing::Down);
    let flat_shin = |dir| matches!(dir, Facing::FrontUp | Facing::Up);
    if all_upper_up && tops_up && knees_up {
        Some(Posture::Standing)
    } else if upright && a == Facing::FrontUp && b == Facing::FrontUp && knees_up {
        Some(Posture::Sitting)
    } else if (upright || all_upper_front)
        && flat_thigh(a)
        && flat_thigh(b)
        && flat_shin(c)
        && flat_shin(d)
    {
        Some(Posture::Flat)
    } else if flat_shin(a) && flat_shin(b) && c == Facing::FrontDown && d == Facing::FrontDown {
        Some(Posture::Kneeling)
    } else {
        None
    }
}

struct MovingCost {
    center: Angle,
    neighbors: [Option<(Angle, f32)>; 3],
    opposite_leg_bound: Option<(Angle, f32)>,
}

impl MovingCost {
    #[cfg_attr(
        not(test),
        allow(dead_code, reason = "unit tests invoke MovingCost::new directly")
    )]
    fn new(bone: Bone, poses: RelaxedPoses, observations: &[YawNeighbor]) -> Option<Self> {
        let posture = detect_posture(observations)?;
        Self::with_posture(bone, posture, poses, observations)
    }

    fn with_posture(
        bone: Bone,
        posture: Posture,
        poses: RelaxedPoses,
        observations: &[YawNeighbor],
    ) -> Option<Self> {
        use Bone::*;
        if !UPPER.contains(&bone)
            && !LEGS.contains(&bone)
            && !matches!(bone, Head | LeftFoot | RightFoot)
        {
            return None;
        }
        let pose = posture.relaxed(poses)?;
        let first = |bone| {
            observations
                .iter()
                .find(|it| it.bone == bone)
                .map(|it| (it.calibrated_world, neighbor_freshness(it.status, it.age)))
                .filter(|(_, freshness)| *freshness > 0.0)
        };
        let mut average = CircularMean::default();
        let mut external_weight = 0.0_f32;
        let mut upper: [Option<(Angle, f32)>; UPPER.len()] = [None; UPPER.len()];
        for (i, part) in UPPER.into_iter().enumerate() {
            for observation in observations.iter().filter(|it| it.bone == part) {
                let freshness = neighbor_freshness(observation.status, observation.age);
                if freshness <= 0.0 {
                    continue;
                }
                let q = observation.calibrated_world;
                if !has_yaw(q) {
                    return None;
                }
                let yaw = tracker_yaw(q);
                upper[i].get_or_insert((yaw, freshness));
            }
        }
        let is_lower_body = LEGS.contains(&bone) || matches!(bone, LeftFoot | RightFoot);
        let last_upper_entry = upper
            .iter()
            .enumerate()
            .rev()
            .find_map(|(i, slot)| slot.map(|val| (i, val)));
        let twist_attenuation = |yaw: Angle| -> f32 {
            if !is_lower_body {
                return 1.0;
            }
            let Some((_, (pelvis_yaw, _))) = last_upper_entry else {
                return 1.0;
            };
            let twist_deg = residual(yaw - pelvis_yaw).to_degrees();
            1.0 - ((twist_deg - 15.0) / 20.0).clamp(0.0, 1.0)
        };
        if let Some((head, freshness)) = first(Head).filter(|(q, _)| has_yaw(*q))
            && bone != Head
        {
            let head_yaw = tracker_yaw(head);
            let w = center_weight(Head) * freshness * twist_attenuation(head_yaw);
            if w > 0.0 {
                average.add(head_yaw, w);
                external_weight += w;
            }
        }
        for (i, part) in UPPER.into_iter().enumerate() {
            for observation in observations.iter().filter(|it| it.bone == part) {
                let freshness = neighbor_freshness(observation.status, observation.age);
                if freshness <= 0.0 {
                    continue;
                }
                let yaw = tracker_yaw(observation.calibrated_world);
                if part != bone {
                    let atten =
                        if is_lower_body && last_upper_entry.is_some_and(|(idx, _)| idx != i) {
                            twist_attenuation(yaw)
                        } else {
                            1.0
                        };
                    let w = center_weight(part) * freshness * atten;
                    if w > 0.0 {
                        average.add(yaw, w);
                        external_weight += w;
                    }
                }
            }
        }
        let mut leg_yaw = [(Angle::ZERO, 0.0_f32); 4];
        for (i, part) in LEGS.into_iter().enumerate() {
            let (q, freshness) = first(part).filter(|(q, _)| has_yaw(*q))?;
            let yaw = tracker_yaw(q);
            leg_yaw[i] = (yaw, freshness);
            if part != bone {
                let w = center_weight(part) * freshness;
                average.add(yaw - pose_offset(part, pose), w);
                external_weight += w;
            }
        }
        if external_weight < 0.25 {
            return None;
        }

        let opposite_leg_bound = match bone {
            LeftUpperLeg | RightUpperLeg => {
                let sep = (leg_yaw[0].0 - leg_yaw[1].0).radians();
                if sep < -10.0_f32.to_radians() {
                    return None;
                }
                let other = if bone == LeftUpperLeg {
                    leg_yaw[1].0
                } else {
                    leg_yaw[0].0
                };
                let sign = if bone.side() == BoneSide::Left {
                    1.0
                } else {
                    -1.0
                };
                Some((other, sign))
            }
            LeftLowerLeg | RightLowerLeg => {
                let sep = (leg_yaw[2].0 - leg_yaw[3].0).radians();
                if sep < -10.0_f32.to_radians() {
                    return None;
                }
                let other = if bone == LeftLowerLeg {
                    leg_yaw[3].0
                } else {
                    leg_yaw[2].0
                };
                let sign = if bone.side() == BoneSide::Left {
                    1.0
                } else {
                    -1.0
                };
                Some((other, sign))
            }
            _ => None,
        };

        let own_offset = pose_offset(bone, pose);
        let center = average.angle()? + own_offset;
        let first_upper = || upper.iter().copied().flatten().next();
        let last_upper = || upper.iter().rev().copied().flatten().next();
        let leg = |part: Bone, i| {
            let (yaw, freshness) = leg_yaw[i];
            Some((yaw - pose_offset(part, pose) + own_offset, freshness))
        };
        let foot = |part| {
            first(part)
                .filter(|(q, _)| has_yaw(*q))
                .map(|(q, freshness)| {
                    (
                        tracker_yaw(q) - pose_offset(part, pose) + own_offset,
                        freshness,
                    )
                })
        };
        let neighbors = match bone {
            Head => [first_upper(), None, None],
            LeftUpperLeg => [
                last_upper().map(|(yaw, freshness)| (yaw + own_offset, freshness)),
                leg(LeftLowerLeg, 2),
                None,
            ],
            RightUpperLeg => [
                last_upper().map(|(yaw, freshness)| (yaw + own_offset, freshness)),
                leg(RightLowerLeg, 3),
                None,
            ],
            LeftLowerLeg => [leg(LeftUpperLeg, 0), foot(LeftFoot), None],
            RightLowerLeg => [leg(RightUpperLeg, 1), foot(RightFoot), None],
            LeftFoot => [leg(LeftLowerLeg, 2), None, None],
            RightFoot => [leg(RightLowerLeg, 3), None, None],
            _ => {
                let index = UPPER.iter().position(|&part| part == bone)?;
                let above = upper[..index].iter().rev().copied().flatten().next();
                let below = upper[index + 1..].iter().copied().flatten().next();
                if below.is_some() {
                    [above, below, None]
                } else {
                    [above, leg(LeftUpperLeg, 0), leg(RightUpperLeg, 1)]
                }
            }
        };
        Some(Self {
            center,
            neighbors,
            opposite_leg_bound,
        })
    }

    fn evaluate(&self, yaw: Angle) -> f32 {
        let neighbor_l2 = self
            .neighbors
            .iter()
            .flatten()
            .map(|&(target, weight)| {
                let err = (target - yaw).radians() * weight;
                err * err
            })
            .sum::<f32>()
            .sqrt();
        let mut cost = 2.0 * residual(self.center - yaw) + neighbor_l2;
        if let Some((other_yaw, side_sign)) = self.opposite_leg_bound {
            const CROSS_MARGIN_RAD: f32 = -5.0_f32.to_radians();
            let signed_sep = side_sign * (yaw - other_yaw).radians();
            if signed_sep < CROSS_MARGIN_RAD {
                cost += 4.0 * (CROSS_MARGIN_RAD - signed_sep);
            }
        }
        cost
    }
}

#[derive(PartialEq, Eq, Clone, Copy)]
enum Facing {
    Up,
    Down,
    FrontUp,
    FrontDown,
    Side,
}

impl Facing {
    fn of(rotation: Orientation) -> Self {
        let [x, y, z] = rotation.to_mat3()[1];
        if x.abs() >= y.abs().max(z.abs()) {
            Self::Side
        } else if y.abs() >= z.abs() {
            if y >= 0.0 { Self::Up } else { Self::Down }
        } else if z >= 0.0 {
            Self::FrontDown
        } else {
            Self::FrontUp
        }
    }
}

#[cfg(test)]
mod tests {
    use slimevr_domain::{MonoTime, Vector};

    use super::*;

    fn at(ms: u64) -> CaptureTime {
        CaptureTime(MonoTime::from_elapsed(Duration::from_millis(ms)))
    }

    fn raw(rad: f32) -> RawRotation {
        RawRotation::from_wire_xyzw(yaw_rotation(rad).xyzw())
    }

    fn ms(ms: u64) -> Option<Duration> {
        Some(Duration::from_millis(ms))
    }

    #[test]
    fn consecutive_changed_rotations_each_get_their_elapsed_time() {
        let mut state = StayAlignedTrackerState::new();
        assert_eq!(state.advance(at(0), raw(0.0)), None);
        assert_eq!(state.advance(at(17), raw(0.1)), ms(17));
        assert_eq!(state.advance(at(49), raw(0.2)), ms(32));
    }

    #[test]
    fn wake_correction_is_capped_without_carrying_sleep_time_forward() {
        let mut state = StayAlignedTrackerState::new();
        assert_eq!(state.advance(at(0), raw(0.0)), None);
        assert_eq!(state.advance(at(17), raw(0.1)), ms(17));
        assert_eq!(state.advance(at(363_000), raw(0.2)), ms(500));
        assert_eq!(state.advance(at(363_013), raw(0.3)), ms(13));
    }

    #[test]
    fn duplicates_are_ignored_and_wire_twins_are_distinct() {
        let mut s = StayAlignedTrackerState::new();
        let q = raw(0.1);
        assert_eq!(s.advance(at(0), q), None);
        assert_eq!(s.advance(at(200), q), None);
        let twin = RawRotation::from_wire_xyzw(q.attitude().xyzw().map(|v| -v));
        assert_eq!(s.advance(at(350), twin), ms(350));
        assert_eq!(s.advance(at(354), q), ms(4));
    }

    fn resting() -> YawObservation {
        YawObservation {
            bone: Some(Bone::Hip),
            motion: YawMotion::Resting(yaw_rotation(0.5_f32.to_radians()).into_space()),
            ..YawObservation::default()
        }
    }

    #[test]
    fn locked_tracker_uses_candidate_rotation() {
        let mut state = StayAlignedTrackerState::new();
        state.correct(raw(0.0), 0.002, resting(), || {
            panic!("rest does not read neighbors")
        });
        assert_eq!(state.accumulated_yaw_rad(), 0.002);
    }

    #[test]
    fn locked_tracker_does_not_move_at_55_degree_budget() {
        let mut state = StayAlignedTrackerState::new();
        state.correct(
            raw(0.5_f32.to_radians()),
            55.0_f32.to_radians(),
            resting(),
            || panic!("rest does not read neighbors"),
        );
        assert_eq!(state.accumulated_yaw_rad(), 0.0);
    }

    #[test]
    fn mounting_changes_which_resting_candidate_wins() {
        let mut state = StayAlignedTrackerState::new();
        let observation = YawObservation {
            motion: YawMotion::Resting(yaw_rotation(0.3).into_space()),
            calibration: TrackerCalibration {
                heading_correction: yaw_rotation(0.5),
                ..TrackerCalibration::default()
            },
            ..YawObservation::default()
        };
        state.correct(raw(-0.1), 0.05, observation, || {
            panic!("rest does not read neighbors")
        });
        assert_eq!(state.accumulated_yaw_rad(), -0.05);
    }

    #[test]
    fn zero_budget_does_not_move() {
        let mut state = StayAlignedTrackerState::new();
        state.correct(raw(0.0), 0.0, resting(), || {
            panic!("rest does not read neighbors")
        });
        assert_eq!(state.accumulated_yaw_rad(), 0.0);
    }

    #[test]
    fn primarily_resting_tracker_does_not_move() {
        let mut state = StayAlignedTrackerState::new();
        let observation = YawObservation {
            motion: YawMotion::StartedRotating,
            ..resting()
        };
        state.correct(raw(0.0), 0.002, observation, || {
            panic!("transition does not read neighbors")
        });
        assert_eq!(state.accumulated_yaw_rad(), 0.0);
    }

    #[test]
    fn moving_tracker_uses_center_and_neighbors() {
        let mut state = StayAlignedTrackerState::new();
        let observation = YawObservation {
            motion: YawMotion::Rotating,
            poses: RelaxedPoses {
                standing: Some(RelaxedPose::default()),
                ..RelaxedPoses::default()
            },
            ..resting()
        };
        let neighbors = [Bone::Hip, LEGS[0], LEGS[1], LEGS[2], LEGS[3]].map(|bone| YawNeighbor {
            bone,
            status: ActiveStatus::Ok,
            calibrated_world: yaw_rotation(if bone == Bone::Hip {
                0.0
            } else {
                5.0_f32.to_radians()
            })
            .into_space(),
            age: Duration::ZERO,
        });
        state.correct(raw(0.0), 0.002, observation, || &neighbors);
        assert_eq!(state.accumulated_yaw_rad(), 0.002);
    }

    #[test]
    fn resuming_preserves_yaw_until_calibration_resets() {
        let mut state = StayAlignedTrackerState::new();
        let apply = |s: &mut StayAlignedTrackerState, time, yaw| {
            s.on_observation(at(time), raw(yaw), 0.2, resting(), || &[])
        };
        assert_eq!(apply(&mut state, 0, 0.0), 0.0);
        let corrected = apply(&mut state, 10, 0.002);
        assert!(corrected > 0.0);
        state.on_continuity_gap();
        assert_eq!(apply(&mut state, 2020, 0.006), corrected);
        assert_eq!(state.advance(at(2051), raw(0.007)), ms(31));
        state.reset_calibration();
        assert_eq!(state.accumulated_yaw_rad(), 0.0);
    }

    #[test]
    fn right_upper_leg_pulls_toward_own_relaxed_offset() {
        let standing = RelaxedPose {
            upper_leg: Angle::from_degrees(10.0),
            lower_leg: Angle::from_degrees(5.0),
            foot: Angle::ZERO,
        };
        let poses = RelaxedPoses {
            standing: Some(standing),
            ..RelaxedPoses::default()
        };
        let neighbors = [
            (Bone::Hip, 0.0_f32),
            (Bone::LeftUpperLeg, 10.0),
            (Bone::RightUpperLeg, -10.0),
            (Bone::LeftLowerLeg, 5.0),
            (Bone::RightLowerLeg, -5.0),
        ]
        .map(|(bone, deg)| YawNeighbor {
            bone,
            status: ActiveStatus::Ok,
            calibrated_world: yaw_rotation(deg.to_radians()).into_space(),
            age: Duration::ZERO,
        });
        let cost = MovingCost::new(Bone::RightUpperLeg, poses, &neighbors)
            .expect("standing pose neighbors");
        assert_eq!(
            cost.neighbors,
            [
                Some((Angle::from_degrees(-10.0), 1.0)),
                Some((Angle::from_degrees(-10.0), 1.0)),
                None,
            ]
        );

        let mut state = StayAlignedTrackerState::new();
        let observation = YawObservation {
            bone: Some(Bone::RightUpperLeg),
            motion: YawMotion::Rotating,
            poses,
            ..YawObservation::default()
        };
        state.correct(raw(0.0), 0.01, observation, || &neighbors);
        assert_eq!(state.accumulated_yaw_rad(), -0.01);
    }

    #[test]
    fn moving_cost_uses_l2_norm_for_neighbors_without_angle_wrap() {
        let cost = MovingCost {
            center: Angle::ZERO,
            neighbors: [
                Some((Angle::from_degrees(110.0), 1.0)),
                Some((Angle::from_degrees(110.0), 1.0)),
                None,
            ],
            opposite_leg_bound: None,
        };
        // Moving slightly toward +110 deg must reduce the neighbor L2 term rather than wrapping 220 deg -> -140 deg.
        let at_zero = cost.evaluate(Angle::ZERO);
        let at_pos = cost.evaluate(Angle::from_degrees(1.0));
        let expected_at_zero = (2.0_f32 * 110.0_f32.to_radians().powi(2)).sqrt();
        assert!((at_zero - expected_at_zero).abs() < 1e-5);
        // Center weight is 2.0 (> sqrt(2) neighbor gradient), so center still wins here,
        // and the neighbor-only L2 term decreases as yaw moves toward +110 deg.
        let neighbor_at_zero = at_zero;
        let neighbor_at_pos = at_pos - 2.0 * 1.0_f32.to_radians();
        assert!(neighbor_at_pos < neighbor_at_zero);
    }

    #[test]
    fn has_yaw_rejects_both_left_and_right_side_lying_singularities() {
        let left_side =
            Orientation::from_axis_angle(slimevr_domain::Vector::Z, 90.0_f32.to_radians());
        let right_side =
            Orientation::from_axis_angle(slimevr_domain::Vector::Z, -90.0_f32.to_radians());
        assert!(!has_yaw(left_side));
        assert!(!has_yaw(right_side));
        assert!(has_yaw(Orientation::IDENTITY));
    }

    #[test]
    fn circular_mean_rejects_opposing_orientations() {
        let mut mean = CircularMean::default();
        mean.add(Angle::from_degrees(0.0), 1.0);
        mean.add(Angle::from_degrees(180.0), 1.0);
        assert_eq!(mean.angle(), None);
    }

    #[test]
    fn sideways_foot_is_excluded_as_neighbor_and_skipped_as_candidate() {
        let poses = RelaxedPoses {
            standing: Some(RelaxedPose::default()),
            ..RelaxedPoses::default()
        };
        let sideways =
            Orientation::from_axis_angle(slimevr_domain::Vector::Z, -90.0_f32.to_radians());
        let mut neighbors: Vec<YawNeighbor> = [Bone::Hip, LEGS[0], LEGS[1], LEGS[2], LEGS[3]]
            .map(|bone| YawNeighbor {
                bone,
                status: ActiveStatus::Ok,
                calibrated_world: Orientation::IDENTITY,
                age: Duration::ZERO,
            })
            .into();
        neighbors.push(YawNeighbor {
            bone: Bone::LeftFoot,
            status: ActiveStatus::Ok,
            calibrated_world: sideways,
            age: Duration::ZERO,
        });
        let cost = MovingCost::new(Bone::LeftLowerLeg, poses, &neighbors)
            .expect("standing pose with sideways foot");
        assert_eq!(cost.neighbors[1], None);

        let mut state = StayAlignedTrackerState::new();
        let observation = YawObservation {
            bone: Some(Bone::LeftFoot),
            motion: YawMotion::Rotating,
            poses,
            ..YawObservation::default()
        };
        state.correct(
            RawRotation::from_wire_xyzw(sideways.xyzw()),
            0.05,
            observation,
            || &neighbors,
        );
        assert_eq!(state.accumulated_yaw_rad(), 0.0);
    }

    #[test]
    fn timed_out_and_stale_neighbors_are_excluded_while_sleeping_keeps_half_weight() {
        let poses = RelaxedPoses {
            standing: Some(RelaxedPose::default()),
            ..RelaxedPoses::default()
        };
        let mut neighbors =
            [Bone::Hip, LEGS[0], LEGS[1], LEGS[2], LEGS[3]].map(|bone| YawNeighbor {
                bone,
                status: ActiveStatus::Ok,
                calibrated_world: Orientation::IDENTITY,
                age: Duration::ZERO,
            });
        neighbors[4].status = ActiveStatus::TimedOut;
        assert!(MovingCost::new(Bone::Hip, poses, &neighbors).is_none());

        neighbors[4].status = ActiveStatus::Sleeping;
        neighbors[4].calibrated_world = yaw_rotation(20.0_f32.to_radians()).into_space();
        let sleeping_cost = MovingCost::new(Bone::Hip, poses, &neighbors).expect("sleeping valid");

        neighbors[4].status = ActiveStatus::Ok;
        neighbors[4].age = Duration::ZERO;
        let fresh_cost = MovingCost::new(Bone::Hip, poses, &neighbors).expect("fresh valid");
        assert!(sleeping_cost.center.radians() < fresh_cost.center.radians());

        neighbors[4].age = Duration::from_secs(3);
        assert!(MovingCost::new(Bone::Hip, poses, &neighbors).is_none());
    }

    #[test]
    fn posture_hysteresis_holds_across_brief_flicker_but_pauses_on_unknown() {
        let standing = Some(RelaxedPose::default());
        let sitting = Some(RelaxedPose {
            upper_leg: Angle::from_degrees(25.0),
            ..RelaxedPose::default()
        });
        let poses = RelaxedPoses {
            standing,
            sitting,
            ..RelaxedPoses::default()
        };
        let standing_neighbors =
            [Bone::Hip, LEGS[0], LEGS[1], LEGS[2], LEGS[3]].map(|bone| YawNeighbor {
                bone,
                status: ActiveStatus::Ok,
                calibrated_world: Orientation::IDENTITY,
                age: Duration::ZERO,
            });
        let thigh_front = Orientation::from_euler_yxz(90.0_f32.to_radians(), 0.0, 0.0);
        let sitting_neighbors =
            [Bone::Hip, LEGS[0], LEGS[1], LEGS[2], LEGS[3]].map(|bone| YawNeighbor {
                bone,
                status: ActiveStatus::Ok,
                calibrated_world: if matches!(bone, Bone::LeftUpperLeg | Bone::RightUpperLeg) {
                    thigh_front
                } else {
                    Orientation::IDENTITY
                },
                age: Duration::ZERO,
            });
        let observation = YawObservation {
            bone: Some(Bone::LeftUpperLeg),
            motion: YawMotion::Rotating,
            poses,
            ..YawObservation::default()
        };

        let mut state = StayAlignedTrackerState::new();
        // Establish Standing at t=0..20ms.
        state.on_observation(at(0), raw(0.0), 0.5, observation, || &standing_neighbors);
        state.on_observation(at(20), raw(0.01), 0.5, observation, || &standing_neighbors);
        assert_eq!(state.active_posture, Some(Posture::Standing));

        // Brief sitting pose at t=100ms (< 150ms hold) must NOT switch active_posture yet.
        state.on_observation(at(100), raw(0.02), 0.5, observation, || &sitting_neighbors);
        assert_eq!(state.active_posture, Some(Posture::Standing));

        // Sustained sitting pose past 150ms (t=260ms) switches to Sitting.
        state.on_observation(at(260), raw(0.03), 0.5, observation, || &sitting_neighbors);
        assert_eq!(state.active_posture, Some(Posture::Sitting));

        // Unknown sideways pose clears pending switch immediately without changing yaw.
        let mut unknown_neighbors = sitting_neighbors;
        unknown_neighbors[0].calibrated_world =
            Orientation::from_axis_angle(slimevr_domain::Vector::Z, 90.0_f32.to_radians());
        let before = state.accumulated_yaw_rad();
        let after =
            state.on_observation(at(300), raw(0.04), 0.5, observation, || &unknown_neighbors);
        assert_eq!(after, before);
        assert_eq!(state.pending_posture, None);

        // Self sideways (!has_yaw) must also clear any pending posture hold.
        state.on_observation(at(320), raw(0.05), 0.5, observation, || &standing_neighbors);
        assert_eq!(state.pending_posture, Some((Posture::Standing, at(320))));
        let mut sideways_obs = observation;
        sideways_obs.bone = Some(Bone::Hip);
        let sideways = RawRotation::from_wire_xyzw(
            Orientation::from_axis_angle(slimevr_domain::Vector::Z, 90.0_f32.to_radians()).xyzw(),
        );
        state.on_observation(at(500), sideways, 0.5, sideways_obs, || &standing_neighbors);
        assert_eq!(state.pending_posture, None);
        assert_eq!(state.active_posture, Some(Posture::Sitting));

        // Nearly expired external neighbors (~1990 ms) must pause moving correction instead of self-pulling.
        let stale_neighbors = standing_neighbors.map(|mut n| {
            if n.bone != Bone::LeftUpperLeg {
                n.age = Duration::from_millis(1990);
            }
            n
        });
        assert!(MovingCost::new(Bone::LeftUpperLeg, poses, &stale_neighbors).is_none());

        // Unequal freshness with non-zero relaxed leg offsets must NOT pull a leg sitting at its exact target offset.
        let splay_poses = RelaxedPoses {
            standing: Some(RelaxedPose {
                upper_leg: Angle::from_degrees(10.0),
                ..RelaxedPose::default()
            }),
            ..RelaxedPoses::default()
        };
        let splay_neighbors = [
            (Bone::Hip, 0.0_f32, Duration::from_millis(1750)),
            (Bone::LeftUpperLeg, 10.0, Duration::ZERO),
            (Bone::RightUpperLeg, -10.0, Duration::from_millis(1750)),
            (Bone::LeftLowerLeg, 0.0, Duration::from_millis(1750)),
            (Bone::RightLowerLeg, 0.0, Duration::from_millis(1750)),
        ]
        .map(|(bone, deg, age)| YawNeighbor {
            bone,
            status: ActiveStatus::Ok,
            calibrated_world: yaw_rotation(deg.to_radians()).into_space(),
            age,
        });
        let cost = MovingCost::new(Bone::LeftUpperLeg, splay_poses, &splay_neighbors)
            .expect("sufficient external weight");
        assert!(
            (cost.center.degrees() - 10.0).abs() < 1e-3,
            "external de-biased center drifted from +10 deg: {}",
            cost.center.degrees()
        );
        let mut splay_state = StayAlignedTrackerState::new();
        let splay_obs = YawObservation {
            bone: Some(Bone::LeftUpperLeg),
            motion: YawMotion::Rotating,
            poses: splay_poses,
            ..YawObservation::default()
        };
        splay_state.correct(raw(10.0_f32.to_radians()), 0.01, splay_obs, || {
            &splay_neighbors
        });
        assert_eq!(splay_state.accumulated_yaw_rad(), 0.0);
    }

    #[test]
    fn torso_twist_is_decoupled_from_legs_and_crossing_is_guarded() {
        let poses = RelaxedPoses {
            standing: Some(RelaxedPose::default()),
            ..RelaxedPoses::default()
        };
        // Turning Head and UpperChest -45 deg right while Hip is 0 deg must not pull LeftUpperLeg across RightUpperLeg.
        let twisted_neighbors = [
            (Bone::Head, -45.0_f32),
            (Bone::UpperChest, -45.0),
            (Bone::Hip, 0.0),
            (Bone::LeftUpperLeg, 0.0),
            (Bone::RightUpperLeg, 0.0),
            (Bone::LeftLowerLeg, 0.0),
            (Bone::RightLowerLeg, 0.0),
        ]
        .map(|(bone, deg)| YawNeighbor {
            bone,
            status: ActiveStatus::Ok,
            calibrated_world: yaw_rotation(deg.to_radians()).into_space(),
            age: Duration::ZERO,
        });
        let cost = MovingCost::new(Bone::LeftUpperLeg, poses, &twisted_neighbors)
            .expect("standing with twisted upper body");
        assert!(
            cost.center.degrees().abs() < 1e-3,
            "twisted head/chest dragged leg center to {} deg",
            cost.center.degrees()
        );
        let mut twist_state = StayAlignedTrackerState::new();
        let twist_obs = YawObservation {
            bone: Some(Bone::LeftUpperLeg),
            motion: YawMotion::Rotating,
            poses,
            ..YawObservation::default()
        };
        twist_state.correct(raw(0.0), 0.01, twist_obs, || &twisted_neighbors);
        assert_eq!(twist_state.accumulated_yaw_rad(), 0.0);

        // Already-crossed legs pause moving correction.
        let crossed_neighbors = [
            (Bone::Hip, 0.0_f32),
            (Bone::LeftUpperLeg, -18.0),
            (Bone::RightUpperLeg, 12.0),
            (Bone::LeftLowerLeg, 0.0),
            (Bone::RightLowerLeg, 0.0),
        ]
        .map(|(bone, deg)| YawNeighbor {
            bone,
            status: ActiveStatus::Ok,
            calibrated_world: yaw_rotation(deg.to_radians()).into_space(),
            age: Duration::ZERO,
        });
        assert!(MovingCost::new(Bone::LeftUpperLeg, poses, &crossed_neighbors).is_none());

        // Extreme negative RelaxedPose is clamped to -5 deg and anti-crossing penalty prevents pulling past RightUpperLeg - 5 deg.
        let negative_poses = RelaxedPoses {
            standing: Some(RelaxedPose {
                upper_leg: Angle::from_degrees(-25.0),
                ..RelaxedPose::default()
            }),
            ..RelaxedPoses::default()
        };
        let close_neighbors = [
            (Bone::Hip, 0.0_f32),
            (Bone::LeftUpperLeg, -5.0),
            (Bone::RightUpperLeg, 0.0),
            (Bone::LeftLowerLeg, 0.0),
            (Bone::RightLowerLeg, 0.0),
        ]
        .map(|(bone, deg)| YawNeighbor {
            bone,
            status: ActiveStatus::Ok,
            calibrated_world: yaw_rotation(deg.to_radians()).into_space(),
            age: Duration::ZERO,
        });
        let mut neg_state = StayAlignedTrackerState::new();
        let neg_obs = YawObservation {
            bone: Some(Bone::LeftUpperLeg),
            motion: YawMotion::Rotating,
            poses: negative_poses,
            ..YawObservation::default()
        };
        neg_state.correct(raw((-5.0_f32).to_radians()), 0.01, neg_obs, || {
            &close_neighbors
        });
        assert!(
            neg_state.accumulated_yaw_rad() >= 0.0,
            "negative relaxed pose pulled leg past anti-crossing margin: {}",
            neg_state.accumulated_yaw_rad().to_degrees()
        );
    }

    #[test]
    fn pause_centering_when_not_upright_skips_flat_and_kneeling_moving_but_keeps_resting() {
        let poses = RelaxedPoses {
            standing: Some(RelaxedPose::default()),
            flat: Some(RelaxedPose::default()),
            ..RelaxedPoses::default()
        };
        let flat_x = Orientation::from_axis_angle(Vector::X, 90.0_f32.to_radians());
        let rotated =
            (yaw_rotation(0.25) * flat_x).into_space::<slimevr_domain::SensorSpace, WorldSpace>();
        let raw_rotated = RawRotation::from_wire_xyzw(rotated.xyzw());
        let flat_neighbors = [
            (Bone::UpperChest, flat_x),
            (Bone::Hip, flat_x),
            (Bone::LeftUpperLeg, rotated.into_space()),
            (Bone::RightUpperLeg, flat_x),
            (Bone::LeftLowerLeg, flat_x),
            (Bone::RightLowerLeg, flat_x),
        ]
        .map(|(bone, calibrated_world)| YawNeighbor {
            bone,
            status: ActiveStatus::Ok,
            calibrated_world,
            age: Duration::ZERO,
        });

        // Control: when pause_centering_when_not_upright is false, Flat posture still centers.
        let mut unpaused_state = StayAlignedTrackerState::new();
        let unpaused_obs = YawObservation {
            bone: Some(Bone::LeftUpperLeg),
            motion: YawMotion::Rotating,
            poses,
            pause_centering_when_not_upright: false,
            ..YawObservation::default()
        };
        unpaused_state.correct(raw_rotated, 0.05, unpaused_obs, || &flat_neighbors);
        assert!(unpaused_state.accumulated_yaw_rad().abs() > 0.01);

        let mut paused_state = StayAlignedTrackerState::new();
        let paused_obs = YawObservation {
            bone: Some(Bone::LeftUpperLeg),
            motion: YawMotion::Rotating,
            poses,
            pause_centering_when_not_upright: true,
            ..YawObservation::default()
        };
        paused_state.correct(raw_rotated, 0.05, paused_obs, || &flat_neighbors);
        assert_eq!(paused_state.accumulated_yaw_rad(), 0.0);

        // Resting lock still corrects even when flat and pause_centering_when_not_upright is true.
        let rest_obs = YawObservation {
            bone: Some(Bone::LeftUpperLeg),
            motion: YawMotion::Resting(flat_x),
            poses,
            pause_centering_when_not_upright: true,
            ..YawObservation::default()
        };
        paused_state.correct(raw_rotated, 0.05, rest_obs, || &[]);
        assert!(paused_state.accumulated_yaw_rad().abs() > 0.01);
    }
}
