use std::time::Duration;

use dangofbt_domain::{BONE_COUNT, Bone, MonoTime, Point, Vector, WorldSpace};

use super::rest::{planar_angle, tilt_angle_between, world_yaw_delta};
use super::{HeadingTrackerSnapshot, Orientation};

const WINDOW_S: f32 = 3.0;
const MAX_RATE: f32 = 0.5_f32.to_radians();
const MAX_GAP: Duration = Duration::from_millis(150);

#[derive(Debug, Clone, Copy, bincode::Encode, bincode::Decode)]
struct Sample {
    at: MonoTime,
    chest: Orientation,
    hip: Orientation,
    head: Orientation,
    position: Point<WorldSpace>,
}

#[derive(Debug, Clone, Copy, bincode::Encode, bincode::Decode)]
struct Window {
    start: Sample,
    last: MonoTime,
    sum: [f32; 3],
    previous_mean: Option<[f32; 3]>,
    previous_change: Option<[f32; 3]>,
    remaining: f32,
}

/// A seated wearer can type without ever satisfying the firmware's rest detector.
/// Only changes over consecutive quiet windows count; the initial torso twist is unknown.
#[derive(Debug, Clone, Default, bincode::Encode, bincode::Decode)]
pub(super) struct SeatedChest(Option<Window>);

impl SeatedChest {
    pub(super) fn update(
        &mut self,
        at: MonoTime,
        chest: Bone,
        snapshots: &[Option<&HeadingTrackerSnapshot>; BONE_COUNT],
        rotations: &[Option<Orientation>; BONE_COUNT],
        fresh: &[bool; BONE_COUNT],
        resting: &[bool; BONE_COUNT],
    ) -> f32 {
        let sample = || {
            let sensor = snapshots[chest.index()]?;
            let head = snapshots[Bone::Head.index()]?;
            if !fresh[chest.index()]
                || sensor.impact
                || sensor
                    .accel_mps2
                    .is_some_and(|a| a.length_sq() > 0.35 * 0.35)
                || !head.calibration.reliable_reference
                || !fresh[Bone::Head.index()]
                || !head.kinematics_fresh
                || !resting[Bone::Hip.index()]
                || !fresh[Bone::Hip.index()]
            {
                return None;
            }
            for thigh in [Bone::LeftUpperLeg, Bone::RightUpperLeg] {
                let i = thigh.index();
                if !fresh[i] || rotations[i]?.rotate_vector(Vector::Y).0[1].abs() > 0.70 {
                    return None;
                }
            }
            let chest = rotations[chest.index()]?;
            if chest.rotate_vector(Vector::Y).0[1] < 0.7 {
                return None;
            }
            Some(Sample {
                at: sensor.observed_at.unwrap_or(at),
                chest,
                hip: rotations[Bone::Hip.index()]?,
                head: rotations[Bone::Head.index()]?,
                position: head.position?,
            })
        };
        let Some(now) = sample() else {
            self.0 = None;
            return 0.0;
        };
        let window = self.0.get_or_insert(Window {
            start: now,
            last: now.at,
            sum: [0.0; 3],
            previous_mean: None,
            previous_change: None,
            remaining: 0.0,
        });
        let Some(dt) = now.at.checked_since(window.last) else {
            self.0 = None;
            return 0.0;
        };
        if dt.is_zero() {
            return 0.0;
        }
        let start = window.start;
        let elapsed = now
            .at
            .checked_since(start.at)
            .unwrap_or_default()
            .as_secs_f32();
        // On a tilted torso, breathing can project roll onto the world yaw axis.
        let chest_change = planar_angle(start.chest.to_mat3(), 2)
            .signed_radians_to(planar_angle(now.chest.to_mat3(), 2));
        if dt > MAX_GAP
            || now.position.distance(start.position) > 0.07
            || now.head.angle_between(start.head) > 8.0_f32.to_radians()
            || now.hip.angle_between(start.hip) > 3.0_f32.to_radians()
            || tilt_angle_between(start.chest, now.chest) > 4.5_f32.to_radians()
            || chest_change.abs() > 0.8_f32.to_radians() + elapsed * MAX_RATE
        {
            self.0 = None;
            return 0.0;
        }
        window.last = now.at;
        let dt = dt.as_secs_f32();
        let change = [
            chest_change,
            world_yaw_delta(start.hip, now.hip),
            world_yaw_delta(start.head, now.head),
        ];
        for (sum, angle) in window.sum.iter_mut().zip(change) {
            *sum += angle * dt;
        }
        let step = window.remaining.clamp(-MAX_RATE * dt, MAX_RATE * dt);
        window.remaining -= step;
        if elapsed >= WINDOW_S {
            let mean = window.sum.map(|s| s / elapsed);
            // Both means are relative to this window's start, even across the ±180° seam.
            if let Some(prev) = window.previous_mean {
                let delta = std::array::from_fn(|i| mean[i] - prev[i]);
                if let Some(last) = window.previous_change
                    && coherent_drift(last, delta)
                {
                    window.remaining = -delta[0];
                }
                window.previous_change = Some(delta);
            }
            window.previous_mean = Some(std::array::from_fn(|i| mean[i] - change[i]));
            window.start = now;
            window.sum = [0.0; 3];
        }
        step
    }
}

fn coherent_drift(last: [f32; 3], next: [f32; 3]) -> bool {
    let change = next[0] + last[0];
    if next[0] * last[0] <= 0.0
        || next[0].abs().max(last[0].abs()) > MAX_RATE * WINDOW_S
        || (next[0] - last[0]).abs() > 0.35_f32.to_radians() + 0.25 * change.abs()
    {
        return false;
    }
    // A slow swivel can leave the hip apparently locked. Check its uncorrected motion too.
    [1, 2].into_iter().all(|i| {
        let reference = next[i] + last[i];
        (change - reference).abs() > 0.45 * change.abs()
    })
}
