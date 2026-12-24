use std::time::Duration;

use dangofbt_domain::{Bone, BoneRegion, BoneSpace, MonoTime, Rotation, Vector, WorldSpace};

use super::{StepAxisReport, StepIssue, StepMotion, StepMountingAlgorithm, StepPose};

type Orientation = Rotation<BoneSpace, WorldSpace>;

pub(super) const HOLD: Duration = Duration::from_millis(240);
pub(super) const MAX_GAP: Duration = Duration::from_millis(120);
pub(super) const MAX_REST_GAP: Duration = Duration::from_millis(400);
pub(super) const MIN_RECORDING: Duration = Duration::from_millis(900);
const MIN_SHIN_BEND: f32 = 8.0 * std::f32::consts::PI / 180.0;
pub(super) const MIN_EXCURSION: f32 = 12.0 * std::f32::consts::PI / 180.0;
const MIN_ACTIVE_SECONDS: f32 = 0.28;
const MIN_EXCURSION_SECONDS: f32 = 0.12;
const MAX_CURVED_STRIDE_RATIO: f32 = 0.18;
const MAX_CROSS_RATIO: f32 = 0.24;
const MIN_OFF_AXIS_FLOOR: f32 = 4.0 * std::f32::consts::PI / 180.0;
const MAX_RETURN: f32 = 4.0 * std::f32::consts::PI / 180.0;
const MAX_HOLD_RMS: f32 = 1.5 * std::f32::consts::PI / 180.0;
const MAX_HOLD_DRIFT: f32 = 2.0 * std::f32::consts::PI / 180.0;

fn thigh_bend(bone: Bone, motion: StepMotion) -> bool {
    motion == StepMotion::Bend && matches!(bone, Bone::LeftUpperLeg | Bone::RightUpperLeg)
}

pub(super) fn return_limit(bone: Bone, motion: StepMotion, peak: f32) -> f32 {
    if motion != StepMotion::Step && peak < MIN_EXCURSION {
        MAX_HOLD_DRIFT
    } else if motion == StepMotion::Lean {
        (0.18 * peak).clamp(MAX_RETURN, 8.5_f32.to_radians())
    } else if motion == StepMotion::Heels || (motion == StepMotion::Bend && supports(bone, motion))
    {
        (0.18 * peak).clamp(MAX_RETURN, 7_f32.to_radians())
    } else {
        MAX_RETURN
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
    match fit_axis(
        samples,
        bone,
        motion,
        reference_yaw,
        algorithm,
        Evidence::None,
    )? {
        AxisFit::Ready(yaw) => Ok(yaw),
        AxisFit::Estimate(yaw) if algorithm == StepMountingAlgorithm::Quick => Ok(yaw),
        AxisFit::Estimate(_) => Err(StepIssue::Weak),
    }
}

pub(super) enum AxisFit {
    Ready(f32),
    Estimate(f32),
}

#[derive(Default)]
pub(super) struct StrideArc {
    peak: f32,
    seconds: f32,
    x: f32,
    z: f32,
}

impl StrideArc {
    pub(super) fn yaw(&self) -> Option<f32> {
        (self.peak >= MIN_EXCURSION && self.seconds >= MIN_EXCURSION_SECONDS)
            .then(|| (-self.z).atan2(self.x))
    }
}

pub(super) enum Evidence<'a> {
    None,
    StrideArcs(&'a mut [StrideArc; 2]),
    HeelTravel,
}

pub(super) fn fit_axis(
    samples: &[StepPose],
    bone: Bone,
    motion: StepMotion,
    reference_yaw: Rotation<WorldSpace, WorldSpace>,
    algorithm: StepMountingAlgorithm,
    evidence: Evidence<'_>,
) -> Result<AxisFit, StepIssue> {
    solve_axis(
        samples,
        bone,
        motion,
        reference_yaw,
        algorithm,
        None,
        evidence,
    )
    .map_err(|(issue, _)| issue)
}

pub(super) fn diagnose_axis(
    samples: &[StepPose],
    bone: Bone,
    motion: StepMotion,
    reference_yaw: Rotation<WorldSpace, WorldSpace>,
) -> StepAxisReport {
    let mut report = StepAxisReport::new(StepIssue::Ready, "ready");
    match solve_axis(
        samples,
        bone,
        motion,
        reference_yaw,
        StepMountingAlgorithm::Enhanced,
        Some(&mut report),
        Evidence::None,
    ) {
        Ok(AxisFit::Ready(_)) => {}
        Ok(AxisFit::Estimate(_)) => {
            report.issue = StepIssue::ReadyEstimate;
            report.reason = "estimate";
        }
        Err((issue, reason)) => {
            report.issue = issue;
            report.reason = reason;
        }
    }
    report
}

fn solve_axis(
    samples: &[StepPose],
    bone: Bone,
    motion: StepMotion,
    reference_yaw: Rotation<WorldSpace, WorldSpace>,
    algorithm: StepMountingAlgorithm,
    mut report: Option<&mut StepAxisReport>,
    evidence: Evidence<'_>,
) -> Result<AxisFit, (StepIssue, &'static str)> {
    let quick_gait = motion == StepMotion::Step && algorithm == StepMountingAlgorithm::Quick;
    let torso_bend = motion == StepMotion::Bend && bone.region() == BoneRegion::Torso;
    let direction = if torso_bend {
        AxisDirection::Directed(-1.0)
    } else {
        motion_direction(bone, motion).ok_or((StepIssue::Weak, "unsupported_motion"))?
    };
    let Some((initial, last)) = samples.first().zip(samples.last()) else {
        return Err((StepIssue::Missing, "no_samples"));
    };
    let mut sparse = false;
    let mut start_index = 0;
    let allow_sparse_holds = motion != StepMotion::Step || quick_gait;
    let mut resting = allow_sparse_holds;
    for (i, pair) in samples.windows(2).enumerate() {
        let dt = pair[1].at.checked_since(pair[0].at).unwrap_or_default();
        if dt.is_zero() {
            return Err((StepIssue::Gap, "nonmonotonic_time"));
        }
        if resting && initial.rotation.angle_between(pair[1].rotation) > MAX_HOLD_DRIFT {
            resting = false;
        }
        if dt > MAX_REST_GAP {
            if !resting {
                return Err((StepIssue::Gap, "long_gap"));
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
            return Err((StepIssue::Gap, "sample_gap"));
        }
        // A resting IMU can transmit at 3–8 Hz. Never bridge a hole inside an excursion.
        let near = |p: &StepPose, anchor: &StepPose| {
            p.rotation.angle_between(anchor.rotation) <= MAX_HOLD_DRIFT
        };
        let start = samples.iter().take_while(|p| near(p, first)).count();
        let end = samples.iter().rev().take_while(|p| near(p, last)).count();
        if start < 3 || end < 3 {
            return Err((StepIssue::Gap, "sparse_hold"));
        }
        if start + end < samples.len()
            && samples[start - 1..=samples.len() - end]
                .windows(2)
                .any(|pair| pair[1].at.checked_since(pair[0].at).unwrap_or_default() > MAX_GAP)
        {
            return Err((StepIssue::Gap, "motion_gap"));
        }
    }
    if last.at.checked_since(first.at).unwrap_or_default() < MIN_RECORDING {
        return Err((StepIssue::Weak, "short_recording"));
    }

    let pre_end = MonoTime::from_elapsed(first.at.as_duration() + HOLD);
    let post_start = MonoTime::from_elapsed(last.at.as_duration().saturating_sub(HOLD));
    let neutral = quiet_hold(samples, first.at, pre_end, report.as_deref_mut());
    if neutral.is_none() && report.is_none() {
        return Err((StepIssue::Moving, "start_hold"));
    }
    let returned = quiet_hold(samples, post_start, last.at, report.as_deref_mut());
    let neutral = neutral.ok_or((StepIssue::Moving, "start_hold"))?;
    let returned = returned.ok_or((StepIssue::Moving, "end_hold"))?;
    let closure = neutral.angle_between(returned);
    if let Some(r) = report.as_deref_mut() {
        r.closure_deg = Some(closure.to_degrees());
    }

    let shin_bend =
        motion == StepMotion::Bend && matches!(bone, Bone::LeftLowerLeg | Bone::RightLowerLeg);
    let thigh_bend = algorithm == StepMountingAlgorithm::Enhanced && thigh_bend(bone, motion);
    let leg_bend = shin_bend || thigh_bend;
    let heels = motion == StepMotion::Heels && algorithm == StepMountingAlgorithm::Enhanced;
    let delta = |q: Orientation| {
        let relative = q * neutral.inverse();
        let v = if leg_bend
            || heels
            || torso_bend
            || matches!(motion, StepMotion::Step | StepMotion::Lean)
        {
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
            if leg_bend || heels {
                twist_x += v.0[0] * v.0[1] * weight;
                twist_z += v.0[2] * v.0[1] * weight;
            }
            total += v.length_sq() * weight;
        }
    }
    if !total.is_finite() || total <= f32::MIN_POSITIVE {
        return Err((StepIssue::Weak, "no_energy"));
    }
    let eigenvalue = 0.5 * (xx + zz + (xx - zz).hypot(2.0 * xz));
    let angle = 0.5 * (2.0 * xz).atan2(xx - zz);
    let axis = Vector::new(angle.cos(), 0.0, angle.sin());
    let swing = xx + zz;
    let purity_energy = if leg_bend || heels || quick_gait {
        swing
    } else {
        total
    };
    if let Some(r) = report.as_deref_mut()
        && purity_energy > 0.0
    {
        r.purity = Some((eigenvalue / purity_energy).min(1.0));
    }
    let mut peak = 0.0_f32;
    let mut peak_at = first.at;
    let mut peak_twist = 0.0_f32;
    let mut cross_peak = 0.0_f32;
    let mut stride_peaks = [0.0_f32; 2];
    let mut independent_twist = 0.0_f32;
    let coupling = twist_x * axis.0[0] + twist_z * axis.0[2];
    let twist_per_radian = coupling / eigenvalue.max(f32::MIN_POSITIVE);
    for sample in samples {
        let v = delta(sample.rotation);
        // Near a half turn the shortest quaternion logarithm cannot retain excursion direction.
        if v.length() > 170.0_f32.to_radians() {
            return Err((StepIssue::Inconsistent, "half_turn"));
        }
        peak_twist = peak_twist.max(v.0[1].abs());
        let along = v.dot(axis);
        if along.abs() > peak {
            peak = along.abs();
            peak_at = sample.at;
        }
        if leg_bend || heels || motion == StepMotion::Step {
            // A brief balance correction can disappear in whole-window energy and closure.
            cross_peak = cross_peak.max((v.0[0] * axis.0[2] - v.0[2] * axis.0[0]).abs());
            if motion == StepMotion::Step {
                let side = &mut stride_peaks[usize::from(along > 0.0)];
                *side = side.max(along.abs());
            } else if heels {
                independent_twist =
                    independent_twist.max((v.0[1] - along * twist_per_radian).abs());
            }
        }
    }
    if let Some(r) = report.as_deref_mut() {
        r.twist_deg = Some(peak_twist.to_degrees());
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
    let limit = if quick_gait {
        6_f32.to_radians()
    } else {
        return_limit(bone, motion, peak)
    };
    let closure_energy = if leg_bend || heels || motion == StepMotion::Lean {
        swing
    } else {
        total
    };
    let (cross_ratio, off_axis_floor) = if motion == StepMotion::Step {
        (MAX_CURVED_STRIDE_RATIO, MAX_HOLD_DRIFT)
    } else {
        (MAX_CROSS_RATIO, MIN_OFF_AXIS_FLOOR)
    };
    let off_axis = cross_peak > (cross_ratio * peak).max(off_axis_floor);
    let held_heel = matches!(evidence, Evidence::HeelTravel);
    if held_heel {
        // A small pivot on landing can spoil combined closure after a clean, held lift.
        let landing = delta(returned);
        let start = MonoTime::from_elapsed(peak_at.as_duration().saturating_sub(HOLD / 2));
        let end = MonoTime::from_elapsed(peak_at.as_duration() + HOLD / 2);
        if !heels
            || closure <= limit
            || estimate
            || peak_twist > 20_f32.to_radians()
            || landing.project_xz().length() > limit
            || landing.0[1].abs() > limit
            || eigenvalue < 0.95 * swing
            || start < pre_end
            || end > post_start
            || quiet_hold(samples, start, end, None).is_none()
        {
            return Err((StepIssue::Moving, "heel_landing"));
        }
        independent_twist = 0.0;
        for sample in samples {
            let v = delta(sample.rotation);
            let along = v.dot(axis);
            if sample.at <= peak_at || along.abs() >= 0.4 * peak {
                independent_twist =
                    independent_twist.max((v.0[1] - along * twist_per_radian).abs());
            }
        }
    }
    let rejection = if !held_heel && closure > limit {
        Some((StepIssue::Moving, "closure"))
    } else if !held_heel
        && !quick_gait
        && closure > MAX_RETURN
        && eigenvalue < 0.95 * closure_energy
    {
        Some((StepIssue::Moving, "closure_purity"))
    } else if estimate && (motion == StepMotion::Step || torso_bend || peak < support_floor) {
        Some((StepIssue::Weak, "small_excursion"))
    } else if estimate && eigenvalue < 0.95 * total {
        Some((StepIssue::Weak, "estimate_purity"))
    } else if eigenvalue < min_purity * purity_energy {
        Some((StepIssue::Inconsistent, "axis_purity"))
    } else if off_axis && motion != StepMotion::Step {
        Some((StepIssue::Inconsistent, "unstable_axis"))
    } else if heels {
        let twist_limit = limit.max(6_f32.to_radians());
        if independent_twist > twist_limit {
            Some((StepIssue::Inconsistent, "independent_twist"))
        } else if peak_twist <= 12_f32.to_radians() && vertical <= 0.25 * swing {
            None
        } else if peak_twist > 20_f32.to_radians() {
            Some((StepIssue::Inconsistent, "peak_twist"))
        } else if eigenvalue < 0.95 * swing {
            Some((StepIssue::Inconsistent, "twist_purity"))
        } else if vertical > 0.36 * swing {
            Some((StepIssue::Inconsistent, "twist_energy"))
        } else {
            None
        }
    } else if quick_gait {
        (vertical > 0.5 * swing || peak_twist > 20_f32.to_radians())
            .then_some((StepIssue::Inconsistent, "stride_twist"))
    } else if leg_bend {
        // Larger twists must track flexion in time, not just share its recording window.
        let twist_limit = if thigh_bend { 20_f32 } else { 18_f32 };
        let min_coupling = if thigh_bend { 0.90 } else { 0.95 };
        let small_twist = if thigh_bend {
            0.10 * total
        } else {
            0.25 * swing
        };
        if peak_twist <= 12_f32.to_radians() && vertical <= small_twist {
            None
        } else if peak < 20_f32.to_radians() || peak_twist > twist_limit.to_radians() {
            Some((StepIssue::Inconsistent, "peak_twist"))
        } else if eigenvalue < 0.95 * swing {
            Some((StepIssue::Inconsistent, "twist_purity"))
        } else if vertical > 0.36 * swing {
            Some((StepIssue::Inconsistent, "twist_energy"))
        } else if coupling * coupling < min_coupling * min_coupling * eigenvalue * vertical {
            Some((StepIssue::Inconsistent, "independent_twist"))
        } else {
            None
        }
    } else {
        (vertical > 0.10 * total).then_some((StepIssue::Inconsistent, "vertical_energy"))
    };
    // Only diagnostics need a signed candidate from a rejected axis.
    if let Some(error) = rejection
        && report.is_none()
    {
        return Err(error);
    }

    // A short return can disprove a single hinge without lasting long enough to fit a second.
    let curved_stride = motion == StepMotion::Step
        && (swing - eigenvalue > MAX_CURVED_STRIDE_RATIO * MAX_CURVED_STRIDE_RATIO * eigenvalue
            || (off_axis && stride_peaks.into_iter().all(|p| p >= MIN_EXCURSION)));
    let mut arcs = match evidence {
        Evidence::StrideArcs(arcs) if curved_stride => Some(arcs),
        _ => None,
    };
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
            let v = delta(q);
            let p = v.dot(axis);
            if p.abs() >= sign_threshold && first_sign.is_none() {
                first_sign = Some(p.signum());
            }
            let weight = 0.5 * dt;
            if let Some(arcs) = arcs.as_deref_mut() {
                // Project both directions onto the same half-plane before averaging each arc.
                let arc = &mut arcs[usize::from(p > 0.0)];
                arc.x += p * v.0[0] * weight;
                arc.z += p * v.0[2] * weight;
                arc.peak = arc.peak.max(p.abs());
                if p.abs() >= excursion_threshold {
                    arc.seconds += weight;
                }
            }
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
    let signed = match direction {
        AxisDirection::Unsigned => Some(axis),
        AxisDirection::Directed(expected) => first_sign.map(|sign| axis.scale(sign * expected)),
    };
    let yaw = signed.map(|v| (-v.0[2]).atan2(v.0[0]));
    if let Some(r) = report {
        r.correction_deg = yaw.map(f32::to_degrees);
    }
    if let Some(error) = rejection {
        return Err(error);
    }
    let min_active = if quick_gait { 0.15 } else { MIN_ACTIVE_SECONDS };
    if active_seconds < min_active {
        return Err((StepIssue::Weak, "short_support"));
    }
    if excursion_seconds < MIN_EXCURSION_SECONDS {
        return Err((StepIssue::Weak, "short_excursion"));
    }
    if matches!(direction, AxisDirection::Directed(_)) && opposite_energy > 0.04 * axial_energy {
        return Err((StepIssue::Inconsistent, "opposite_motion"));
    }
    let yaw = yaw.ok_or((StepIssue::Weak, "no_direction"))?;
    Ok(if estimate || curved_stride {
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

pub(super) fn hold_endpoints(samples: &[StepPose]) -> Option<(Orientation, Orientation)> {
    let (initial, last) = samples.first().zip(samples.last())?;
    let mut start_index = 0;
    let mut resting = true;
    for (i, pair) in samples.windows(2).enumerate() {
        let dt = pair[1].at.checked_since(pair[0].at).unwrap_or_default();
        if dt.is_zero() {
            return None;
        }
        if resting && initial.rotation.angle_between(pair[1].rotation) > MAX_HOLD_DRIFT {
            resting = false;
        }
        if dt > MAX_REST_GAP {
            if !resting {
                return None;
            }
            start_index = i + 1;
        }
    }
    let samples = &samples[start_index..];
    let first = samples.first()?;
    if last.at.checked_since(first.at).unwrap_or_default() < MIN_RECORDING {
        return None;
    }
    let pre_end = MonoTime::from_elapsed(first.at.as_duration() + HOLD);
    let post_start = MonoTime::from_elapsed(last.at.as_duration().checked_sub(HOLD)?);
    let before = samples.partition_point(|p| p.at < pre_end);
    let neutral = mean_rotation(
        &samples[..(before + 1).min(samples.len())],
        first.at,
        pre_end,
    )?;
    let after = samples.partition_point(|p| p.at <= post_start);
    let returned = (after > 0)
        .then(|| quiet_hold(&samples[after - 1..], post_start, last.at, None))
        .flatten()?;
    Some((neutral, returned))
}

#[cfg(test)]
fn end_hold_ready(samples: &[StepPose]) -> bool {
    let Some(last) = samples.last() else {
        return false;
    };
    let Some(start) = last.at.as_duration().checked_sub(HOLD) else {
        return false;
    };
    let start = MonoTime::from_elapsed(start);
    let after = samples.partition_point(|p| p.at <= start);
    after > 0 && quiet_hold(&samples[after - 1..], start, last.at, None).is_some()
}

fn quiet_hold(
    samples: &[StepPose],
    start: MonoTime,
    end: MonoTime,
    report: Option<&mut StepAxisReport>,
) -> Option<Orientation> {
    let mean = mean_rotation(samples, start, end)?;
    let mut energy = 0.0;
    let mut seconds = 0.0;
    let mut moving = false;
    for (a, b, dt) in clipped_segments(samples, start, end) {
        for q in [a, b] {
            let error = mean.angle_between(q);
            if error > MAX_RETURN {
                report.as_ref()?;
                moving = true;
            }
            energy += error * error * (0.5 * dt);
        }
        seconds += dt;
    }
    if let Some(r) = report
        && seconds > 0.0
    {
        let rms = (energy / seconds).sqrt().to_degrees();
        r.rest_rms_deg = Some(r.rest_rms_deg.unwrap_or_default().max(rms));
    }
    if moving || energy > MAX_HOLD_RMS * MAX_HOLD_RMS * seconds {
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
    fn guided_thigh_flexion_keeps_heading_through_coupled_twist_and_settled_return() {
        let reference = crate::yaw_rotation(-1.1);
        for (bone, yaw, peak, twist) in [
            (Bone::LeftUpperLeg, -2.3_f32, 35_f32, 18_f32),
            (Bone::RightUpperLeg, 1.9, 50.0, -14.0),
        ] {
            let samples = pose_recording(-1.1, yaw, |t| {
                let offset = 5.5 * (t - 1.5).clamp(0.0, 1.0);
                pitch((peak * envelope(t) + offset).to_radians())
                    * crate::yaw_rotation(twist.to_radians() * envelope(t))
            });
            assert!(end_hold_ready(&samples));
            assert_yaw(estimate(&samples, bone, StepMotion::Bend, reference), yaw);
            let report = diagnose_axis(&samples, bone, StepMotion::Bend, reference);
            assert_eq!(report.issue, StepIssue::Ready);
            assert!(
                report
                    .correction_deg
                    .is_some_and(|v| (v - yaw.to_degrees()).abs() < 0.1)
            );
            assert!(report.purity.is_some_and(|v| v > 0.99));
            assert!(
                report
                    .twist_deg
                    .is_some_and(|v| (v - twist.abs()).abs() < 0.1)
            );
            assert!(report.closure_deg.is_some_and(|v| (v - 5.5).abs() < 0.1));
            assert!(report.rest_rms_deg.is_some_and(|v| v < 0.1));
        }
    }

    #[test]
    fn thigh_bend_reports_independent_turn_excess_twist_and_incomplete_return() {
        let reference = crate::yaw_rotation(1.7);
        let bone = Bone::LeftUpperLeg;
        for (twist, delay, end, issue, reason) in [
            (
                16_f32,
                0.4,
                0.0,
                StepIssue::Inconsistent,
                "independent_twist",
            ),
            (-24.0, 0.0, 0.0, StepIssue::Inconsistent, "peak_twist"),
            (15.0, 0.0, 8.0, StepIssue::Moving, "closure"),
        ] {
            let samples = pose_recording(1.7, -2.2, |t| {
                let offset = end * (t - 1.5).clamp(0.0, 1.0);
                pitch((42.0 * envelope(t) + offset).to_radians())
                    * crate::yaw_rotation(twist.to_radians() * envelope(t - delay))
            });
            assert_eq!(
                estimate(&samples, bone, StepMotion::Bend, reference),
                Err(issue)
            );
            let report = diagnose_axis(&samples, bone, StepMotion::Bend, reference);
            assert_eq!((report.issue, report.reason), (issue, reason));
            assert!(
                report
                    .correction_deg
                    .is_some_and(|v| (v + 2.2_f32.to_degrees()).abs() < 0.1)
            );
            assert!(
                report
                    .twist_deg
                    .is_some_and(|v| (v - twist.abs()).abs() < 0.1)
            );
            assert!(report.closure_deg.is_some_and(|v| (v - end).abs() < 0.1));
        }
    }

    #[test]
    fn settled_return_scales_with_clear_heel_raises_and_hip_hinges() {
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
        let report = diagnose_axis(&mixed, Bone::LeftUpperLeg, StepMotion::Bend, reference);
        assert_eq!(
            (report.issue, report.reason),
            (StepIssue::Inconsistent, "axis_purity")
        );
        assert!(report.purity.is_some_and(|v| v < 0.90));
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
        let diagnose = |poses: &[StepPose]| {
            diagnose_axis(poses, Bone::RightUpperLeg, StepMotion::Bend, reference)
        };
        assert!(!end_hold_ready(&no_post_hold));
        let moving = diagnose(&no_post_hold);
        assert_eq!(
            (moving.issue, moving.reason),
            (StepIssue::Moving, "end_hold")
        );
        assert!(moving.rest_rms_deg.is_some_and(|v| v > 2.0));
        assert_eq!(moving.closure_deg, None);
        let missing = diagnose(&gap);
        assert_eq!(missing.issue, StepIssue::Gap);
        assert_eq!(missing.rest_rms_deg, None);
        assert_eq!(missing.correction_deg, None);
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
        let report = diagnose_axis(&samples, Bone::RightUpperLeg, StepMotion::Bend, reference);
        assert_eq!(
            (report.issue, report.reason),
            (StepIssue::Inconsistent, "opposite_motion")
        );
        assert_eq!(
            estimate(&samples, Bone::UpperChest, StepMotion::Lean, reference),
            Err(StepIssue::Inconsistent)
        );
        assert_yaw(
            estimate(&samples, Bone::LeftFoot, StepMotion::Step, reference),
            0.8,
        );
    }

    #[test]
    fn heels_accepts_linearly_coupled_subtalar_twist_and_rejects_independent_or_excess_twist() {
        let reference = Rotation::IDENTITY;
        let yaw = 0.5_f32;
        let record = |twist_deg: f32, delay: f32| {
            pose_recording(0.0, yaw, |t| {
                pitch((-30.0 * envelope(t)).to_radians())
                    * crate::yaw_rotation(twist_deg.to_radians() * envelope(t - delay))
            })
        };
        assert_yaw(
            estimate(
                &record(11.0, 0.0),
                Bone::RightFoot,
                StepMotion::Heels,
                reference,
            ),
            yaw,
        );
        assert_yaw(
            estimate(
                &record(16.0, 0.0),
                Bone::RightFoot,
                StepMotion::Heels,
                reference,
            ),
            yaw,
        );
        // 5.5 deg landing closure (> MAX_RETURN) with 10 deg coupled subtalar twist must pass.
        let with_closure = pose_recording(0.0, yaw, |t| {
            let offset = 5.5 * ((t - 1.5) / 1.0).clamp(0.0, 1.0);
            pitch((-38.0 * envelope(t) + offset).to_radians())
                * crate::yaw_rotation(10.0_f32.to_radians() * envelope(t))
        });
        assert_yaw(
            estimate(&with_closure, Bone::RightFoot, StepMotion::Heels, reference),
            yaw,
        );
        // 16 deg coupled twist combined with quadrature swing wobble (below off_axis) hits twist_purity.
        let wobbly_twist = pose_recording(0.0, yaw, |t| {
            let phase = ((t - 0.5) / 2.0).clamp(0.0, 1.0);
            let env = envelope(t);
            let wobble = (2.0 * (std::f32::consts::TAU * phase).sin()).clamp(-1.0, 1.0);
            let v = Vector::new(
                (-30.0 * env).to_radians(),
                (16.0 * env).to_radians(),
                (6.0 * wobble).to_radians(),
            );
            let angle = v.length();
            if angle > 1e-6 {
                Rotation::from_axis_angle(v.scale(1.0 / angle), angle)
            } else {
                Rotation::IDENTITY
            }
        });
        let wobbly_report =
            diagnose_axis(&wobbly_twist, Bone::RightFoot, StepMotion::Heels, reference);
        assert_eq!(
            (wobbly_report.issue, wobbly_report.reason),
            (StepIssue::Inconsistent, "twist_purity")
        );
        assert_eq!(
            estimate(
                &record(12.0, 0.4),
                Bone::RightFoot,
                StepMotion::Heels,
                reference
            ),
            Err(StepIssue::Inconsistent)
        );
        assert_eq!(
            estimate(
                &record(24.0, 0.0),
                Bone::RightFoot,
                StepMotion::Heels,
                reference
            ),
            Err(StepIssue::Inconsistent)
        );
    }
}
