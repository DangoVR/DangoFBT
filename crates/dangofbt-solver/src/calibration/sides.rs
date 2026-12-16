use super::{
    Bone, Duration, HeadSample, MonoTime, Movement, StepMounting, Vector, WorldSpace, functional,
};

impl StepMounting {
    pub(super) fn check_stride_sides(
        &mut self,
        travel: Vector<WorldSpace>,
        onset: MonoTime,
        finish: HeadSample,
    ) {
        use Bone::*;

        let Some(selected) = &self.selected_trackers else {
            return;
        };
        let halfway = travel.dot(travel) * 0.5;
        let Some(mid) = self
            .head_samples
            .iter()
            .find(|s| s.at >= onset && (finish.position - s.position).dot(travel) <= halfway)
        else {
            return;
        };
        for (left, right) in [
            (LeftUpperLeg, RightUpperLeg),
            (LeftLowerLeg, RightLowerLeg),
            (LeftFoot, RightFoot),
        ] {
            let [l, r] = [left.index(), right.index()];
            if selected[l].is_none() || selected[r].is_none() || selected[l] == selected[r] {
                continue;
            }
            let motion = |i: usize| angular_travel(&self.movement[i], onset, mid.at, finish.at);
            if let Some([early_l, late_l]) = motion(l)
                && let Some([early_r, late_r]) = motion(r)
                && dominates(early_r, early_l)
                && dominates(late_l, late_r)
            {
                self.progress.reversed[l] = true;
                self.progress.reversed[r] = true;
            }
        }
    }
}

fn dominates(swing: f32, stance: f32) -> bool {
    swing >= functional::MIN_EXCURSION && swing > 1.4 * stance
}

fn angular_travel(
    movement: &Movement,
    onset: MonoTime,
    mid: MonoTime,
    end: MonoTime,
) -> Option<[f32; 2]> {
    const DEAD_BAND: f32 = 2.0_f32.to_radians();
    if movement.gap || !movement.pose_available(end) || movement.active(end) {
        return None;
    }
    let poses = &movement.poses;
    let start = onset
        .as_duration()
        .saturating_sub(Duration::from_millis(250));
    let lo = poses.partition_point(|p| p.at.as_duration() < start);
    let poses = &poses[lo.saturating_sub(1)..];
    let first = poses.first()?;
    let last = poses.last()?;
    if first.at > onset || last.at <= mid {
        return None;
    }
    let departure = poses
        .iter()
        .position(|p| first.rotation.angle_between(p.rotation) > DEAD_BAND)?;
    let arrival = poses
        .iter()
        .rposition(|p| last.rotation.angle_between(p.rotation) > DEAD_BAND)?;
    let mut travel = [0.0; 2];
    let mut turns = [0; 2];
    let mut anchor = first.rotation;
    for (i, [a, b]) in poses.array_windows().enumerate() {
        let dt = b.at.checked_since(a.at)?;
        let overlaps_swing = i + 1 >= departure && i <= arrival;
        if dt > functional::MAX_REST_GAP
            || (dt > functional::MAX_GAP
                && (overlaps_swing || a.rotation.angle_between(b.rotation) > DEAD_BAND))
        {
            return None;
        }
        let angle = anchor.angle_between(b.rotation);
        if !angle.is_finite() {
            return None;
        }
        if angle > DEAD_BAND {
            let half = usize::from(b.at > mid);
            travel[half] += angle;
            turns[half] += 1;
            anchor = b.rotation;
        }
    }
    for half in 0..2 {
        if travel[half] >= functional::MIN_EXCURSION && turns[half] < 3 {
            return None;
        }
    }
    Some(travel)
}
