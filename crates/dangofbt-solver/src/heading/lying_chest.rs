use std::time::Duration;

use dangofbt_domain::{ActiveStatus, Angle, BONE_COUNT, Bone, MonoTime, Point, WorldSpace};

use super::filter::HeadingFilter;
use super::rest::{planar_angle, tilt_angle_between, world_yaw_delta};
use super::{HeadingTrackerSnapshot, Orientation};

const MAX_GAP: Duration = Duration::from_millis(150);
const MAX_RATE: f32 = 0.4_f32.to_radians();
const DEADBAND: f32 = 0.15_f32.to_radians();

#[derive(Debug, Clone, Default, bincode::Encode, bincode::Decode)]
pub(super) struct LyingChest(Option<Window>);

#[derive(Debug, Clone, bincode::Encode, bincode::Decode)]
struct Window {
    chest: Orientation,
    hip: Orientation,
    head: Orientation,
    position: Point<WorldSpace>,
    last_at: MonoTime,
    last_heading: Angle,
    yaw: f32,
    seconds: f32,
    integral: f32,
    means: [f32; 9],
    count: usize,
    lead: f32,
    remaining: f32,
}

impl LyingChest {
    pub(super) fn rest_target(
        &mut self,
        at: MonoTime,
        chest: Bone,
        snapshots: &[Option<&HeadingTrackerSnapshot>; BONE_COUNT],
        rotations: &[Option<Orientation>; BONE_COUNT],
        filter: &HeadingFilter,
    ) -> Option<(f32, f64)> {
        let c = chest.index();
        let p = Bone::Hip.index();
        let h = Bone::Head.index();
        let head = snapshots[h]?;
        if head.status != ActiveStatus::Ok
            || !head.calibration.reliable_reference
            || !head.rotation_fresh
            || !head.kinematics_fresh
            || head.impact
            || at.checked_since(head.observed_at.unwrap_or(at))? > MAX_GAP
        {
            return None;
        }
        let position = head.position?;
        let head = rotations[h]?;
        let sensor = snapshots[c]?;
        let pelvis = snapshots[p]?;
        for s in [sensor, pelvis] {
            if s.status != ActiveStatus::Ok
                || !s.rotation_fresh
                || s.firmware_moving
                || s.impact
                || s.accel_mps2.is_some_and(|a| a.length_sq() > 0.35 * 0.35)
            {
                return None;
            }
        }
        let observed = sensor
            .observed_at
            .unwrap_or(at)
            .min(pelvis.observed_at.unwrap_or(at));
        const MAX_HOLD: Duration = Duration::from_millis(1500);
        if at.checked_since(observed).is_some_and(|age| age > MAX_HOLD) {
            return None;
        }
        let chest = rotations[c]?;
        let hip = rotations[p]?;
        let cm = chest.to_mat3();
        let pm = hip.to_mat3();
        // On the side, horizontal disagreement can be real spinal flexion.
        let flat = cm[1][2] * pm[1][2];
        if flat <= 0.80 {
            return None;
        }
        let hip_heading = Angle::from_radians(planar_angle(pm, 1).radians() + filter.delta_rad(p));
        let chest_heading =
            Angle::from_radians(planar_angle(cm, 1).radians() + filter.delta_rad(c));
        let relative = chest_heading.signed_radians_to(hip_heading);
        if relative.abs() >= 32.0_f32.to_radians() {
            return None;
        }
        let window = self.0.get_or_insert_with(|| {
            Window::new(
                chest,
                hip,
                head,
                position,
                observed,
                Angle::from_radians(relative),
            )
        });
        let dt = observed.checked_since(window.last_at)?;
        if dt > MAX_HOLD
            || position.distance(window.position) > 0.05
            || head.angle_between(window.head) > 5.0_f32.to_radians()
            || world_yaw_delta(window.head, head).abs() > 1.5_f32.to_radians()
            || tilt_angle_between(window.hip, hip) > 3.0_f32.to_radians()
            || tilt_angle_between(window.chest, chest) > 5.0_f32.to_radians()
            || (relative - window.last_heading.radians()).abs() > 4.0_f32.to_radians()
        {
            return None;
        }
        window.last_at = observed;
        // Average one quiet interval, then hold its target through breathing cycles.
        if window.seconds < 4.0 {
            window.integral += relative * dt.as_secs_f32();
            window.seconds += dt.as_secs_f32();
            if window.seconds < 4.0 {
                return Some((0.0, dt.as_secs_f64()));
            }
        }
        let error = window.integral / window.seconds;
        let excess = (error.abs() - 5.0_f32.to_radians()).max(0.0);
        let turn_weight =
            ((32.0_f32.to_radians() - error.abs()) / 14.0_f32.to_radians()).clamp(0.0, 1.0);
        let flat_weight = ((flat - 0.80) / 0.15).min(1.0);
        let goal =
            error.signum() * (0.5 * excess).min(5.0_f32.to_radians()) * turn_weight * flat_weight;
        Some((goal, dt.as_secs_f64()))
    }

    pub(super) fn update(
        &mut self,
        at: MonoTime,
        chest: Bone,
        snapshots: &[Option<&HeadingTrackerSnapshot>; BONE_COUNT],
        rotations: &[Option<Orientation>; BONE_COUNT],
        fresh: &[bool; BONE_COUNT],
        resting: &[bool; BONE_COUNT],
    ) -> f32 {
        let c = chest.index();
        let h = Bone::Head.index();
        let p = Bone::Hip.index();
        let sample = || {
            let sensor = snapshots[c]?;
            let head = snapshots[h]?;
            let hip = snapshots[p]?;
            let observed = sensor.observed_at.unwrap_or(at);
            if !fresh[c]
                || sensor.impact
                || sensor
                    .accel_mps2
                    .is_some_and(|a| a.length_sq() > 0.35 * 0.35)
                || at.checked_since(observed).is_some_and(|d| d > MAX_GAP)
                || !fresh[h]
                || !head.calibration.reliable_reference
                || !head.kinematics_fresh
                || head.impact
                || hip.impact
                || !(hip.status == ActiveStatus::Sleeping || (fresh[p] && resting[p]))
            {
                return None;
            }
            Some((
                observed,
                rotations[c]?,
                rotations[h]?,
                rotations[p]?,
                head.position?,
            ))
        };
        let Some((observed, chest, head, hip, position)) = sample() else {
            self.0 = None;
            return 0.0;
        };
        let heading = planar_angle(chest.to_mat3(), 1);
        let Some(window) = &mut self.0 else {
            self.0 = Some(Window::new(chest, hip, head, position, observed, heading));
            return 0.0;
        };
        let Some(dt) = observed.checked_since(window.last_at) else {
            self.0 = None;
            return 0.0;
        };
        let head_turn = world_yaw_delta(window.head, head);
        let hip_turn = world_yaw_delta(window.hip, hip);
        let delta = window.last_heading.signed_radians_to(heading);
        if dt > MAX_GAP
            || position.distance(window.position) > 0.05
            || head.angle_between(window.head) > 5.0_f32.to_radians()
            || tilt_angle_between(window.hip, hip) > 3.0_f32.to_radians()
            || head_turn.abs() > 1.5_f32.to_radians()
            || (head_turn * hip_turn > 0.0
                && head_turn.abs().min(hip_turn.abs()) > 0.5_f32.to_radians())
            || tilt_angle_between(window.chest, chest) > 9.0_f32.to_radians()
            || delta.abs() > 0.4_f32.to_radians() + dt.as_secs_f32() * 7.0_f32.to_radians()
        {
            self.0 = None;
            return 0.0;
        }
        if dt.is_zero() {
            return 0.0;
        }
        window.last_at = observed;
        window.last_heading = heading;
        let dt = dt.as_secs_f32();
        if !window.observe(dt, delta) {
            self.0 = None;
            return 0.0;
        }
        let error = window.remaining;
        let step = (error - error.clamp(-DEADBAND, DEADBAND)).clamp(-MAX_RATE * dt, MAX_RATE * dt);
        window.remaining -= step;
        -step
    }
}

impl Window {
    fn new(
        chest: Orientation,
        hip: Orientation,
        head: Orientation,
        position: Point<WorldSpace>,
        last_at: MonoTime,
        last_heading: Angle,
    ) -> Self {
        Self {
            chest,
            hip,
            head,
            position,
            last_at,
            last_heading,
            yaw: 0.0,
            seconds: 0.0,
            integral: 0.0,
            means: [0.0; 9],
            count: 0,
            lead: 0.0,
            remaining: 0.0,
        }
    }

    fn observe(&mut self, dt: f32, delta: f32) -> bool {
        let prev = self.yaw;
        self.yaw += delta;
        if self.count == self.means.len() && self.yaw.abs() > 4.5_f32.to_radians() {
            return false;
        }
        let segment = dt.min(1.0 - self.seconds);
        let end = prev + delta * (segment / dt);
        self.integral += segment * (prev + end) * 0.5;
        self.seconds += segment;
        if self.seconds < 1.0 {
            return true;
        }
        self.means.rotate_left(1);
        self.means[8] = self.integral;
        self.seconds = dt - segment;
        self.integral = self.seconds * (end + self.yaw) * 0.5;
        let warmed = self.count == self.means.len();
        if !warmed {
            self.count += 1;
            if self.count < self.means.len() {
                return true;
            }
        }
        // Cascaded four- and six-second means keep either half of a breath out of the baseline.
        let [a, b, c, d, e, f, g, h, i] = self.means;
        let mean = (a + i + 2.0 * (b + h) + 3.0 * (c + g) + 4.0 * (d + e + f)) / 24.0;
        if warmed {
            // Offset the 4.5 s group delay with a six-second trend. Apply only the change
            // in lead so a flat signal unwinds the prediction rather than extending it.
            let change = (4.5 * mean - self.lead) / 6.0;
            self.lead += change;
            self.remaining += mean + change;
            if mean.abs() > 0.55_f32.to_radians() || self.remaining.abs() > 2.0_f32.to_radians() {
                return false;
            }
        }
        // Keep all angles relative to the latest mean, even after hours of drift.
        self.yaw -= mean;
        self.integral -= self.seconds * mean;
        for bin in &mut self.means {
            *bin -= mean;
        }
        true
    }
}
