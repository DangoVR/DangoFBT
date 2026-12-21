use super::*;

const ACTIONS: [StepMotion; 4] = [
    StepMotion::Bend,
    StepMotion::Heels,
    StepMotion::Arms,
    StepMotion::Lean,
];
const HEAD_FRESH: Duration = Duration::from_millis(200);
const STAND_TIME: Duration = Duration::from_millis(260);
const MAX_BEND_RISE_METRES: f32 = 0.06;
const PREPARE_SECONDS: u8 = 2;

fn reliable_travel(fit: StrideFit) -> bool {
    let distance = fit.tracker_offset.project_xz().length();
    distance >= MIN_HEAD_PATH_METRES && fit.error_metres <= 0.25 * distance
}

fn leg_cue(motion: StepMotion) -> bool {
    matches!(motion, StepMotion::Bend | StepMotion::Heels)
}

impl StepMounting {
    pub fn start(&mut self, at: MonoTime) {
        self.start_with_algorithm(at, StepMountingAlgorithm::default());
    }

    pub fn start_with_algorithm(&mut self, at: MonoTime, algorithm: StepMountingAlgorithm) {
        *self = Self {
            status: StepMountingStatus::WaitingForMovement,
            phase_started: at,
            ..Self::default()
        };
        self.progress.algorithm = algorithm;
        if algorithm == StepMountingAlgorithm::Classic {
            self.progress.motion = StepMotion::Step;
        }
    }

    pub fn start_with_trackers(
        &mut self,
        at: MonoTime,
        algorithm: StepMountingAlgorithm,
        selected: impl IntoIterator<Item = (Bone, u64)>,
    ) {
        self.start_with_algorithm(at, algorithm);
        let mut slots = [None; BONE_COUNT];
        for (bone, id) in selected {
            slots[bone.index()] = Some(id);
            self.progress.bones[bone.index()] = Some(StepIssue::Pending);
        }
        self.selected_trackers = Some(slots);
    }

    #[must_use]
    pub const fn has_selected_trackers(&self) -> bool {
        self.selected_trackers.is_some()
    }

    #[must_use]
    pub fn selected_tracker(&self, bone: Bone) -> Option<u64> {
        self.selected_trackers.as_ref()?[bone.index()]
    }

    fn slot(&self, id: u64) -> Option<usize> {
        self.selected_trackers
            .as_ref()?
            .iter()
            .position(|&slot| slot == Some(id))
    }

    pub fn cancel(&mut self) {
        *self = Self::default();
    }

    pub const fn status(&self) -> StepMountingStatus {
        self.status
    }

    pub const fn progress(&self) -> StepProgress {
        self.progress
    }

    pub fn paused(&self) -> bool {
        self.paused
    }

    pub fn pause_motion(&mut self) {
        self.paused = self.measuring();
    }

    fn running(&self) -> bool {
        !self.paused && self.measuring()
    }

    pub fn measuring(&self) -> bool {
        matches!(
            self.status,
            StepMountingStatus::WaitingForMovement
                | StepMountingStatus::NeedMoreMovement
                | StepMountingStatus::Recording
        )
    }

    pub fn invalidate_head(&mut self) {
        if self.running() {
            self.progress.prepare_seconds = 0;
            self.status = StepMountingStatus::ErrorHeadTracking;
        }
    }

    pub fn tracker_gap(&mut self, tracker_id: u64) {
        if self.running()
            && let Some(i) = self.slot(tracker_id)
        {
            self.estimates[i] = StepEstimate::Empty;
            if self.progress.algorithm == StepMountingAlgorithm::Enhanced
                && functional::supports(Bone::ALL[i], StepMotion::Step)
            {
                self.accumulated[i] = AccumulatedBone::default();
            }
            if self.progress.bones[i] == Some(StepIssue::ReadyEstimate) {
                self.progress.bones[i] = Some(StepIssue::Gap);
            }
            if self.status == StepMountingStatus::Recording || self.supplementing() {
                self.movement[i].gap = true;
            } else {
                self.accel_preroll[i].clear();
                self.movement[i].clear_segment();
            }
        }
    }

    #[must_use]
    pub fn accepts_held_pose(&self, bone: Bone, at: MonoTime) -> bool {
        let movement = &self.movement[bone.index()];
        self.progress.algorithm == StepMountingAlgorithm::Enhanced
            && !movement.gap
            && movement.pose_settled(at)
    }

    pub fn observe_tracker_pose(
        &mut self,
        tracker_id: u64,
        at: MonoTime,
        rotation: Rotation<BoneSpace, WorldSpace>,
    ) {
        if !self.running()
            || self.progress.algorithm == StepMountingAlgorithm::Classic
            || at < self.phase_started
        {
            return;
        }
        let Some(i) = self.slot(tracker_id) else {
            return;
        };
        let movement = &mut self.movement[i];
        movement.observe_pose(StepPose { at, rotation });
        let motion = self.progress.motion;
        let bone = Bone::ALL[i];
        let cross_check = !self.automatic_retry
            && ((motion == StepMotion::Bend && is_torso_bone(bone))
                || (leg_cue(motion) && functional::supports(bone, motion)));
        if (self.results[i].is_some() || self.progress.bones[i] == Some(StepIssue::ReadyEstimate))
            && !cross_check
        {
            let start = movement.poses.len().saturating_sub(3);
            movement.poses.drain(..start);
            return;
        }
        if self.status != StepMountingStatus::Recording
            && self.progress.motion == StepMotion::Step
            && movement.poses.first().is_some_and(|p| {
                at.as_duration().saturating_sub(p.at.as_duration()) > Duration::from_secs(3)
            })
        {
            let n = movement.poses.partition_point(|p| {
                at.as_duration().saturating_sub(p.at.as_duration()) > ACCEL_PRE_ROLL
            });
            movement.poses.drain(..n);
        }
    }

    pub fn observe_head_pose(
        &mut self,
        at: MonoTime,
        position: Point<WorldSpace>,
        rotation: Rotation<BoneSpace, WorldSpace>,
    ) {
        if !self.running() || self.head_pose.is_some_and(|p| at < p.at) {
            return;
        }
        if let Some(prev) = self.head_pose {
            let dt = at.checked_since(prev.at).unwrap_or_default();
            let turn = prev.rotation.angle_between(rotation);
            if dt > HEAD_FRESH || turn > 0.15 + 5.0 * dt.as_secs_f32() {
                self.invalidate_head();
                return;
            }
            if let Some(reference) = self.reference_yaw {
                let yaw = rotation.euler_heading().into_space();
                if reference.angle_between(yaw) > 20_f32.to_radians() {
                    self.invalidate_head();
                    return;
                }
            }
        }
        self.head_pose = Some(StepPose { at, rotation });
        if self
            .head_facing
            .is_none_or(|p| p.rotation.angle_between(rotation) > 3_f32.to_radians())
        {
            self.head_facing = self.head_pose;
            self.head_rest = None;
        }
        if self.progress.algorithm != StepMountingAlgorithm::Classic && !self.supplementing() {
            // Looking up from a menu translates the headset by an unknown neck lever arm.
            let tilt = rotation.rotate_vector(Vector::Y).0[1];
            if tilt < 18_f32.to_radians().cos() {
                if self.status == StepMountingStatus::Recording {
                    self.invalidate_head();
                } else {
                    self.progress.motion = StepMotion::Stand;
                    self.head_preroll.clear();
                    self.head_rest = None;
                    self.last_head = None;
                }
                return;
            }
        }
        self.observe_head(at, position);
    }

    pub fn observe_head(&mut self, at: MonoTime, position: Point<WorldSpace>) {
        if !self.running() {
            return;
        }
        if self.progress.algorithm != StepMountingAlgorithm::Classic
            && !position.0.iter().all(|v| v.is_finite())
        {
            self.invalidate_head();
            return;
        }
        let sample = HeadSample { at, position };
        if let Some(last) = self.last_head {
            let Some(dt) = at.checked_since(last.at) else {
                return;
            };
            if self.head_pose.is_some()
                && (position - last.position).length() > 0.08 + 4.0 * dt.as_secs_f32()
            {
                self.invalidate_head();
                return;
            }
        }
        self.last_head = Some(sample);
        if self
            .head_rest
            .is_none_or(|anchor| (position - anchor.position).length() > 0.018)
        {
            self.head_rest = Some(sample);
        }
        if self.progress.motion == StepMotion::Stand && self.head_quiet(STAND_TIME) {
            self.progress.motion = StepMotion::Step;
            if self.reference_yaw.is_none() {
                self.reference_yaw = self.head_facing.zip(self.head_pose).map(|(start, end)| {
                    start
                        .rotation
                        .slerp(end.rotation, 0.5)
                        .euler_heading()
                        .into_space()
                });
            }
        }
        if self.progress.motion == StepMotion::Bend
            && let [_, peak] = self.head_samples.as_mut_slice()
            && position.0[1] > peak.position.0[1]
        {
            *peak = sample;
        }
        if self.supplementing() || self.progress.prepare_seconds > 0 || at < self.phase_started {
            return;
        }
        if self.status == StepMountingStatus::Recording {
            if let Some(s) = self.head_samples.last_mut()
                && at == s.at
            {
                *s = sample;
            } else {
                self.head_samples.push(sample);
            }
        } else if let Some(s) = self.head_preroll.back_mut()
            && at == s.at
        {
            *s = sample;
        } else {
            self.head_preroll.push_back(sample);
            trim_head_preroll(&mut self.head_preroll, at);
        }
    }

    fn head_quiet(&self, duration: Duration) -> bool {
        self.head_rest
            .zip(self.last_head)
            .and_then(|(a, b)| b.at.checked_since(a.at))
            .is_some_and(|d| d >= duration)
    }

    pub fn observe_tracker_acceleration(&mut self, tracker_id: u64, sample: AccelerationSample) {
        if let Some(i) = self.slot(tracker_id) {
            self.observe_acceleration(Bone::ALL[i], sample);
        }
    }

    pub fn observe_acceleration(&mut self, bone: Bone, sample: AccelerationSample) {
        let i = bone.index();
        if !self.running()
            || self.results[i].is_some()
            || self.supplementing()
            || self.progress.prepare_seconds > 0
            || sample.at < self.phase_started
        {
            return;
        }
        if self.selected_trackers.is_some() && self.selected_tracker(bone).is_none() {
            return;
        }
        self.progress.bones[i].get_or_insert(StepIssue::Pending);
        if !sample.acceleration.0.iter().all(|v| v.is_finite()) {
            self.movement[i].gap = true;
            return;
        }
        let recording = self.status == StepMountingStatus::Recording;
        let last = if recording {
            self.tracker_samples[i].last_mut()
        } else {
            self.accel_preroll[i].back_mut()
        };
        if let Some(last) = last
            && sample.at <= last.at
        {
            if sample.at == last.at {
                *last = sample;
            }
            return;
        }
        self.movement[i].observe(sample, self.progress.motion == StepMotion::Stand);
        if self.progress.algorithm == StepMountingAlgorithm::Classic
            && !recording
            && self.movement[i].intensity >= START_MOTION_THRESHOLD
        {
            self.begin_segment(sample.at);
        }
        if self.status == StepMountingStatus::Recording {
            self.tracker_samples[i].push(sample);
        } else {
            self.accel_preroll[i].push_back(sample);
            trim_accel_preroll(&mut self.accel_preroll[i], sample.at);
        }
    }

    fn begin_segment(&mut self, at: MonoTime) {
        self.status = StepMountingStatus::Recording;
        self.recording_started.get_or_insert(at);
        self.segment_started = Some(at);
        if self.progress.algorithm != StepMountingAlgorithm::Classic {
            self.head_samples.extend(self.head_preroll.drain(..));
            for (dst, src) in self.tracker_samples.iter_mut().zip(&mut self.accel_preroll) {
                dst.extend(src.drain(..));
            }
        }
    }

    fn supplementing(&self) -> bool {
        !matches!(self.progress.motion, StepMotion::Step | StepMotion::Stand)
    }

    pub fn advance(&mut self, at: MonoTime) {
        use StepMountingStatus::*;
        if !self.running() {
            return;
        }
        let elapsed = at.checked_since(self.phase_started).unwrap_or_default();
        if self
            .head_pose
            .is_some_and(|p| at.checked_since(p.at).is_some_and(|dt| dt > HEAD_FRESH))
        {
            self.invalidate_head();
            return;
        }
        if self.progress.prepare_seconds > 0 {
            self.progress.prepare_seconds =
                u64::from(PREPARE_SECONDS).saturating_sub(elapsed.as_secs()) as u8;
            if self.progress.prepare_seconds == 0 {
                self.phase_started = at;
                if !self.supplementing() {
                    self.recording_started = Some(at);
                } else if self.progress.motion == StepMotion::Bend
                    && let Some(start) = self.last_head
                {
                    // Only the cue height and highest point are needed to detect a reversed squat.
                    self.head_samples.extend([start, start]);
                }
                for m in &mut self.movement {
                    m.begin_action(at);
                }
            }
            return;
        }
        if self.supplementing() {
            self.advance_motion(at, elapsed);
            return;
        }
        let total = self
            .recording_started
            .and_then(|start| at.checked_since(start))
            .unwrap_or_default();
        if self.status == WaitingForMovement && elapsed >= WAIT_TIMEOUT {
            self.status = if self.head_pose.is_some() && self.progress.motion == StepMotion::Stand {
                ErrorHeadTracking
            } else {
                ErrorTimeout
            };
            return;
        }
        if self.progress.algorithm == StepMountingAlgorithm::Classic {
            if total >= CLASSIC_RECORD_TIMEOUT {
                self.status = ErrorTimeout;
            } else if total >= CLASSIC_MIN_DURATION && !self.movement.iter().any(|m| m.active(at)) {
                self.finish_classic();
            }
            return;
        }
        if total >= RECORD_TIMEOUT {
            // Never use an unfinished stride as a zero-velocity observation.
            self.finish(if self.status == Recording {
                ErrorTimeout
            } else {
                ErrorThresholdExceeded
            });
            return;
        }
        if self.status != Recording {
            if self.progress.motion == StepMotion::Step
                && head_preroll_has_horizontal_motion(&self.head_preroll)
                && self
                    .movement
                    .iter()
                    .any(|m| m.active(at) || m.pose_fresh(at))
            {
                self.begin_segment(at);
            }
            return;
        }
        if !self.head_quiet(REST_SETTLE_DURATION)
            || self
                .segment_started
                .and_then(|start| at.checked_since(start))
                .is_none_or(|dt| dt < MIN_SEGMENT_DURATION)
        {
            return;
        }
        // Allow the trailing foot to land, but don't let a single noisy unit hold the group forever.
        if !self.head_quiet(Duration::from_millis(1100))
            && self.movement.iter().any(|m| m.active(at))
        {
            return;
        }
        self.evaluate_segment(at);
    }

    fn evaluate_segment(&mut self, at: MonoTime) {
        use StepMountingStatus::*;
        let outcome = self.accumulate_active_segment();
        if self.automatic_retry {
            for (i, issue) in self.progress.bones.iter().enumerate() {
                if matches!(issue, Some(StepIssue::Gap | StepIssue::Missing)) {
                    self.estimates[i] = StepEstimate::Empty;
                    if functional::supports(Bone::ALL[i], StepMotion::Step) {
                        self.accumulated[i] = AccumulatedBone::default();
                    }
                }
            }
        }
        self.head_samples.clear();
        for samples in &mut self.tracker_samples {
            samples.clear();
        }
        self.segment_started = Option::None;
        if self.progress.algorithm == StepMountingAlgorithm::Quick {
            for issue in self.progress.bones.iter_mut().flatten() {
                if *issue == StepIssue::Pending {
                    *issue = StepIssue::Weak;
                }
            }
            let missing = self
                .progress
                .bones
                .iter()
                .flatten()
                .all(|&i| i == StepIssue::Missing);
            self.finish(if missing || self.reference_yaw.is_none() {
                ErrorNoData
            } else {
                ErrorThresholdExceeded
            });
        } else if outcome == SegmentAccumulation::TooSmallHeadMotion
            && self.total_head_path_metres == 0.0
            && self.reference_yaw.is_none()
        {
            self.recording_started = Option::None;
            self.status = WaitingForMovement;
            for m in &mut self.movement {
                m.clear_segment();
            }
        } else if self
            .progress
            .bones
            .iter()
            .flatten()
            .all(|&issue| issue == StepIssue::Ready)
        {
            self.finish(ErrorNoData);
        } else {
            self.status = NeedMoreMovement;
            if (self.total_head_path_metres >= MIN_HEAD_PATH_METRES || self.automatic_retry)
                && self.reference_yaw.is_some()
            {
                self.next_motion(at);
            } else if !self.automatic_retry {
                self.retry_motion(at);
            } else {
                self.finish(ErrorThresholdExceeded);
            }
        }
    }

    pub fn resume_motion(&mut self, at: MonoTime) {
        if !self.measuring() {
            return;
        }
        self.paused = false;
        self.head_pose = None;
        self.head_facing = None;
        self.head_rest = None;
        self.last_head = None;
        self.head_preroll.clear();
        self.head_samples.clear();
        for samples in &mut self.accel_preroll {
            samples.clear();
        }
        for samples in &mut self.tracker_samples {
            samples.clear();
        }
        self.segment_started = None;
        self.recording_started = None;
        if self.supplementing() {
            self.prepare_motion(at, self.progress.motion, self.progress.retry);
        } else {
            self.status = StepMountingStatus::WaitingForMovement;
            self.phase_started = at;
            self.progress.prepare_seconds = 0;
            if self.total_head_path_metres == 0.0 {
                self.reference_yaw = None;
            }
            if self.progress.algorithm != StepMountingAlgorithm::Classic {
                self.progress.motion = StepMotion::Stand;
            }
            for movement in &mut self.movement {
                *movement = Movement::default();
            }
        }
    }

    /// Restart only the current cue. A manual restart does not consume the fit's automatic retry.
    pub fn repeat_motion(&mut self, at: MonoTime, motion: StepMotion, retry: u8) -> bool {
        if self.paused
            || self.progress.algorithm != StepMountingAlgorithm::Enhanced
            || motion == StepMotion::Stand
            || (motion, retry) != (self.progress.motion, self.progress.retry)
            || !matches!(
                self.status,
                StepMountingStatus::WaitingForMovement | StepMountingStatus::NeedMoreMovement
            )
            || at < self.phase_started
            || retry == u8::MAX
        {
            return false;
        }
        self.head_rest = None;
        self.head_preroll.clear();
        for samples in &mut self.accel_preroll {
            samples.clear();
        }
        self.prepare_motion(at, motion, retry + 1);
        true
    }

    fn retry_motion(&mut self, at: MonoTime) {
        self.automatic_retry = true;
        self.prepare_motion(
            at,
            self.progress.motion,
            self.progress.retry.saturating_add(1),
        );
    }

    fn prepare_motion(&mut self, at: MonoTime, motion: StepMotion, retry: u8) {
        self.progress.motion = motion;
        self.progress.retry = retry;
        self.progress.prepare_seconds = PREPARE_SECONDS;
        self.phase_started = at;
        self.head_samples.clear();
        for m in &mut self.movement {
            m.clear_segment();
        }
    }

    fn needs_motion(&self, bone: Bone, motion: StepMotion) -> bool {
        self.progress.bones[bone.index()].is_some_and(|issue| issue != StepIssue::ReadyEstimate)
            && self.results[bone.index()].is_none()
            && functional::supports(bone, motion)
    }

    fn next_motion(&mut self, at: MonoTime) {
        while let Some(&motion) = ACTIONS.get(self.motion_index) {
            self.motion_index += 1;
            if Bone::ALL.into_iter().any(|b| {
                self.needs_motion(b, motion) && self.movement[b.index()].pose_available(at)
            }) {
                if motion == StepMotion::Lean {
                    for bone in Bone::ALL.into_iter().filter(|&b| is_torso_bone(b)) {
                        let estimate = &mut self.estimates[bone.index()];
                        if matches!(estimate, StepEstimate::Disputed(_)) {
                            *estimate = StepEstimate::Empty;
                        }
                    }
                }
                self.automatic_retry = false;
                self.prepare_motion(at, motion, 0);
                return;
            }
        }
        // Even an agreeing pair must still be live when the last action ends.
        let settled = self.head_quiet(STAND_TIME);
        for (i, estimate) in self.estimates.iter_mut().enumerate() {
            if self.results[i].is_none()
                && let StepEstimate::Candidate(candidate) = std::mem::take(estimate)
            {
                let m = &self.movement[i];
                if m.gap || !m.pose_available(at) {
                    self.progress.bones[i] = Some(StepIssue::Gap);
                } else if !settled || !m.pose_settled(at) {
                    self.progress.bones[i] = Some(StepIssue::Moving);
                } else if matches!(
                    self.progress.bones[i],
                    Some(
                        StepIssue::Weak
                            | StepIssue::Inconsistent
                            | StepIssue::Moving
                            | StepIssue::ReadyEstimate
                    )
                ) {
                    self.results[i] = Some(candidate);
                    self.progress.bones[i] = Some(StepIssue::ReadyEstimate);
                }
            }
        }
        self.finish(StepMountingStatus::ErrorThresholdExceeded);
    }

    fn refine_torso_from_bend(
        &mut self,
        at: MonoTime,
        reference: Rotation<WorldSpace, WorldSpace>,
    ) {
        for bone in Bone::ALL.into_iter().filter(|&b| is_torso_bone(b)) {
            let i = bone.index();
            let m = &self.movement[i];
            if m.gap || !m.pose_settled(at) {
                continue;
            }
            let Ok(yaw) = functional::estimate(&m.poses, bone, StepMotion::Bend, reference) else {
                continue;
            };
            // A squat can include a side bend or a pelvic tuck. Only refine an agreeing stride.
            let hinge = crate::yaw_rotation(yaw);
            if let Some(stride) = &mut self.results[i] {
                if stride.heading_alignment.angle_between(hinge) <= 20_f32.to_radians() {
                    stride.heading_alignment = hinge;
                }
            } else if let StepEstimate::Candidate(travel) | StepEstimate::Disputed(travel) =
                self.estimates[i]
                && travel.stride.is_some_and(reliable_travel)
                && travel.heading_alignment.angle_between(hinge) <= CUE_AGREEMENT
                && self.head_quiet(STAND_TIME)
            {
                self.estimates[i] = StepEstimate::Candidate(StepMountingResult {
                    heading_alignment: hinge,
                    stride: None,
                });
                self.progress.bones[i] = Some(StepIssue::ReadyEstimate);
            }
        }
    }

    fn reconcile_leg_cue(
        &mut self,
        i: usize,
        fit: functional::AxisFit,
    ) -> Result<functional::AxisFit, StepIssue> {
        use functional::AxisFit::{Estimate, Ready};

        let (Ready(yaw) | Estimate(yaw)) = fit;
        let acc = self.accumulated[i];
        // The directed cue supplies the sign of a gait hinge, not its plane.
        let mut delta = if acc.orientation_weight > 0.0 {
            nearest_axis_delta(acc.direction_sin.atan2(acc.direction_cos), yaw)
        } else {
            0.0
        };
        if let StepEstimate::Candidate(prior) | StepEstimate::Disputed(prior) = self.estimates[i] {
            if delta.abs() > CUE_AGREEMENT
                || prior
                    .heading_alignment
                    .angle_between(crate::yaw_rotation(yaw))
                    > CUE_AGREEMENT
            {
                self.estimates[i] = StepEstimate::Disputed(prior);
                return Err(StepIssue::Inconsistent);
            }
            if acc.segment_count == 0 && acc.orientation_weight > 0.0 {
                let [_, y, _, w] = prior.heading_alignment.xyzw();
                let travel = nearest_axis_delta(2.0 * y.atan2(w), yaw);
                if acc.orientation_weight > 1.0 || (travel - delta).abs() > CUE_AGREEMENT {
                    // Take the circular median around the corroborating cue.
                    delta = 0.0_f32.clamp(delta.min(travel), delta.max(travel));
                }
            }
        } else if delta.abs() > CUE_AGREEMENT {
            return Err(StepIssue::Inconsistent);
        }
        Ok(match fit {
            Ready(_) => Ready(yaw + delta),
            Estimate(_) => Estimate(yaw + delta),
        })
    }

    fn advance_motion(&mut self, at: MonoTime, elapsed: Duration) {
        let motion = self.progress.motion;
        let Some(reference) = self.reference_yaw else {
            return;
        };
        let expired = elapsed >= RECORD_TIMEOUT;
        let mut landed = [None; BONE_COUNT];
        // Evaluate a bilateral movement together so one early return cannot restart the other leg.
        if !expired {
            if elapsed < functional::MIN_RECORDING || !self.head_quiet(STAND_TIME) {
                return;
            }
            let mut attempted = false;
            let mut probe = [false; 2];
            for bone in Bone::ALL {
                if !self.needs_motion(bone, motion) {
                    continue;
                }
                let m = &self.movement[bone.index()];
                if !m.pose_available(at) {
                    continue;
                }
                if !m.pose_settled(at) {
                    return;
                }
                if m.attempted(motion) {
                    if !m.returned(bone, motion, at) {
                        let i = bone.index();
                        if motion != StepMotion::Heels
                            || m.gap
                            || !matches!(self.estimates[i], StepEstimate::Candidate(travel)
                                if travel.stride.is_some_and(reliable_travel))
                        {
                            self.progress.bones[i] = Some(StepIssue::Moving);
                            return;
                        }
                        if self.progress.bones[i] == Some(StepIssue::Moving) || !m.heel_landed(bone)
                        {
                            return;
                        }
                        probe[usize::from(bone == Bone::RightFoot)] = true;
                    }
                    attempted = true;
                }
            }
            if !attempted {
                return;
            }
            for (bone, probe) in [Bone::LeftFoot, Bone::RightFoot].into_iter().zip(probe) {
                if !probe {
                    continue;
                }
                let i = bone.index();
                let Ok(functional::AxisFit::Ready(yaw)) = functional::fit_axis(
                    &self.movement[i].poses,
                    bone,
                    motion,
                    reference,
                    self.progress.algorithm,
                    functional::Evidence::HeelTravel,
                ) else {
                    // Only probe once. A later normal return still gets the full fit.
                    self.progress.bones[i] = Some(StepIssue::Moving);
                    return;
                };
                landed[i] = Some(yaw);
            }
        }

        // A rise and return to a crouch passes IMU closure with both leg axes reversed.
        let invalid_bend = motion == StepMotion::Bend
            && !matches!(self.head_samples.as_slice(), [start, peak]
                if peak.position.0[1] - start.position.0[1] <= MAX_BEND_RISE_METRES);
        let mut repeat = false;
        let mut accepted_motion = false;
        for bone in Bone::ALL {
            let i = bone.index();
            let m = &self.movement[i];
            let stride = match (self.progress.bones[i], self.estimates[i]) {
                (Some(StepIssue::ReadyEstimate), StepEstimate::Candidate(prior)) => Some(prior),
                _ => self.results[i],
            };
            let check_stride = stride.is_some()
                && leg_cue(motion)
                && !self.automatic_retry
                && !invalid_bend
                && functional::supports(bone, motion);
            if !check_stride && !self.needs_motion(bone, motion) {
                continue;
            }
            let estimate = if m.gap || !m.pose_available(at) {
                Err(StepIssue::Gap)
            } else if invalid_bend {
                self.estimates[i] = StepEstimate::Empty;
                Err(StepIssue::Inconsistent)
            } else if let Some(yaw) = landed[i] {
                Ok(functional::AxisFit::Ready(yaw))
            } else {
                let settled = m.pose_settled(at) && self.head_quiet(STAND_TIME);
                let returned = settled && m.returned(bone, motion, at);
                let held_heel = motion == StepMotion::Heels
                    && expired
                    && settled
                    && !returned
                    && matches!(self.estimates[i], StepEstimate::Candidate(travel)
                        if travel.stride.is_some_and(reliable_travel));
                let fit = functional::fit_axis(
                    &m.poses,
                    bone,
                    motion,
                    reference,
                    self.progress.algorithm,
                    if held_heel {
                        functional::Evidence::HeelTravel
                    } else {
                        functional::Evidence::None
                    },
                );
                if (!check_stride && !expired && m.attempted(motion))
                    || matches!(fit, Err(StepIssue::Gap | StepIssue::Missing))
                    || returned
                    || held_heel
                {
                    fit
                } else {
                    Err(StepIssue::Moving)
                }
            };
            // A peer's cue can contradict a completed stride, but a poor cue cannot veto it.
            if let Some(stride) = stride {
                if self.results[i].is_none()
                    && matches!(estimate, Err(StepIssue::Gap | StepIssue::Missing))
                {
                    self.estimates[i] = StepEstimate::Empty;
                    self.progress.bones[i] = Some(StepIssue::Gap);
                } else if let Ok(functional::AxisFit::Ready(yaw)) = estimate
                    && stride
                        .heading_alignment
                        .angle_between(crate::yaw_rotation(yaw))
                        > CUE_AGREEMENT
                {
                    self.results[i] = None;
                    self.estimates[i] = StepEstimate::Disputed(stride);
                    self.progress.bones[i] = Some(StepIssue::Inconsistent);
                    repeat = true;
                }
                continue;
            }
            let estimate = if leg_cue(motion) {
                estimate.and_then(|fit| self.reconcile_leg_cue(i, fit))
            } else {
                estimate
            };
            match estimate {
                Ok(functional::AxisFit::Ready(yaw)) => {
                    accepted_motion = true;
                    self.results[i] = Some(StepMountingResult {
                        heading_alignment: crate::yaw_rotation(yaw),
                        stride: None,
                    });
                    self.progress.bones[i] = Some(StepIssue::Ready);
                }
                Ok(functional::AxisFit::Estimate(yaw)) => {
                    let heading_alignment = crate::yaw_rotation(yaw);
                    match self.estimates[i] {
                        StepEstimate::Candidate(prior) | StepEstimate::Disputed(prior) => {
                            if prior.heading_alignment.angle_between(heading_alignment)
                                <= CUE_AGREEMENT
                            {
                                self.estimates[i] = StepEstimate::Candidate(prior);
                                self.progress.bones[i] = Some(StepIssue::ReadyEstimate);
                                continue;
                            }
                            self.estimates[i] = StepEstimate::Disputed(prior);
                            self.progress.bones[i] = Some(StepIssue::Inconsistent);
                        }
                        StepEstimate::Empty => {
                            let prior = StepMountingResult {
                                heading_alignment,
                                stride: None,
                            };
                            self.estimates[i] = if leg_cue(motion) {
                                StepEstimate::Disputed(prior)
                            } else {
                                StepEstimate::Candidate(prior)
                            };
                            self.progress.bones[i] = Some(StepIssue::Weak);
                        }
                    }
                    repeat = true;
                }
                Err(issue) => {
                    if matches!(issue, StepIssue::Gap | StepIssue::Missing) {
                        self.estimates[i] = StepEstimate::Empty;
                        self.accumulated[i] = AccumulatedBone::default();
                    }
                    self.progress.bones[i] = Some(issue);
                    repeat |= self.movement[i].pose_available(at);
                }
            }
        }
        if accepted_motion && motion == StepMotion::Bend && !self.automatic_retry {
            self.refine_torso_from_bend(at, reference);
        }
        if repeat && !self.automatic_retry {
            self.retry_motion(at);
        } else {
            self.next_motion(at);
        }
    }

    pub(super) fn estimate_stride_fallbacks(
        &mut self,
        head: Vector<WorldSpace>,
        onset: MonoTime,
        end: MonoTime,
    ) {
        let Some(reference) = self.reference_yaw else {
            return;
        };
        for bone in Bone::ALL {
            let i = bone.index();
            let movement = &self.movement[i];
            if self.progress.bones[i].is_none() || self.results[i].is_some() || movement.gap {
                continue;
            }
            let guided = self.progress.algorithm == StepMountingAlgorithm::Enhanced;
            let moving = self.progress.bones[i] == Some(StepIssue::Moving);
            if guided
                && (!matches!(
                    self.progress.bones[i],
                    Some(StepIssue::Weak | StepIssue::Inconsistent | StepIssue::Moving)
                ) || !movement.pose_settled(end)
                    || (!moving && movement.active(end)))
            {
                continue;
            }
            let mut estimate = movement.endpoint(&self.tracker_samples[i], onset, end, head);
            let mut arcs: [functional::StrideArc; 2] = Default::default();
            let axis =
                if functional::supports(bone, StepMotion::Step) && movement.pose_available(end) {
                    functional::fit_axis(
                        &movement.poses,
                        bone,
                        StepMotion::Step,
                        reference,
                        StepMountingAlgorithm::Quick,
                        if guided && estimate.is_some() {
                            functional::Evidence::StrideArcs(&mut arcs)
                        } else {
                            functional::Evidence::None
                        },
                    )
                } else {
                    Err(StepIssue::Weak)
                };
            let curved = guided && matches!(axis, Ok(functional::AxisFit::Estimate(_)));
            let axis = axis.map(|fit| match fit {
                functional::AxisFit::Ready(yaw) | functional::AxisFit::Estimate(yaw) => yaw,
            });
            if guided {
                if matches!(axis, Err(StepIssue::Gap | StepIssue::Missing)) {
                    self.estimates[i] = StepEstimate::Empty;
                    self.accumulated[i] = AccumulatedBone::default();
                    continue;
                }
                // After the last forward segment keep a hinge even without usable translation.
                // It carries no distance and cannot by itself produce a signed result.
                let acc = &mut self.accumulated[i];
                if let Ok(axis) = axis
                    && !curved
                    && acc.segment_count == 0
                    && (self.total_head_path_metres >= MIN_HEAD_PATH_METRES || self.automatic_retry)
                {
                    (acc.direction_sin, acc.direction_cos) = axis.sin_cos();
                    acc.orientation_weight = 1.0;
                }
                if estimate.is_none() {
                    continue;
                }
            }
            match (axis, &mut estimate) {
                (Ok(axis), Some(fit)) => {
                    let [_, y, _, w] = fit.heading_alignment.xyzw();
                    let travel = 2.0 * y.atan2(w);
                    match fuse_stride_axis(axis, travel) {
                        Some(_)
                            if guided
                                && (curved
                                    || nearest_axis_delta(axis, travel).abs() > CUE_AGREEMENT) =>
                        {
                            let acc = &mut self.accumulated[i];
                            if acc.segment_count == 0
                                && (self.total_head_path_metres >= MIN_HEAD_PATH_METRES
                                    || self.automatic_retry)
                                && let [Some(a), Some(b)] = arcs.each_ref().map(|arc| arc.yaw())
                                && nearest_axis_delta(a, b).abs() > CUE_AGREEMENT
                            {
                                // A longer swing must not drown out the shorter return arc.
                                let (sa, ca) = a.sin_cos();
                                let (sb, cb) = b.sin_cos();
                                acc.direction_sin = sa + sb;
                                acc.direction_cos = ca + cb;
                                acc.orientation_weight = 2.0;
                            }
                            self.estimates[i] = if moving {
                                fit.stride = None;
                                StepEstimate::Disputed(*fit)
                            } else {
                                StepEstimate::Candidate(*fit)
                            };
                            continue;
                        }
                        Some(_) if guided && moving => {
                            // Vertical noise can keep a planted tracker active. Require quiet XZ travel
                            // and the full gait fit before skipping the directed cue.
                            let delta = nearest_axis_delta(axis, travel);
                            if delta.abs() <= 4_f32.to_radians()
                                && head.length() >= MIN_HEAD_PATH_METRES
                                && fit.stride.is_some_and(reliable_travel)
                                && movement
                                    .window(&self.tracker_samples[i], onset, end, bone, true)
                                    .is_ok()
                                && functional::estimate(
                                    &movement.poses,
                                    bone,
                                    StepMotion::Step,
                                    reference,
                                )
                                .is_ok()
                            {
                                self.progress.bones[i] = Some(StepIssue::ReadyEstimate);
                            }
                            fit.heading_alignment = crate::yaw_rotation(travel + delta);
                            fit.stride = None;
                        }
                        Some(yaw) => fit.heading_alignment = crate::yaw_rotation(yaw),
                        None if guided => continue,
                        None => {}
                    }
                }
                (Ok(axis), None) => {
                    estimate = Some(StepMountingResult {
                        heading_alignment: crate::yaw_rotation(nearest_axis_delta(axis, 0.0)),
                        stride: None,
                    });
                }
                (Err(_), Some(fit)) if guided && moving && is_torso_bone(bone) => {
                    // An unsettled stride can corroborate a squat, never replace it.
                    if fit.stride.is_some_and(reliable_travel) {
                        self.estimates[i] = StepEstimate::Disputed(*fit);
                    }
                    continue;
                }
                (Err(_), _) if guided && moving => continue,
                _ => {}
            }
            if let Some(estimate) = estimate {
                if guided {
                    self.estimates[i] = StepEstimate::Candidate(estimate);
                } else {
                    self.results[i] = Some(estimate);
                    self.progress.bones[i] = Some(StepIssue::ReadyEstimate);
                }
            }
        }
    }

    fn finish_classic(&mut self) {
        let (Some(first), Some(last)) = (self.head_samples.first(), self.head_samples.last())
        else {
            self.status = StepMountingStatus::ErrorNoData;
            return;
        };
        let head = last.position - first.position;
        let threshold = MAX_SEGMENT_ERROR_METRES;
        for (i, samples) in self.tracker_samples.iter().enumerate() {
            if self.progress.bones[i].is_none() {
                continue;
            }
            if self.movement[i].gap
                || samples.windows(2).any(|s| {
                    s[1].at
                        .checked_since(s[0].at)
                        .is_none_or(|dt| dt > Duration::from_millis(120))
                })
            {
                self.progress.bones[i] = Some(StepIssue::Gap);
            } else if let Some(candidate) = estimate_step_mounting(samples, head)
                .filter(|v| v.stride.is_some_and(|fit| fit.error_metres < threshold))
            {
                self.results[i] = Some(candidate);
                self.progress.bones[i] = Some(StepIssue::Ready);
            } else {
                self.progress.bones[i] = Some(if samples.is_empty() {
                    StepIssue::Missing
                } else {
                    StepIssue::Weak
                });
            }
        }
        self.finish(StepMountingStatus::ErrorThresholdExceeded);
    }

    fn finish(&mut self, failure: StepMountingStatus) {
        let accepted = self.results.iter().flatten().count();
        self.status = if accepted == 0 {
            failure
        } else if accepted < self.progress.bones.iter().flatten().count() {
            StepMountingStatus::Partial
        } else {
            StepMountingStatus::Done
        };
    }

    pub fn record_applied(&mut self, tracker_id: u64, bone: Bone, yaw_deg: Option<f32>) {
        if self.selected_tracker(bone) == Some(tracker_id) && self.result(bone).is_some() {
            let issue = &mut self.progress.bones[bone.index()];
            *issue = Some(if *issue == Some(StepIssue::ReadyEstimate) {
                StepIssue::AppliedEstimate
            } else {
                StepIssue::Applied
            });
            self.applied_yaw_deg[bone.index()] = yaw_deg;
        }
    }

    /// The physical bearing at write time, not the incremental fit or a later manual edit.
    #[must_use]
    pub const fn applied_yaw_deg(&self) -> &[Option<f32>; BONE_COUNT] {
        &self.applied_yaw_deg
    }

    pub fn finish_application(&mut self) -> bool {
        if !matches!(
            self.status,
            StepMountingStatus::Done | StepMountingStatus::Partial
        ) {
            return false;
        }
        if self.has_selected_trackers() {
            for (result, issue) in self.results.iter_mut().zip(&mut self.progress.bones) {
                if matches!(*issue, Some(StepIssue::Ready | StepIssue::ReadyEstimate)) {
                    *issue = Some(StepIssue::Unavailable);
                    *result = None;
                }
            }
            self.finish(StepMountingStatus::ErrorNoData);
        }
        matches!(
            self.status,
            StepMountingStatus::Done | StepMountingStatus::Partial
        )
    }

    pub fn result(&self, bone: Bone) -> Option<StepMountingResult> {
        if matches!(
            self.status,
            StepMountingStatus::Done | StepMountingStatus::Partial
        ) {
            self.results[bone.index()]
        } else {
            None
        }
    }

    pub fn result_for_tracker(&self, tracker_id: u64) -> Option<StepMountingResult> {
        self.result(Bone::ALL[self.slot(tracker_id)?])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LEG: Bone = Bone::LeftUpperLeg;
    const STRIDE_YAW: f32 = 3.06;

    fn noisy_stride(
        swing: f32,
        mut bend: impl FnMut(u8, f32) -> Option<(f32, f32)>,
    ) -> StepMounting {
        let at = |ms| MonoTime::from_elapsed(Duration::from_millis(ms));
        let mut step = StepMounting::default();
        step.start_with_trackers(at(0), StepMountingAlgorithm::Enhanced, [(LEG, 1)]);
        let mut cues = [None; 2];
        for ms in (0..=32_000).step_by(20) {
            let t = ((ms as f32 - 800.0) / 1000.0).clamp(0.0, 1.0);
            let phase = std::f32::consts::TAU * t;
            let z = -0.6 * (t - phase.sin() / std::f32::consts::TAU);
            step.observe_head_pose(at(ms), Point::new(0.0, 1.6, z), Rotation::IDENTITY);
            let p = step.progress();
            let pose = if p.motion == StepMotion::Bend && p.prepare_seconds == 0 {
                let cue = cues[usize::from(p.retry)].get_or_insert(ms);
                bend(p.retry, (ms - *cue) as f32 * 0.001)
            } else {
                let noise = if ms < 1800 {
                    0.0
                } else if ms % 40 == 0 {
                    0.6
                } else {
                    -0.6
                };
                let accel = Vector::Z.scale(-0.6 * std::f32::consts::TAU * phase.sin())
                    + Vector::Y.scale(noise);
                step.observe_tracker_acceleration(
                    1,
                    AccelerationSample {
                        at: at(ms),
                        acceleration: crate::yaw_rotation(STRIDE_YAW + 0.12).rotate_vector(accel),
                    },
                );
                Some((STRIDE_YAW, swing * (phase * 0.5).sin()))
            };
            if let Some((yaw, pitch)) = pose {
                let axis = crate::yaw_rotation(yaw).rotate_vector(Vector::X);
                step.observe_tracker_pose(
                    1,
                    at(ms),
                    Rotation::from_axis_angle(axis.into_space(), pitch),
                );
            }
            step.advance(at(ms));
            if !step.running() {
                break;
            }
        }
        step
    }

    fn bend_pulse(t: f32) -> f32 {
        (std::f32::consts::PI * ((t - 0.4) / 1.2).clamp(0.0, 1.0)).sin()
    }

    #[test]
    fn guided_agreeing_shallow_bend_across_pi_skips_retry() {
        let step = noisy_stride(0.5, |_, t| Some((-3.07, 0.11 * bend_pulse(t))));
        assert_eq!(step.progress().retry, 0);
        assert_eq!(
            step.progress().bones[LEG.index()],
            Some(StepIssue::ReadyEstimate)
        );
        let fit = step.result(LEG).unwrap();
        assert!(
            fit.heading_alignment
                .angle_between(crate::yaw_rotation(STRIDE_YAW))
                < 0.01
        );
        assert!(fit.stride.is_none());
    }

    #[test]
    fn guided_conflicting_bend_needs_reliable_recovery() {
        for (first, second, yaw) in [(0.11, 0.11, 0.2), (0.11, 0.45, 0.2), (0.45, 0.45, -2.74)] {
            let step = noisy_stride(0.5, |retry, t| {
                let amplitude = if retry == 0 { first } else { second };
                Some((yaw, amplitude * bend_pulse(t)))
            });
            assert_eq!(step.progress().retry, 1);
            assert_eq!(
                step.progress().bones[LEG.index()],
                Some(StepIssue::Inconsistent)
            );
            assert!(step.result(LEG).is_none());
        }
        let step = noisy_stride(0.5, |retry, t| {
            let yaw = if retry == 0 { -2.74 } else { -3.07 };
            Some((yaw, 0.45 * bend_pulse(t)))
        });
        assert_eq!(step.progress().retry, 1);
        let fit = step.result(LEG).unwrap();
        assert!(
            fit.heading_alignment
                .angle_between(crate::yaw_rotation(STRIDE_YAW))
                < 0.01
        );
    }

    #[test]
    fn waiting_out_a_retry_does_not_resolve_a_conflicting_bend() {
        let step = noisy_stride(0.5, |retry, t| {
            Some((
                0.2,
                if retry == 0 {
                    0.11 * bend_pulse(t)
                } else {
                    0.0
                },
            ))
        });
        assert_eq!(step.progress().retry, 1);
        assert_eq!(step.status(), StepMountingStatus::ErrorThresholdExceeded);
        assert!(step.result(LEG).is_none());
    }

    #[test]
    fn guided_noisy_stride_needs_axis_and_continuous_live_recovery() {
        for (swing, gap, stale, expected) in [
            (0.5, false, false, StepIssue::ReadyEstimate),
            (0.0, false, false, StepIssue::Moving),
            (0.5, true, false, StepIssue::Gap),
            (0.5, false, true, StepIssue::Gap),
        ] {
            let step = noisy_stride(swing, |_, t| {
                if (gap && (0.8..1.1).contains(&t)) || (stale && t >= 1.1) {
                    return None;
                }
                // The leg stops in a different stance instead of returning to neutral.
                Some((0.2, 0.3 * ((t - 0.4) / 1.2).clamp(0.0, 1.0)))
            });
            assert_eq!(step.progress().bones[LEG.index()], Some(expected));
            assert_eq!(
                step.result(LEG).is_some(),
                expected == StepIssue::ReadyEstimate
            );
        }
    }

    #[test]
    fn guided_staggered_holds_keep_both_shins_through_recovery() {
        let at = |ms| MonoTime::from_elapsed(Duration::from_millis(ms));
        let bones = [Bone::LeftLowerLeg, Bone::RightLowerLeg];
        for (peak, gap, issue) in [
            (0.32, false, StepIssue::Ready),
            (0.10, false, StepIssue::ReadyEstimate),
            (0.32, true, StepIssue::Gap),
        ] {
            let mut step = StepMounting::default();
            step.start_with_trackers(
                at(0),
                StepMountingAlgorithm::Enhanced,
                [(bones[0], 0), (bones[1], 1)],
            );
            let mut starts = [None; 2];
            let mut last_left = 0;
            for ms in (0..=12_000).step_by(10) {
                let t = ((ms as f32 - 800.0) / 1000.0).clamp(0.0, 1.0);
                step.observe_head_pose(at(ms), Point::new(0.0, 1.6, -0.6 * t), Rotation::IDENTITY);
                let p = step.progress();
                let elapsed = if p.motion == StepMotion::Bend {
                    ms - *starts[usize::from(p.retry)].get_or_insert(ms)
                } else {
                    0
                };
                for id in 0..2 {
                    let angle = if (2000..=3200).contains(&elapsed) {
                        if gap && id == 1 && (2500..2700).contains(&elapsed) {
                            continue;
                        }
                        -peak * (std::f32::consts::PI * (elapsed - 2000) as f32 / 1200.0).sin()
                    } else if p.motion != StepMotion::Bend || elapsed % 300 == 150 * id {
                        0.0
                    } else {
                        continue;
                    };
                    if id == 0 {
                        last_left = ms;
                    }
                    let pose = Rotation::from_axis_angle(Vector::X, angle);
                    step.observe_tracker_pose(id, at(ms), pose);
                }
                step.advance(at(ms));
                if matches!(
                    step.status(),
                    StepMountingStatus::Done | StepMountingStatus::Partial
                ) {
                    assert!(step.accepts_held_pose(bones[0], at(ms)));
                    assert!(step.accepts_held_pose(bones[0], at(last_left + 400)));
                    assert!(!step.accepts_held_pose(bones[0], at(last_left + 401)));
                    break;
                }
            }
            assert_eq!(starts[1].is_some(), issue != StepIssue::Ready);
            for (i, bone) in bones.into_iter().enumerate() {
                let expected = if gap && i == 0 {
                    StepIssue::Ready
                } else {
                    issue
                };
                assert_eq!(step.progress().bones[bone.index()], Some(expected));
                if expected == StepIssue::Gap {
                    assert!(step.result(bone).is_none());
                } else {
                    let yaw = step.result(bone).unwrap().heading_alignment;
                    assert!(yaw.angle_between(crate::yaw_rotation(0.0)) < 0.01);
                }
            }
        }
    }
}
