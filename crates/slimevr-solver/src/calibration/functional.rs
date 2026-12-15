use std::time::Duration;

use slimevr_domain::{Bone, BoneRegion, BoneSpace, MonoTime, Rotation, Vector, WorldSpace};

use super::{StepIssue, StepMotion, StepMountingAlgorithm, StepPose};

type Orientation = Rotation<BoneSpace, WorldSpace>;

pub(super) const HOLD: Duration = Duration::from_millis(240);
pub(super) const MAX_GAP: Duration = Duration::from_millis(120);
pub(super) const MAX_REST_GAP: Duration = Duration::from_millis(400);
pub(super) const MIN_RECORDING: Duration = Duration::from_millis(900);
const MIN_SHIN_BEND: f32 = 8.0 * std::f32::consts::PI / 180.0;
pub(super) const MIN_EXCURSION: f32 = 12.0 * std::f32::consts::PI / 180.0;
const MIN_ACTIVE_SECONDS: f32 = 0.28;
const MAX_RETURN: f32 = 4.0 * std::f32::consts::PI / 180.0;
const MAX_HOLD_RMS: f32 = 1.5 * std::f32::consts::PI / 180.0;
const MAX_HOLD_DRIFT: f32 = 2.0 * std::f32::consts::PI / 180.0;

pub(super) fn return_limit(motion: StepMotion, peak: f32) -> f32 {
    match motion {
        _ if motion != StepMotion::Step && peak < MIN_EXCURSION => MAX_HOLD_DRIFT,
        StepMotion::Heels | StepMotion::Lean => (0.18 * peak).clamp(MAX_RETURN, 7_f32.to_radians()),
        _ => MAX_RETURN,
    }
}

enum AxisDirection {
    Unsigned,
    Directed(f32),
}

/// Returns the residual mounting yaw; gait retains its unavoidable half-turn ambiguity.
pub(super) fn estimate(
    samples: &[StepPose],
    bone: Bone,
    motion: StepMotion,
    reference_yaw: Rotation<WorldSpace, WorldSpace>,
) -> Result<f32, StepIssue> {
    estimate_axis(
        samples,
        bone,
        motion,
        reference_yaw,
        StepMountingAlgorithm::Enhanced,
    )
}

pub(super) fn estimate_axis(
    samples: &[StepPose],
    bone: Bone,
    motion: StepMotion,
    reference_yaw: Rotation<WorldSpace, WorldSpace>,
    algorithm: StepMountingAlgorithm,
) -> Result<f32, StepIssue> {
    match fit_axis(samples, bone, motion, reference_yaw, algorithm)? {
        AxisFit::Ready(yaw) => Ok(yaw),
        AxisFit::Estimate(_) => Err(StepIssue::Weak),
    }
}

pub(super) enum AxisFit {
    Ready(f32),
    Estimate(f32),
}

pub(super) fn fit_axis(
    samples: &[StepPose],
    bone: Bone,
    motion: StepMotion,
    reference_yaw: Rotation<WorldSpace, WorldSpace>,
    algorithm: StepMountingAlgorithm,
) -> Result<AxisFit, StepIssue> {
    let quick_gait = motion == StepMotion::Step && algorithm == StepMountingAlgorithm::Quick;
    let torso_bend = motion == StepMotion::Bend && bone.region() == BoneRegion::Torso;
    let direction = if torso_bend {
        AxisDirection::Directed(-1.0)
    } else {
        motion_direction(bone, motion).ok_or(StepIssue::Weak)?
    };
    let initial = samples.first().ok_or(StepIssue::Missing)?;
    let last = samples.last().ok_or(StepIssue::Missing)?;
    let mut sparse = false;
    let mut start_index = 0;
    let allow_sparse_holds = motion != StepMotion::Step || quick_gait;
    let mut resting = allow_sparse_holds;
    for (i, pair) in samples.windows(2).enumerate() {
        let dt = pair[1].at.checked_since(pair[0].at).unwrap_or_default();
        if dt.is_zero() {
            return Err(StepIssue::Gap);
        }
        if resting && initial.rotation.angle_between(pair[1].rotation) > MAX_HOLD_DRIFT {
            resting = false;
        }
        if dt > MAX_REST_GAP {
            if !resting {
                return Err(StepIssue::Gap);
            }
            // Rebuild the starting hold after a sleeping tracker wakes; never interpolate the gap.
            start_index = i + 1;
            sparse = false;
        } else {
            sparse |= dt > MAX_GAP;
        }
    }
    let samples = &samples[start_index..];
    let first = &samples[0];
    if sparse {
        if !allow_sparse_holds {
            return Err(StepIssue::Gap);
        }
        // A resting IMU can transmit at 3–8 Hz. Never bridge a hole inside an excursion.
        let near = |p: &StepPose, anchor: &StepPose| {
            p.rotation.angle_between(anchor.rotation) <= MAX_HOLD_DRIFT
        };
        let start = samples.iter().take_while(|p| near(p, first)).count();
        let end = samples.iter().rev().take_while(|p| near(p, last)).count();
        if start < 3 || end < 3 {
            return Err(StepIssue::Gap);
        }
        if start + end < samples.len()
            && samples[start - 1..=samples.len() - end]
                .windows(2)
                .any(|pair| pair[1].at.checked_since(pair[0].at).unwrap_or_default() > MAX_GAP)
        {
            return Err(StepIssue::Gap);
        }
    }
    if last.at.checked_since(first.at).unwrap_or_default() < MIN_RECORDING {
        return Err(StepIssue::Weak);
    }

    let pre_end = MonoTime::from_elapsed(first.at.as_duration() + HOLD);
    let post_start = MonoTime::from_elapsed(last.at.as_duration().saturating_sub(HOLD));
    let neutral = quiet_hold(samples, first.at, pre_end).ok_or(StepIssue::Moving)?;
    let returned = quiet_hold(samples, post_start, last.at).ok_or(StepIssue::Moving)?;
    let closure = neutral.angle_between(returned);

    let shin_bend =
        motion == StepMotion::Bend && matches!(bone, Bone::LeftLowerLeg | Bone::RightLowerLeg);
    let delta = |q: Orientation| {
        let relative = q * neutral.inverse();
        let v = if shin_bend || torso_bend || quick_gait {
            // Axial twist changes heading without changing the segment's inclination.
            let (swing, twist) = relative.swing_twist_y();
            let [x, _, z] = rotation_vector(swing).0;
            Vector::new(x, rotation_vector(twist).0[1], z)
        } else {
            rotation_vector(relative)
        };
        reference_yaw.inverse().rotate_vector(v)
    };
    let mut xx = 0.0;
    let mut xz = 0.0;
    let mut zz = 0.0;
    let mut total = 0.0;
    let mut vertical = 0.0;
    let mut twist_x = 0.0;
    let mut twist_z = 0.0;
    for (a, b, dt) in clipped_segments(samples, pre_end, post_start) {
        for q in [a, b] {
            let v = delta(q);
            let weight = 0.5 * dt;
            xx += v.0[0] * v.0[0] * weight;
            xz += v.0[0] * v.0[2] * weight;
            zz += v.0[2] * v.0[2] * weight;
            vertical += v.0[1] * v.0[1] * weight;
            if shin_bend {
                twist_x += v.0[0] * v.0[1] * weight;
                twist_z += v.0[2] * v.0[1] * weight;
            }
            total += v.length_sq() * weight;
        }
    }
    if !total.is_finite() || total <= f32::MIN_POSITIVE {
        return Err(StepIssue::Weak);
    }
    let eigenvalue = 0.5 * (xx + zz + (xx - zz).hypot(2.0 * xz));
    let angle = 0.5 * (2.0 * xz).atan2(xx - zz);
    let mut axis = Vector::new(angle.cos(), 0.0, angle.sin());
    let mut peak = 0.0_f32;
    let mut peak_twist = 0.0_f32;
    for sample in samples {
        let v = delta(sample.rotation);
        // Near a half turn the shortest quaternion logarithm cannot retain excursion direction.
        if v.length() > 170.0_f32.to_radians() {
            return Err(StepIssue::Inconsistent);
        }
        peak_twist = peak_twist.max(v.0[1].abs());
        peak = peak.max(v.dot(axis).abs());
    }
    let closed = if quick_gait {
        closure <= 6_f32.to_radians()
    } else {
        closure <= return_limit(motion, peak)
            && (closure <= MAX_RETURN || eigenvalue >= 0.95 * total)
    };
    if !closed {
        return Err(StepIssue::Moving);
    }
    // With planted heels, even a clear squat can rotate the shin much less than the thigh.
    let shallow_shin = shin_bend && peak < MIN_EXCURSION;
    let min_excursion = if torso_bend {
        20_f32.to_radians()
    } else if shallow_shin {
        MIN_SHIN_BEND
    } else {
        MIN_EXCURSION
    };
    // A small directed movement still supplies a sign if it follows one axis and returns cleanly.
    let estimate = peak < min_excursion;
    let support_floor = if estimate {
        if motion == StepMotion::Step
            || torso_bend
            || peak < 4_f32.to_radians()
            || eigenvalue < 0.95 * total
        {
            return Err(StepIssue::Weak);
        }
        4_f32.to_radians()
    } else {
        6_f32.to_radians()
    };
    let min_purity = if shallow_shin || torso_bend {
        0.95
    } else if motion == StepMotion::Step {
        0.86
    } else {
        0.90
    };
    if quick_gait {
        let swing = xx + zz;
        if eigenvalue < min_purity * swing
            || vertical > 0.5 * swing
            || peak_twist > 20_f32.to_radians()
        {
            return Err(StepIssue::Inconsistent);
        }
    } else if shin_bend {
        let swing = xx + zz;
        if eigenvalue < min_purity * swing {
            return Err(StepIssue::Inconsistent);
        }
        if peak_twist > 12_f32.to_radians() || vertical > 0.25 * swing {
            // A deep bend can drive axial twist. An independent pivot must not supply that evidence.
            let coupling = twist_x * axis.0[0] + twist_z * axis.0[2];
            if peak < 20_f32.to_radians()
                || peak_twist > 18_f32.to_radians()
                || eigenvalue < 0.95 * swing
                || vertical > 0.36 * swing
                || coupling * coupling < 0.95 * 0.95 * eigenvalue * vertical
            {
                return Err(StepIssue::Inconsistent);
            }
        }
    } else if eigenvalue < min_purity * total || vertical > 0.10 * total {
        return Err(StepIssue::Inconsistent);
    }

    let support_threshold = (0.4 * peak).max(support_floor);
    let sign_threshold = (0.25 * peak).max(support_floor);
    let excursion_threshold = 0.85 * if estimate { peak } else { min_excursion };
    let mut first_sign = None;
    let mut active_seconds = 0.0;
    let mut excursion_seconds = 0.0;
    let mut opposite_energy = 0.0;
    let mut axial_energy = 0.0;
    for (a, b, dt) in clipped_segments(samples, pre_end, post_start) {
        for q in [a, b] {
            let p = delta(q).dot(axis);
            if p.abs() >= sign_threshold && first_sign.is_none() {
                first_sign = Some(p.signum());
            }
            let weight = 0.5 * dt;
            if p.abs() >= support_threshold {
                active_seconds += weight;
            }
            if p.abs() >= excursion_threshold {
                excursion_seconds += weight;
            }
            axial_energy += p * p * weight;
            if first_sign.is_some_and(|sign| p * sign < -sign_threshold) {
                opposite_energy += p * p * weight;
            }
        }
    }
    let min_active = if quick_gait { 0.15 } else { MIN_ACTIVE_SECONDS };
    if active_seconds < min_active || excursion_seconds < 0.12 {
        return Err(StepIssue::Weak);
    }
    if let AxisDirection::Directed(expected_sign) = direction {
        if opposite_energy > 0.04 * axial_energy {
            return Err(StepIssue::Inconsistent);
        }
        axis = axis.scale(first_sign.ok_or(StepIssue::Weak)? * expected_sign);
    }
    let yaw = (-axis.0[2]).atan2(axis.0[0]);
    Ok(if estimate {
        AxisFit::Estimate(yaw)
    } else {
        AxisFit::Ready(yaw)
    })
}

pub(super) fn supports(bone: Bone, motion: StepMotion) -> bool {
    motion_direction(bone, motion).is_some()
}

fn motion_direction(bone: Bone, motion: StepMotion) -> Option<AxisDirection> {
    use Bone::*;
    match motion {
        StepMotion::Step
            if matches!(
                bone,
                LeftUpperLeg | RightUpperLeg | LeftLowerLeg | RightLowerLeg | LeftFoot | RightFoot
            ) =>
        {
            Some(AxisDirection::Unsigned)
        }
        StepMotion::Bend => match bone {
            LeftUpperLeg | RightUpperLeg => Some(AxisDirection::Directed(1.0)),
            LeftLowerLeg | RightLowerLeg => Some(AxisDirection::Directed(-1.0)),
            _ => None,
        },
        StepMotion::Heels if matches!(bone, LeftFoot | RightFoot) => {
            Some(AxisDirection::Directed(-1.0))
        }
        StepMotion::Arms
            if matches!(
                bone,
                LeftUpperArm | RightUpperArm | LeftLowerArm | RightLowerArm | LeftHand | RightHand
            ) =>
        {
            Some(AxisDirection::Directed(1.0))
        }
        StepMotion::Lean if bone.region() == BoneRegion::Torso => {
            Some(AxisDirection::Directed(-1.0))
        }
        _ => None,
    }
}

fn rotation_vector(q: Rotation<WorldSpace, WorldSpace>) -> Vector<WorldSpace> {
    let [mut x, mut y, mut z, mut w] = q.xyzw();
    if w < 0.0 {
        [x, y, z, w] = [-x, -y, -z, -w];
    }
    let sine = x.hypot(y).hypot(z);
    let scale = if sine < 1e-6 {
        2.0
    } else {
        2.0 * sine.atan2(w) / sine
    };
    Vector::new(x * scale, y * scale, z * scale)
}

fn clipped_segments(
    samples: &[StepPose],
    start: MonoTime,
    end: MonoTime,
) -> impl Iterator<Item = (Orientation, Orientation, f32)> + '_ {
    samples.windows(2).filter_map(move |pair| {
        let a = pair[0];
        let b = pair[1];
        let lo = start.max(a.at);
        let hi = end.min(b.at);
        let dt = hi.checked_since(lo)?.as_secs_f32();
        if dt <= 0.0 {
            return None;
        }
        let span = b.at.checked_since(a.at)?.as_secs_f32();
        let t0 = lo.checked_since(a.at)?.as_secs_f32() / span;
        let t1 = hi.checked_since(a.at)?.as_secs_f32() / span;
        Some((
            a.rotation.slerp(b.rotation, t0),
            a.rotation.slerp(b.rotation, t1),
            dt,
        ))
    })
}

fn mean_rotation(samples: &[StepPose], start: MonoTime, end: MonoTime) -> Option<Orientation> {
    let reference = samples.first()?.rotation.xyzw();
    let mut sum = [0.0; 4];
    for (a, b, dt) in clipped_segments(samples, start, end) {
        for q in [a, b] {
            let xyzw = q.xyzw();
            let dot: f32 = reference.iter().zip(xyzw).map(|(a, b)| a * b).sum();
            let weight = if dot < 0.0 { -dt } else { dt };
            for (sum, value) in sum.iter_mut().zip(xyzw) {
                *sum += value * weight;
            }
        }
    }
    Rotation::try_from_xyzw(sum).ok()
}

fn quiet_hold(samples: &[StepPose], start: MonoTime, end: MonoTime) -> Option<Orientation> {
    let mean = mean_rotation(samples, start, end)?;
    let mut energy = 0.0;
    let mut seconds = 0.0;
    for (a, b, dt) in clipped_segments(samples, start, end) {
        for q in [a, b] {
            let error = mean.angle_between(q);
            if error > MAX_RETURN {
                return None;
            }
            energy += error * error * (0.5 * dt);
        }
        seconds += dt;
    }
    if energy > MAX_HOLD_RMS * MAX_HOLD_RMS * seconds {
        return None;
    }
    let midpoint = MonoTime::from_elapsed(start.as_duration() + HOLD / 2);
    let begin = mean_rotation(samples, start, midpoint)?;
    let end = mean_rotation(samples, midpoint, end)?;
    (begin.angle_between(end) <= MAX_HOLD_DRIFT).then_some(mean)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pose_recording(
        world_yaw: f32,
        residual: f32,
        mut excursion: impl FnMut(f32) -> Rotation<WorldSpace, WorldSpace>,
    ) -> Vec<StepPose> {
        let heading = crate::yaw_rotation(world_yaw);
        let error = crate::yaw_rotation(residual);
        let neutral = heading * Orientation::from_euler_yxz(-0.13, 0.0, 0.08);
        (0..=160)
            .map(|i| {
                let t = i as f32 * 0.02;
                StepPose {
                    at: MonoTime::from_elapsed(Duration::from_millis(i * 20)),
                    rotation: (error
                        * heading
                        * excursion(t)
                        * heading.inverse()
                        * error.inverse()
                        * neutral)
                        .into_space(),
                }
            })
            .collect()
    }

    fn envelope(t: f32) -> f32 {
        if !(0.5..=2.5).contains(&t) {
            0.0
        } else {
            ((t - 0.5) * std::f32::consts::FRAC_PI_2).sin()
        }
    }

    fn pitch(angle: f32) -> Rotation<WorldSpace, WorldSpace> {
        Rotation::from_axis_angle(Vector::X, angle)
    }

    fn assert_yaw(actual: Result<f32, StepIssue>, expected: f32) {
        let actual = actual.expect("supported rotation should yield mounting yaw");
        let error = (actual - expected).sin().atan2((actual - expected).cos());
        assert!(
            error.abs() < 1.5_f32.to_radians(),
            "yaw {actual}, expected {expected}"
        );
    }

    #[test]
    fn directed_actions_resolve_yaw_with_nontrivial_initial_world_heading() {
        for (bone, motion, sign) in [
            (Bone::LeftUpperLeg, StepMotion::Bend, 1.0),
            (Bone::RightLowerLeg, StepMotion::Bend, -1.0),
            (Bone::LeftFoot, StepMotion::Heels, -1.0),
            (Bone::LeftUpperArm, StepMotion::Arms, 1.0),
            (Bone::RightUpperArm, StepMotion::Arms, 1.0),
            (Bone::LeftLowerArm, StepMotion::Arms, 1.0),
            (Bone::RightLowerArm, StepMotion::Arms, 1.0),
            (Bone::LeftHand, StepMotion::Arms, 1.0),
            (Bone::RightHand, StepMotion::Arms, 1.0),
            (Bone::UpperChest, StepMotion::Lean, -1.0),
            (Bone::Hip, StepMotion::Lean, -1.0),
        ] {
            for world_yaw in [-2.1, 0.73, 2.8] {
                for residual in [-2.5, -0.63, 0.45, 2.4] {
                    let samples =
                        pose_recording(world_yaw, residual, |t| pitch(sign * 0.65 * envelope(t)));
                    assert_yaw(
                        estimate(
                            &samples,
                            bone,
                            motion,
                            Rotation::from_axis_angle(Vector::Y, world_yaw),
                        ),
                        residual,
                    );
                }
            }
        }
    }

    #[test]
    fn reversing_initial_motion_changes_directed_yaw_by_half_a_turn() {
        let samples = pose_recording(1.3, -0.4, |t| pitch(-0.6 * envelope(t)));
        let reference = Rotation::from_axis_angle(Vector::Y, 1.3);
        assert_yaw(
            estimate(&samples, Bone::LeftUpperLeg, StepMotion::Bend, reference),
            std::f32::consts::PI - 0.4,
        );
        assert_yaw(
            estimate(&samples, Bone::LeftLowerLeg, StepMotion::Bend, reference),
            -0.4,
        );
    }

    #[test]
    fn gait_uses_unsigned_primary_axis_for_both_legs_and_feet() {
        let reference = Rotation::from_axis_angle(Vector::Y, -1.7);
        for bone in [
            Bone::LeftUpperLeg,
            Bone::RightLowerLeg,
            Bone::LeftFoot,
            Bone::RightFoot,
        ] {
            for sign in [-1.0, 1.0] {
                let samples = pose_recording(-1.7, 2.5, |t| pitch(sign * 0.5 * envelope(t)));
                let yaw = estimate(&samples, bone, StepMotion::Step, reference)
                    .expect("leg axis should be observable");
                assert!((2.0 * (yaw - 2.5)).cos() > 0.9999, "axis yaw {yaw}");
            }
        }
        let samples = pose_recording(-1.7, 0.3, |t| pitch(0.5 * envelope(t)));
        assert!(estimate(&samples, Bone::UpperChest, StepMotion::Step, reference).is_err());
    }

    #[test]
    fn noisy_partial_range_rotation_keeps_yaw_without_acceleration_or_gyro() {
        let mut samples = pose_recording(2.2, -1.2, |t| pitch(-0.32 * envelope(t)));
        for (i, sample) in samples.iter_mut().enumerate() {
            let noise = Rotation::from_euler_yxz(
                (i as f32 * 1.7).sin() * 0.008,
                (i as f32 * 2.3).cos() * 0.006,
                (i as f32 * 0.9).sin() * 0.009,
            );
            sample.rotation = noise * sample.rotation;
            if i % 3 == 0 {
                sample.rotation = Rotation::try_from_xyzw(sample.rotation.xyzw().map(|x| -x))
                    .expect("quaternion twin remains valid");
            }
        }
        assert_yaw(
            estimate(
                &samples,
                Bone::RightFoot,
                StepMotion::Heels,
                Rotation::from_axis_angle(Vector::Y, 2.2),
            ),
            -1.2,
        );
    }

    #[test]
    fn small_shin_bends_need_clean_sustained_direction_and_a_stable_return() {
        let reference = Rotation::IDENTITY;
        let fit = |samples: &[StepPose]| {
            estimate(samples, Bone::RightLowerLeg, StepMotion::Bend, reference)
        };
        let samples = pose_recording(0.0, -1.2, |t| pitch(-0.17 * envelope(t)));
        assert_yaw(fit(&samples), -1.2);
        assert_eq!(
            estimate(&samples, Bone::RightLowerLeg, StepMotion::Step, reference),
            Err(StepIssue::Weak)
        );
        assert_eq!(
            estimate(&samples, Bone::LeftUpperLeg, StepMotion::Bend, reference),
            Err(StepIssue::Weak)
        );
        let weak = pose_recording(0.0, -1.2, |t| pitch(-0.1 * envelope(t)));
        assert_eq!(fit(&weak), Err(StepIssue::Weak));
        let brief = pose_recording(0.0, -1.2, |t| {
            pitch(if (1.3..1.4).contains(&t) { -0.18 } else { 0.0 })
        });
        assert_eq!(fit(&brief), Err(StepIssue::Weak));
        let drift = pose_recording(0.0, -1.2, |t| pitch(-0.17 * envelope(t) - 0.05 * (t / 3.2)));
        assert_eq!(fit(&drift), Err(StepIssue::Moving));
        let mixed = pose_recording(0.0, -1.2, |t| {
            pitch(-0.17 * envelope(t))
                * Rotation::from_axis_angle(Vector::Z, 0.09 * (7.0 * t).sin() * envelope(t))
        });
        assert_eq!(fit(&mixed), Err(StepIssue::Inconsistent));
        let mut missing = samples;
        missing.retain(|p| !(1.0..1.3).contains(&p.at.as_duration().as_secs_f32()));
        assert_eq!(fit(&missing), Err(StepIssue::Gap));
    }

    #[test]
    fn shin_flexion_retains_its_direction_with_bounded_axial_twist() {
        for (bone, residual) in [(Bone::LeftLowerLeg, 1.37), (Bone::RightLowerLeg, -1.28)] {
            for twist in [-8.0_f32, 8.0, 18.0] {
                let samples = pose_recording(0.7, residual, |t| {
                    pitch(-18.0_f32.to_radians() * envelope(t))
                        * crate::yaw_rotation(twist.to_radians() * envelope(t))
                });
                let fit = estimate(&samples, bone, StepMotion::Bend, crate::yaw_rotation(0.7));
                if twist.abs() <= 8.0 {
                    assert_yaw(fit, residual);
                } else {
                    assert_eq!(fit, Err(StepIssue::Inconsistent));
                }
            }
        }
    }

    #[test]
    fn deep_bends_distinguish_coupled_twist_from_an_independent_pivot() {
        for (bone, sign) in [(Bone::LeftLowerLeg, -1.0), (Bone::RightLowerLeg, 1.0)] {
            let fit = |twist: f32, delay: f32| {
                let samples = pose_recording(-1.1, 2.3, |t| {
                    pitch(-26_f32.to_radians() * envelope(t))
                        * crate::yaw_rotation(sign * twist.to_radians() * envelope(t - delay))
                });
                estimate(&samples, bone, StepMotion::Bend, crate::yaw_rotation(-1.1))
            };
            assert_yaw(fit(14.0, 0.0), 2.3);
            assert_eq!(fit(14.0, 0.4), Err(StepIssue::Inconsistent));
            assert_eq!(fit(17.0, 0.0), Err(StepIssue::Inconsistent));
        }
    }

    #[test]
    fn settled_return_scales_with_clear_heel_raises_and_hip_hinges_only() {
        let fit = |bone, motion, peak: f32, end: f32| {
            let samples = pose_recording(0.7, -0.6, |t| {
                let offset = end * ((t - 1.5) / 1.0).clamp(0.0, 1.0);
                pitch((-peak * envelope(t) + offset).to_radians())
            });
            estimate(&samples, bone, motion, crate::yaw_rotation(0.7))
        };
        for (bone, motion) in [
            (Bone::RightFoot, StepMotion::Heels),
            (Bone::Hip, StepMotion::Lean),
        ] {
            assert_yaw(fit(bone, motion, 44.0, 5.5), -0.6);
            assert_eq!(fit(bone, motion, 20.0, 5.5), Err(StepIssue::Moving));
            assert_eq!(fit(bone, motion, 52.0, -9.0), Err(StepIssue::Moving));
        }
        assert_eq!(
            fit(Bone::LeftFoot, StepMotion::Step, 45.0, 5.5),
            Err(StepIssue::Moving)
        );
    }

    #[test]
    fn a_long_idle_gap_requires_a_new_baseline_before_liftoff() {
        let mut samples = pose_recording(0.0, 1.0, |t| pitch(-0.75 * envelope(t - 0.4)));
        let fit =
            |s: &[StepPose]| estimate(s, Bone::LeftFoot, StepMotion::Heels, Rotation::IDENTITY);
        samples.retain(|p| !(20..500).contains(&p.at.as_duration().as_millis()));
        assert_yaw(fit(&samples), 1.0);
        samples.retain(|p| !(1200..1800).contains(&p.at.as_duration().as_millis()));
        assert_eq!(fit(&samples), Err(StepIssue::Gap));
    }

    #[test]
    fn quick_stride_accepts_idle_throttling_but_not_a_gap_during_swing() {
        let mut samples = pose_recording(0.0, 1.0, |t| pitch(-0.75 * envelope(t)));
        let fit = |poses: &[StepPose]| {
            estimate_axis(
                poses,
                Bone::LeftFoot,
                StepMotion::Step,
                Rotation::IDENTITY,
                StepMountingAlgorithm::Quick,
            )
        };
        samples.retain(|p| {
            let ms = p.at.as_duration().as_millis();
            (400..=2600).contains(&ms) || ms % 200 == 0
        });
        assert!(fit(&samples).is_ok());
        samples.retain(|p| !(1380..1620).contains(&p.at.as_duration().as_millis()));
        assert_eq!(fit(&samples), Err(StepIssue::Gap));
    }

    #[test]
    fn sparse_stance_is_distinct_from_losing_the_heel_raise() {
        for (bone, peak) in [(Bone::LeftFoot, -39.0_f32), (Bone::RightFoot, -41.0)] {
            let mut samples = pose_recording(-0.6, 2.8, |t| pitch(peak.to_radians() * envelope(t)));
            let fit = |poses: &[StepPose]| {
                estimate(poses, bone, StepMotion::Heels, crate::yaw_rotation(-0.6))
            };
            samples.retain(|p| {
                let ms = p.at.as_duration().as_millis();
                (400..=2600).contains(&ms) || ms % 200 == 0
            });
            assert_yaw(fit(&samples), 2.8);
            let mut peak_gap = samples.clone();
            peak_gap.retain(|p| !(1380..1620).contains(&p.at.as_duration().as_millis()));
            assert_eq!(fit(&peak_gap), Err(StepIssue::Gap));
            samples.retain(|p| !(700..920).contains(&p.at.as_duration().as_millis()));
            assert_eq!(fit(&samples), Err(StepIssue::Gap));
        }
    }

    #[test]
    fn weak_off_axis_and_incomplete_returns_are_rejected() {
        let reference = Rotation::IDENTITY;
        let weak = pose_recording(0.0, 0.4, |t| pitch(0.1 * envelope(t)));
        let vertical = pose_recording(0.0, 0.4, |t| {
            Rotation::from_axis_angle(Vector::Y, 0.5 * envelope(t))
        });
        let mixed = pose_recording(0.0, 0.4, |t| {
            pitch(0.5 * envelope(t))
                * Rotation::from_axis_angle(Vector::Z, 0.4 * (t * 7.0).sin() * envelope(t))
        });
        let incomplete = pose_recording(0.0, 0.4, |t| {
            pitch(if t > 2.5 {
                0.16
            } else {
                (0.6 * envelope(t)).max(0.16 * (t / 2.5).min(1.0))
            })
        });
        let lever_arm_only = pose_recording(0.0, 0.4, |_| Rotation::IDENTITY);
        for samples in [weak, vertical, mixed, incomplete, lever_arm_only] {
            assert!(estimate(&samples, Bone::LeftUpperLeg, StepMotion::Bend, reference).is_err());
        }
    }

    #[test]
    fn missing_holds_gaps_and_packet_bursts_cannot_supply_time_support() {
        let reference = Rotation::IDENTITY;
        let no_pre_hold = pose_recording(0.0, 0.0, |t| pitch(0.6 * (t * 1.2).sin()));
        let no_post_hold = pose_recording(0.0, 0.0, |t| {
            pitch(if t < 2.6 {
                0.6 * envelope(t)
            } else {
                (t - 2.6) * 0.6
            })
        });
        let mut gap = pose_recording(0.0, 0.0, |t| pitch(0.6 * envelope(t)));
        gap.retain(|sample| !(1.0..1.3).contains(&sample.at.as_duration().as_secs_f32()));
        let mut burst = pose_recording(0.0, 0.0, |t| pitch(0.6 * envelope(t)));
        for sample in &mut burst {
            sample.at = MonoTime::from_elapsed(sample.at.as_duration() / 20);
        }
        let brief = pose_recording(0.0, 0.0, |t| {
            pitch(if (1.5..1.6).contains(&t) { 0.6 } else { 0.0 })
        });
        let mostly_weak = pose_recording(0.0, 0.0, |t| {
            pitch(if (1.5..1.54).contains(&t) {
                0.24
            } else {
                0.14 * envelope(t)
            })
        });
        for samples in [no_pre_hold, no_post_hold, gap, burst, brief, mostly_weak] {
            assert!(estimate(&samples, Bone::RightUpperLeg, StepMotion::Bend, reference).is_err());
        }
    }

    #[test]
    fn direction_changing_supplement_is_not_treated_as_one_outward_action() {
        let samples = pose_recording(0.4, 0.8, |t| {
            pitch(if (0.5..=2.5).contains(&t) {
                0.5 * ((t - 0.5) * std::f32::consts::PI).sin()
            } else {
                0.0
            })
        });
        let reference = Rotation::from_axis_angle(Vector::Y, 0.4);
        assert_eq!(
            estimate(&samples, Bone::UpperChest, StepMotion::Lean, reference),
            Err(StepIssue::Inconsistent)
        );
        assert_yaw(
            estimate(&samples, Bone::LeftFoot, StepMotion::Step, reference),
            0.8,
        );
    }
}
