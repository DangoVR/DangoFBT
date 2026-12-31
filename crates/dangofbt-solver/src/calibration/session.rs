use super::*;

const ACTIONS: [StepMotion; 4] = [
    StepMotion::Bend,
    StepMotion::Heels,
    StepMotion::Arms,
    StepMotion::Lean,
];
const HEAD_FRESH: Duration = Duration::from_millis(200);
const STAND_TIME: Duration = Duration::from_millis(260);
const MAX_BEND_RISE_METRES: f32 = 0.10;
const PREPARE_SECONDS: u8 = 2;

fn reliable_travel(fit: StrideFit) -> bool {
    let distance = fit.tracker_offset.project_xz().length();
    distance >= MIN_HEAD_PATH_METRES && fit.error_metres <= 0.25 * distance
}

fn leg_cue_agreement(motion: StepMotion) -> f32 {
    if motion == StepMotion::Heels {
        HEEL_CUE_AGREEMENT
    } else {
        LEG_CUE_AGREEMENT
    }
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
            if self.status == StepMountingStatus::Recording
                || (self.supplementing() && self.progress.prepare_seconds == 0)
            {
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
            || self.looking_away()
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

    fn looking_away(&self) -> bool {
        // Keep tracking continuity even when there is no usable facing for calibration.
        self.head_pose.is_some() && self.head_facing.is_none()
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
        let classic = self.progress.algorithm == StepMountingAlgorithm::Classic;
        if !classic && !rotation.xyzw().iter().all(|v| v.is_finite()) {
            self.invalidate_head();
            return;
        }
        let mut fast_turn = false;
        if let Some(prev) = self.head_pose {
            let dt = at.checked_since(prev.at).unwrap_or_default();
            if dt > HEAD_FRESH {
                self.invalidate_head();
                return;
            }
            fast_turn = prev.rotation.angle_between(rotation) > 0.15 + 5.0 * dt.as_secs_f32();
        }
        let looking_away = self.looking_away();
        let pose = StepPose { at, rotation };
        self.head_pose = Some(pose);
        let sample = HeadSample { at, position };
        if !self.valid_head_position(sample) {
            return;
        }
        let turned = self.reference_yaw.is_some_and(|reference| {
            reference.angle_between(rotation.euler_heading().into_space()) > 20_f32.to_radians()
        });
        // Looking up from a menu translates the headset by an unknown neck lever arm.
        let tilted = !classic
            && !self.supplementing()
            && rotation.rotate_vector(Vector::Y).0[1] < 18_f32.to_radians().cos();
        if fast_turn || turned || tilted {
            if classic {
                self.invalidate_head();
                return;
            }
            if !looking_away {
                self.resume_motion(at);
                self.head_pose = Some(pose);
            }
            self.last_head = Some(sample);
            return;
        }
        if looking_away {
            self.phase_started = at;
        }
        if self
            .head_facing
            .is_none_or(|p| p.rotation.angle_between(rotation) > 3_f32.to_radians())
        {
            self.head_facing = Some(pose);
            self.head_rest = None;
        }
        self.record_head(sample);
    }

    pub fn observe_head(&mut self, at: MonoTime, position: Point<WorldSpace>) {
        let sample = HeadSample { at, position };
        if self.running() && self.valid_head_position(sample) {
            self.record_head(sample);
        }
    }

    fn valid_head_position(&mut self, sample: HeadSample) -> bool {
        if self.progress.algorithm != StepMountingAlgorithm::Classic
            && !sample.position.0.iter().all(|v| v.is_finite())
        {
            self.invalidate_head();
            return false;
        }
        if let Some(last) = self.last_head {
            let Some(dt) = sample.at.checked_since(last.at) else {
                return false;
            };
            if self.head_pose.is_some()
                && (sample.position - last.position).length() > 0.08 + 4.0 * dt.as_secs_f32()
            {
                self.invalidate_head();
                return false;
            }
        }
        true
    }

    fn record_head(&mut self, sample: HeadSample) {
        let HeadSample { at, position } = sample;
        self.last_head = Some(sample);
        if self
            .head_rest
            .is_none_or(|anchor| (position - anchor.position).length() > 0.018)
        {
            self.head_rest = Some(sample);
            if self.progress.motion == StepMotion::Stand {
                // The displacement fit must start at the final stance, not the walk up to it.
                self.head_preroll.clear();
            }
        }
        if self.progress.motion == StepMotion::Stand && self.head_quiet(STAND_TIME) {
            self.progress.motion = StepMotion::Step;
            self.phase_started = at;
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
            && let [_, peak, trough] = self.head_samples.as_mut_slice()
        {
            if position.0[1] > peak.position.0[1] {
                *peak = sample;
            }
            if position.0[1] < trough.position.0[1] {
                *trough = sample;
            }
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
            || self.looking_away()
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
        self.recording_started = Some(at);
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
        if self.looking_away() {
            return;
        }
        if self.progress.prepare_seconds > 0 {
            self.progress.prepare_seconds =
                u64::from(PREPARE_SECONDS).saturating_sub(elapsed.as_secs()) as u8;
            if self.progress.prepare_seconds == 0 {
                self.phase_started = at;
                if self.progress.motion == StepMotion::Bend
                    && let Some(start) = self.last_head
                {
                    // Track cue start, highest point and lowest point to detect a reversed squat.
                    self.head_samples.extend([start, start, start]);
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
        if self.status != Recording && elapsed >= WAIT_TIMEOUT {
            self.finish(if self.status == NeedMoreMovement {
                ErrorThresholdExceeded
            } else {
                ErrorTimeout
            });
            return;
        }
        if self.progress.algorithm == StepMountingAlgorithm::Classic {
            if total >= CLASSIC_RECORD_TIMEOUT {
                self.status = ErrorTimeout;
            } else if total >= CLASSIC_MIN_DURATION && !self.movement.iter().any(|m| m.active(at)) {
                self.finish_classic(at);
            }
            return;
        }
        if self.status != Recording {
            if self.progress.motion == StepMotion::Step
                && head_preroll_has_horizontal_motion(&self.head_preroll, self.phase_started)
                && self
                    .movement
                    .iter()
                    .any(|m| m.active(at) || m.pose_fresh(at))
            {
                self.begin_segment(at);
            }
            return;
        }
        if total >= RECORD_TIMEOUT {
            // Never use an unfinished stride as a zero-velocity observation.
            self.finish(ErrorTimeout);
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
        self.head_samples.clear();
        for samples in &mut self.tracker_samples {
            samples.clear();
        }
        self.segment_started = Option::None;
        self.recording_started = Option::None;
        if outcome == SegmentAccumulation::TooSmallHeadMotion {
            // Keep the original wait deadline and any evidence from earlier strides.
            self.status = if self.automatic_retry {
                NeedMoreMovement
            } else {
                WaitingForMovement
            };
            for m in &mut self.movement {
                m.reset_stride();
            }
            return;
        }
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
                movement.reset_stride();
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
        if leg_cue(motion) {
            for bone in Bone::ALL {
                let i = bone.index();
                if functional::supports(bone, motion)
                    && self.accumulated[i].orientation_weight == 0.0
                    && matches!(self.estimates[i], StepEstimate::Disputed(p) if p.stride.is_none())
                {
                    self.estimates[i] = StepEstimate::Empty;
                }
            }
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
                self.needs_motion(b, motion) && self.movement[b.index()].pose_for_prompt(at)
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
                } else if self.progress.bones[i] != Some(StepIssue::ReadyEstimate)
                    && (!settled || !m.pose_settled(at))
                {
                    self.progress.bones[i] = Some(StepIssue::Moving);
                } else if matches!(
                    self.progress.bones[i],
                    Some(StepIssue::Weak | StepIssue::Moving | StepIssue::ReadyEstimate)
                ) || (self.progress.bones[i] == Some(StepIssue::Inconsistent)
                    && candidate.stride.is_some_and(reliable_travel))
                {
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
        motion: StepMotion,
        fit: functional::AxisFit,
    ) -> Result<functional::AxisFit, StepIssue> {
        use functional::AxisFit::{Estimate, Ready};

        let (Ready(yaw) | Estimate(yaw)) = fit;
        let agreement = leg_cue_agreement(motion);
        let travel_agreement = agreement.max(STRIDE_TRAVEL_AGREEMENT);
        let acc = self.accumulated[i];
        // Unreliable fallback endpoints must never veto or falsely corroborate a leg cue,
        // and a clean full-amplitude cue must supersede an earlier uncorroborated shallow Estimate.
        let unreliable_stride = match self.estimates[i] {
            StepEstimate::Candidate(prior) | StepEstimate::Disputed(prior) => {
                prior.stride.is_some_and(|s| !reliable_travel(s))
            }
            StepEstimate::Empty => false,
        };
        if unreliable_stride {
            self.estimates[i] = StepEstimate::Empty;
            if acc.segment_count == 0 {
                self.accumulated[i] = AccumulatedBone::default();
            }
        }
        let acc = self.accumulated[i];
        let has_stride_axis = acc.orientation_weight > 0.0
            && (acc.segment_count == 0 || acc.disp_head_len_sum >= MIN_HEAD_PATH_METRES);
        // An uncorroborated single-segment stride hinge (no travel and no multi-segment
        // accumulation) must not veto or override Bend/Heels across retries.
        let apply_stride_plane = has_stride_axis
            && (acc.segment_count > 0 || !matches!(self.estimates[i], StepEstimate::Empty));
        if has_stride_axis && !apply_stride_plane {
            self.accumulated[i] = AccumulatedBone::default();
        }
        let weak_prior = matches!(fit, Ready(_))
            && matches!(
                self.estimates[i],
                StepEstimate::Disputed(prior) if !apply_stride_plane && prior.stride.is_none()
            );
        if weak_prior {
            self.estimates[i] = StepEstimate::Empty;
        }
        // Validate against a corroborated gait hinge; keep Ready's directed angle as primary
        // and only shift shallow Estimates onto the gait plane.
        let mut delta = if apply_stride_plane {
            nearest_axis_delta(acc.direction_sin.atan2(acc.direction_cos), yaw)
        } else {
            0.0
        };
        if let StepEstimate::Candidate(prior) | StepEstimate::Disputed(prior) = self.estimates[i] {
            let prior_limit = if prior.stride.is_some() || apply_stride_plane {
                travel_agreement
            } else {
                agreement
            };
            if delta.abs() > agreement
                || prior
                    .heading_alignment
                    .angle_between(crate::yaw_rotation(yaw))
                    > prior_limit
            {
                self.estimates[i] = StepEstimate::Disputed(prior);
                return Err(StepIssue::Inconsistent);
            }
            if matches!(fit, Estimate(_)) && acc.segment_count == 0 && apply_stride_plane {
                let [_, y, _, w] = prior.heading_alignment.xyzw();
                let travel = nearest_axis_delta(2.0 * y.atan2(w), yaw);
                if acc.orientation_weight > 1.0 || (travel - delta).abs() > CUE_AGREEMENT {
                    // Take the circular median around the corroborating cue.
                    delta = 0.0_f32.clamp(delta.min(travel), delta.max(travel));
                }
            }
        } else if apply_stride_plane && delta.abs() > agreement {
            return Err(StepIssue::Inconsistent);
        }
        Ok(match fit {
            Ready(_) => Ready(yaw),
            Estimate(_) => Estimate(yaw + if apply_stride_plane { delta } else { 0.0 }),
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
            if !self.head_quiet(STAND_TIME) {
                return;
            }
            if matches!(
                motion,
                StepMotion::Bend | StepMotion::Heels | StepMotion::Lean
            ) {
                for bone in Bone::ALL {
                    if functional::supports(bone, motion) {
                        self.movement[bone.index()].settle_stance_adjustment(at);
                    }
                }
            }
            if elapsed < functional::MIN_RECORDING {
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
                        if motion == StepMotion::Heels
                            && !m.gap
                            && matches!(self.estimates[i], StepEstimate::Candidate(travel)
                                if travel.stride.is_some_and(reliable_travel))
                            && self.progress.bones[i] != Some(StepIssue::Moving)
                        {
                            if !m.heel_landed(bone) {
                                return;
                            }
                            probe[usize::from(bone == Bone::RightFoot)] = true;
                        } else if !m.settled_near_return(bone, motion, at) {
                            self.progress.bones[i] = Some(StepIssue::Moving);
                            return;
                        }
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
            && !matches!(self.head_samples.as_slice(), [start, peak, trough]
                if peak.position.0[1] - start.position.0[1] <= MAX_BEND_RISE_METRES
                    || peak.position.0[1] - start.position.0[1]
                        <= start.position.0[1] - trough.position.0[1]);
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
                // A peer can delay evaluation until timeout. Let the full fit judge closure
                // against its measured peak for the same quiet returns as before timeout.
                let near_return = !check_stride
                    && !returned
                    && settled
                    && m.attempted(motion)
                    && (!expired || m.settled_near_return(bone, motion, at));
                let fit_axis = |evidence| {
                    functional::fit_axis(
                        &m.poses,
                        bone,
                        motion,
                        reference,
                        self.progress.algorithm,
                        evidence,
                    )
                };
                let fit = if held_heel {
                    match fit_axis(functional::Evidence::HeelTravel) {
                        Err(StepIssue::Moving) if near_return => {
                            fit_axis(functional::Evidence::None)
                        }
                        fit => fit,
                    }
                } else {
                    fit_axis(functional::Evidence::None)
                };
                if near_return
                    || matches!(fit, Err(StepIssue::Gap | StepIssue::Missing))
                    || returned
                    || held_heel
                {
                    fit
                } else {
                    Err(StepIssue::Moving)
                }
            };
            // A peer's cue can refine or contradict a completed stride, but a poor cue cannot veto it.
            if let Some(stride) = stride {
                if self.results[i].is_none()
                    && matches!(estimate, Err(StepIssue::Gap | StepIssue::Missing))
                {
                    self.estimates[i] = StepEstimate::Empty;
                    self.progress.bones[i] = Some(StepIssue::Gap);
                } else if let Ok(functional::AxisFit::Ready(yaw)) = estimate {
                    let hinge = crate::yaw_rotation(yaw);
                    let diff = stride.heading_alignment.angle_between(hinge);
                    if diff > STRIDE_TRAVEL_AGREEMENT {
                        self.results[i] = None;
                        self.estimates[i] = StepEstimate::Disputed(stride);
                        self.progress.bones[i] = Some(StepIssue::Inconsistent);
                        repeat = true;
                    } else if diff <= leg_cue_agreement(motion) {
                        if let Some(existing) = &mut self.results[i] {
                            existing.heading_alignment = hinge;
                        } else if let StepEstimate::Candidate(existing) = &mut self.estimates[i] {
                            existing.heading_alignment = hinge;
                        }
                    }
                }
                continue;
            }
            let estimate = if leg_cue(motion) {
                estimate.and_then(|fit| self.reconcile_leg_cue(i, motion, fit))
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
                            let limit = if leg_cue(motion) {
                                if prior.stride.is_some()
                                    || self.accumulated[i].orientation_weight > 0.0
                                {
                                    leg_cue_agreement(motion).max(STRIDE_TRAVEL_AGREEMENT)
                                } else {
                                    leg_cue_agreement(motion)
                                }
                            } else {
                                CUE_AGREEMENT
                            };
                            if prior.heading_alignment.angle_between(heading_alignment) <= limit {
                                let accepted = if leg_cue(motion) && prior.stride.is_some() {
                                    StepMountingResult {
                                        heading_alignment,
                                        stride: None,
                                    }
                                } else {
                                    prior
                                };
                                self.estimates[i] = StepEstimate::Candidate(accepted);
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
                    repeat |= self.movement[i].pose_for_prompt(at);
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
        let head_xz = head.project_xz();
        let head_len = head_xz.length();
        let stride_yaw = crate::yaw_rotation((-head_xz.0[0]).atan2(-head_xz.0[2]));
        let oblique_leg_stride =
            -reference.inverse().rotate_vector(head_xz).0[2] < head_len * 8_f32.to_radians().cos();
        for bone in Bone::ALL {
            let i = bone.index();
            let movement = &self.movement[i];
            if self.progress.bones[i].is_none() || self.results[i].is_some() || movement.gap {
                continue;
            }
            let guided = self.progress.algorithm == StepMountingAlgorithm::Enhanced;
            if guided && oblique_leg_stride && functional::supports(bone, StepMotion::Step) {
                continue;
            }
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
            let step_ref = if guided { stride_yaw } else { reference };
            let axis =
                if functional::supports(bone, StepMotion::Step) && movement.pose_available(end) {
                    functional::fit_axis(
                        &movement.poses,
                        bone,
                        StepMotion::Step,
                        step_ref,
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
                if estimate.is_none() {
                    let acc = &mut self.accumulated[i];
                    if let Ok(axis) = axis
                        && !curved
                        && acc.segment_count == 0
                        && (self.total_head_path_metres >= MIN_HEAD_PATH_METRES
                            || self.automatic_retry)
                    {
                        (acc.direction_sin, acc.direction_cos) = axis.sin_cos();
                        acc.orientation_weight = 1.0;
                    }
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
                            {
                                if curved
                                    && let [Some(a), Some(b)] = arcs.each_ref().map(|arc| arc.yaw())
                                    && nearest_axis_delta(a, b).abs() > CUE_AGREEMENT
                                {
                                    // A longer swing must not drown out the shorter return arc.
                                    let (sa, ca) = a.sin_cos();
                                    let (sb, cb) = b.sin_cos();
                                    acc.direction_sin = sa + sb;
                                    acc.direction_cos = ca + cb;
                                    acc.orientation_weight = 2.0;
                                } else if !curved {
                                    (acc.direction_sin, acc.direction_cos) = axis.sin_cos();
                                    acc.orientation_weight = 1.0;
                                }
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
                            let acc = &mut self.accumulated[i];
                            if acc.segment_count == 0
                                && (self.total_head_path_metres >= MIN_HEAD_PATH_METRES
                                    || self.automatic_retry)
                            {
                                (acc.direction_sin, acc.direction_cos) = axis.sin_cos();
                                acc.orientation_weight = 1.0;
                            }
                            // Vertical noise can keep a planted tracker active. Require quiet XZ travel
                            // and the full gait fit before skipping the directed cue.
                            let delta = nearest_axis_delta(axis, travel);
                            if delta.abs() <= 4_f32.to_radians()
                                && head_len >= MIN_HEAD_PATH_METRES
                                && fit.stride.is_some_and(reliable_travel)
                                && movement
                                    .window(&self.tracker_samples[i], onset, end, bone, true)
                                    .is_ok()
                                && functional::estimate(
                                    &movement.poses,
                                    bone,
                                    StepMotion::Step,
                                    step_ref,
                                )
                                .is_ok()
                            {
                                self.progress.bones[i] = Some(StepIssue::ReadyEstimate);
                            }
                            fit.heading_alignment = crate::yaw_rotation(travel + delta);
                            fit.stride = None;
                        }
                        Some(yaw) => {
                            if guided {
                                let acc = &mut self.accumulated[i];
                                if acc.segment_count == 0
                                    && (self.total_head_path_metres >= MIN_HEAD_PATH_METRES
                                        || self.automatic_retry)
                                {
                                    (acc.direction_sin, acc.direction_cos) = axis.sin_cos();
                                    acc.orientation_weight = 1.0;
                                }
                            }
                            fit.heading_alignment = crate::yaw_rotation(yaw);
                        }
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

    fn finish_classic(&mut self, at: MonoTime) {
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
                || (!samples.is_empty() && !self.movement[i].accel_settled(at))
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
                .angle_between(crate::yaw_rotation(-3.07))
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
    fn guided_yaw_adjustment_does_not_spend_a_flexion_retry() {
        let at = |ms| MonoTime::from_elapsed(Duration::from_millis(ms));
        for (bone, motion, degrees, early) in [
            (Bone::LeftLowerLeg, StepMotion::Bend, 6.0_f32, false),
            (Bone::RightFoot, StepMotion::Heels, 14.0, false),
            (Bone::RightFoot, StepMotion::Heels, 14.0, true),
            (Bone::Hip, StepMotion::Lean, 6.0, false),
        ] {
            let mut step = StepMounting::default();
            step.start_with_trackers(at(0), StepMountingAlgorithm::Enhanced, [(bone, 1)]);
            let mut start = None;
            for ms in (0..=10_000).step_by(20) {
                let walk = ((ms as f32 - 800.0) / 1000.0).clamp(0.0, 1.0);
                let p = step.progress();
                let t = if p.motion == motion && p.prepare_seconds == 0 {
                    (ms - *start.get_or_insert(ms)) as f32 * 0.001
                } else {
                    0.0
                };
                let (pivot, delay) = if early {
                    ((t / 0.2).min(1.0), 0.3)
                } else {
                    (bend_pulse(t), 2.2)
                };
                let yaw = degrees.to_radians() * pivot;
                let flexion = -0.6 * bend_pulse(t - delay);
                let pose = Rotation::<WorldSpace, WorldSpace>::from_axis_angle(Vector::X, flexion)
                    * Rotation::from_axis_angle(Vector::Y, yaw);
                step.observe_head_pose(
                    at(ms),
                    Point::new(0.0, 1.6, -0.6 * walk),
                    Rotation::IDENTITY,
                );
                step.observe_tracker_pose(1, at(ms), pose);
                step.advance(at(ms));
                assert_eq!(step.progress().retry, 0, "{motion:?}");
                if !step.running() {
                    break;
                }
            }
            assert!(start.is_some());
            let yaw = step.result(bone).expect("clean flexion").heading_alignment;
            assert!(yaw.angle_between(Rotation::IDENTITY) < 0.01, "{motion:?}");
        }
    }

    #[test]
    fn guided_bend_timeout_keeps_the_settled_shin_and_retries_only_its_peer() {
        let at = |ms| MonoTime::from_elapsed(Duration::from_millis(ms));
        let [left, right] = [Bone::LeftLowerLeg, Bone::RightLowerLeg];
        for (residual, expected) in [
            (Some(0.0_f32), StepIssue::Ready),
            (Some(5.3), StepIssue::Moving),
            (None, StepIssue::Gap),
        ] {
            let mut step = StepMounting::default();
            step.start_with_trackers(
                at(0),
                StepMountingAlgorithm::Enhanced,
                [(left, 1), (right, 2)],
            );
            let mut starts = [None; 2];
            for ms in (0..=32_000).step_by(20) {
                let walk = ((ms as f32 - 800.0) / 1000.0).clamp(0.0, 1.0);
                let p = step.progress();
                let mut pitches = [0.0; 2];
                if p.motion == StepMotion::Bend && p.prepare_seconds == 0 {
                    let start = *starts[usize::from(p.retry)].get_or_insert(ms);
                    let t = (ms - start) as f32 * 0.001;
                    let bend = -28_f32.to_radians() * bend_pulse(t);
                    let landing = ((t - 1.0) / 0.6).clamp(0.0, 1.0);
                    if p.retry == 0 {
                        // 4.9° is within 18% of 28°, but outside 18% of the early 95% peak.
                        pitches[0] = bend - 4.9_f32.to_radians() * landing;
                        pitches[1] = if t < 1.6 {
                            bend
                        } else {
                            0.08 * (20.0 * t).sin()
                        };
                    } else {
                        assert_eq!(p.bones[left.index()], Some(StepIssue::Ready));
                        pitches = [
                            -bend,
                            bend - residual.unwrap_or_default().to_radians() * landing,
                        ];
                    }
                }
                step.observe_head_pose(
                    at(ms),
                    Point::new(0.0, 1.6, -0.6 * walk),
                    Rotation::IDENTITY,
                );
                for (i, pitch) in pitches.into_iter().enumerate() {
                    if i == 1 && p.retry > 0 && residual.is_none() {
                        continue;
                    }
                    let pose = Rotation::from_axis_angle(Vector::X, pitch);
                    step.observe_tracker_pose(i as u64 + 1, at(ms), pose);
                }
                step.advance(at(ms));
                if !step.running() {
                    break;
                }
            }
            assert!(starts[1].is_some());
            let yaw = step.result(left).unwrap().heading_alignment;
            assert!(yaw.angle_between(Rotation::IDENTITY) < 0.01);
            assert_eq!(step.progress().bones[right.index()], Some(expected));
            if expected == StepIssue::Ready {
                assert_eq!(step.status(), StepMountingStatus::Done);
                assert!(step.result(right).is_some());
            } else {
                assert_eq!(step.status(), StepMountingStatus::Partial);
                assert!(step.result(right).is_none());
            }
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

    #[test]
    fn guided_axis_travel_gap_between_14_and_22_deg_resolves_clean_bend() {
        let at = |ms| MonoTime::from_elapsed(Duration::from_millis(ms));
        for (bone, bend_peak, expected_issue) in [
            (Bone::LeftUpperLeg, 0.45_f32, StepIssue::Ready),
            (Bone::LeftLowerLeg, -0.11_f32, StepIssue::ReadyEstimate),
        ] {
            let mut step = StepMounting::default();
            step.start_with_trackers(at(0), StepMountingAlgorithm::Enhanced, [(bone, 1)]);
            let mut cue_start = None;
            for ms in (0..=16_000).step_by(20) {
                let t = ((ms as f32 - 800.0) / 1000.0).clamp(0.0, 1.0);
                let phase = std::f32::consts::TAU * t;
                let z = -0.6 * (t - phase.sin() / std::f32::consts::TAU);
                step.observe_head_pose(at(ms), Point::new(0.0, 1.6, z), Rotation::IDENTITY);
                let p = step.progress();
                let pitch = if p.motion == StepMotion::Bend && p.prepare_seconds == 0 {
                    let start = *cue_start.get_or_insert(ms);
                    bend_peak * bend_pulse((ms - start) as f32 * 0.001)
                } else {
                    let accel = Vector::Z.scale(-0.6 * std::f32::consts::TAU * phase.sin());
                    step.observe_tracker_acceleration(
                        1,
                        AccelerationSample {
                            at: at(ms),
                            acceleration: crate::yaw_rotation(18.0_f32.to_radians())
                                .rotate_vector(accel),
                        },
                    );
                    let swing = if bone == Bone::LeftLowerLeg {
                        -0.45
                    } else {
                        0.50
                    };
                    swing * (phase * 0.5).sin()
                };
                step.observe_tracker_pose(1, at(ms), Rotation::from_axis_angle(Vector::X, pitch));
                step.advance(at(ms));
                if !step.running() {
                    break;
                }
            }
            assert_eq!(step.progress().retry, 0, "{bone:?}");
            assert_eq!(
                step.progress().bones[bone.index()],
                Some(expected_issue),
                "{bone:?}"
            );
            let fit = step.result(bone).expect("resolved via circular median");
            assert!(
                fit.heading_alignment
                    .angle_between(crate::yaw_rotation(0.0))
                    < 0.02,
                "{bone:?}: {:?}",
                fit.heading_alignment
            );
        }
    }

    #[test]
    fn guided_shallow_bend_attempt_does_not_veto_clean_retry() {
        let at = |ms| MonoTime::from_elapsed(Duration::from_millis(ms));
        let bone = Bone::LeftLowerLeg;
        let mut step = StepMounting::default();
        step.start_with_trackers(at(0), StepMountingAlgorithm::Enhanced, [(bone, 1)]);
        let mut starts = [None; 2];
        for ms in (0..=26_000).step_by(20) {
            let t = ((ms as f32 - 800.0) / 1000.0).clamp(0.0, 1.0);
            let z = -0.6 * t;
            step.observe_head_pose(at(ms), Point::new(0.0, 1.6, z), Rotation::IDENTITY);
            let p = step.progress();
            let (yaw, pitch) = if p.motion == StepMotion::Bend && p.prepare_seconds == 0 {
                let start = *starts[usize::from(p.retry)].get_or_insert(ms);
                let pulse = bend_pulse((ms - start) as f32 * 0.001);
                if p.retry == 0 {
                    (30.0_f32.to_radians(), -0.11 * pulse)
                } else {
                    (0.0, -0.45 * pulse)
                }
            } else {
                (0.0, 0.0)
            };
            let axis = crate::yaw_rotation(yaw).rotate_vector(Vector::X);
            step.observe_tracker_pose(
                1,
                at(ms),
                Rotation::from_axis_angle(axis.into_space(), pitch),
            );
            step.advance(at(ms));
            if !step.running() {
                break;
            }
        }
        assert!(starts[1].is_some());
        assert_eq!(step.progress().bones[bone.index()], Some(StepIssue::Ready));
        let fit = step
            .result(bone)
            .expect("clean retry overrides shallow estimate");
        assert!(
            fit.heading_alignment
                .angle_between(crate::yaw_rotation(0.0))
                < 0.02
        );
    }

    #[test]
    fn guided_unreliable_endpoint_does_not_veto_clean_bend_and_is_not_promoted() {
        let at = |ms| MonoTime::from_elapsed(Duration::from_millis(ms));
        let bone = Bone::LeftUpperLeg;
        for clean_bend in [true, false] {
            let mut step = StepMounting::default();
            step.start_with_trackers(at(0), StepMountingAlgorithm::Enhanced, [(bone, 1)]);
            let mut starts = [None; 2];
            for ms in (0..=26_000).step_by(20) {
                let t = ((ms as f32 - 800.0) / 1000.0).clamp(0.0, 1.0);
                let phase = std::f32::consts::TAU * t;
                let z = -0.6 * (t - phase.sin() / std::f32::consts::TAU);
                step.observe_head_pose(at(ms), Point::new(0.0, 1.6, z), Rotation::IDENTITY);
                let p = step.progress();
                let (yaw, pitch) = if p.motion == StepMotion::Bend && p.prepare_seconds == 0 {
                    let start = *starts[usize::from(p.retry)].get_or_insert(ms);
                    let u = (ms - start) as f32 * 0.001;
                    let pulse = bend_pulse(u);
                    if clean_bend {
                        (0.0, 0.45 * pulse)
                    } else {
                        // Direction-reversing bend fails functional consistency.
                        (
                            0.0,
                            0.45 * (std::f32::consts::TAU * ((u - 0.4) / 1.2).clamp(0.0, 1.0))
                                .sin(),
                        )
                    }
                } else {
                    // Weak, noisy 10 cm acceleration pointing 60 deg off produces an unreliable endpoint.
                    let accel = Vector::Z.scale(-0.10 * std::f32::consts::TAU * phase.sin());
                    step.observe_tracker_acceleration(
                        1,
                        AccelerationSample {
                            at: at(ms),
                            acceleration: crate::yaw_rotation(60.0_f32.to_radians())
                                .rotate_vector(accel),
                        },
                    );
                    (0.0, 0.0)
                };
                let axis = crate::yaw_rotation(yaw).rotate_vector(Vector::X);
                step.observe_tracker_pose(
                    1,
                    at(ms),
                    Rotation::from_axis_angle(axis.into_space(), pitch),
                );
                step.advance(at(ms));
                if !step.running() {
                    break;
                }
            }
            if clean_bend {
                assert_eq!(step.progress().bones[bone.index()], Some(StepIssue::Ready));
                let fit = step.result(bone).expect("clean bend accepted");
                assert!(
                    fit.heading_alignment
                        .angle_between(crate::yaw_rotation(0.0))
                        < 0.02
                );
            } else {
                assert_eq!(
                    step.progress().bones[bone.index()],
                    Some(StepIssue::Inconsistent)
                );
                assert!(step.result(bone).is_none());
            }
        }
    }

    #[test]
    fn guided_ready_estimate_survives_later_cue_sway_and_bend_allows_small_straightening() {
        let at = |ms| MonoTime::from_elapsed(Duration::from_millis(ms));
        let mut step = StepMounting::default();
        step.start_with_trackers(
            at(0),
            StepMountingAlgorithm::Enhanced,
            [(Bone::LeftUpperLeg, 1), (Bone::UpperChest, 2)],
        );
        let mut bend_start = None;
        let mut lean_start = None;
        for ms in (0..=26_000).step_by(20) {
            let t = ((ms as f32 - 800.0) / 1000.0).clamp(0.0, 1.0);
            let phase = std::f32::consts::TAU * t;
            let z = -0.6 * (t - phase.sin() / std::f32::consts::TAU);
            let p = step.progress();
            let mut head_y = 1.60;
            let mut leg_pitch = 0.0;
            let mut chest_pitch = 0.0;
            if p.motion == StepMotion::Step {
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
                        acceleration: crate::yaw_rotation(0.12).rotate_vector(accel),
                    },
                );
                leg_pitch = 0.50 * (phase * 0.5).sin();
            } else if p.motion == StepMotion::Bend && p.prepare_seconds == 0 {
                let start = *bend_start.get_or_insert(ms);
                let u = (ms - start) as f32 * 0.001;
                // Rise +7.5 cm (small straightening) before squatting -20 cm (drop > rise).
                let rise = 0.075 * (std::f32::consts::PI * (u / 0.35).clamp(0.0, 1.0)).sin();
                let squat = bend_pulse(u);
                head_y = 1.55 + rise - 0.20 * squat;
                leg_pitch = 0.11 * squat;
            } else if p.motion == StepMotion::Lean && p.prepare_seconds == 0 {
                let start = *lean_start.get_or_insert(ms);
                let u = (ms - start) as f32 * 0.001;
                let lean = bend_pulse(u);
                chest_pitch = -0.45 * lean;
                // Leg sways slightly while torso leans; ReadyEstimate must not drop to Moving.
                leg_pitch = 0.08 * (u * 5.0).sin();
            }
            step.observe_head_pose(at(ms), Point::new(0.0, head_y, z), Rotation::IDENTITY);
            step.observe_tracker_pose(1, at(ms), Rotation::from_axis_angle(Vector::X, leg_pitch));
            step.observe_tracker_pose(2, at(ms), Rotation::from_axis_angle(Vector::X, chest_pitch));
            step.advance(at(ms));
            if !step.running() {
                break;
            }
        }
        assert!(bend_start.is_some());
        assert!(lean_start.is_some());
        assert_eq!(
            step.progress().bones[Bone::LeftUpperLeg.index()],
            Some(StepIssue::ReadyEstimate)
        );
        assert!(step.result(Bone::LeftUpperLeg).is_some());
        assert_eq!(
            step.progress().bones[Bone::UpperChest.index()],
            Some(StepIssue::Ready)
        );
    }

    #[test]
    fn guided_unreliable_endpoint_after_shallow_retry_and_uncorroborated_hinge_do_not_veto_clean_bend()
     {
        let at = |ms| MonoTime::from_elapsed(Duration::from_millis(ms));
        let bone = Bone::LeftLowerLeg;
        // Case 1: unreliable endpoint on Step -> shallow Estimate on retry 0 -> clean Ready on retry 1.
        // Case 2: uncorroborated single-segment stride hinge (no accel) 28 deg off -> clean Ready on retry 0.
        for with_unreliable_accel in [true, false] {
            let mut step = StepMounting::default();
            step.start_with_trackers(at(0), StepMountingAlgorithm::Enhanced, [(bone, 1)]);
            let mut starts = [None; 2];
            for ms in (0..=26_000).step_by(20) {
                let t = ((ms as f32 - 800.0) / 1000.0).clamp(0.0, 1.0);
                let phase = std::f32::consts::TAU * t;
                let z = -0.6 * (t - phase.sin() / std::f32::consts::TAU);
                step.observe_head_pose(at(ms), Point::new(0.0, 1.6, z), Rotation::IDENTITY);
                let p = step.progress();
                let (yaw, pitch) = if p.motion == StepMotion::Bend && p.prepare_seconds == 0 {
                    let start = *starts[usize::from(p.retry)].get_or_insert(ms);
                    let pulse = bend_pulse((ms - start) as f32 * 0.001);
                    if with_unreliable_accel && p.retry == 0 {
                        (0.0, -0.11 * pulse)
                    } else {
                        (0.0, -0.45 * pulse)
                    }
                } else if with_unreliable_accel {
                    let accel = Vector::Z.scale(-0.10 * std::f32::consts::TAU * phase.sin());
                    step.observe_tracker_acceleration(
                        1,
                        AccelerationSample {
                            at: at(ms),
                            acceleration: crate::yaw_rotation(60.0_f32.to_radians())
                                .rotate_vector(accel),
                        },
                    );
                    (60.0_f32.to_radians(), -0.45 * (phase * 0.5).sin())
                } else {
                    (28.0_f32.to_radians(), -0.45 * (phase * 0.5).sin())
                };
                let axis = crate::yaw_rotation(yaw).rotate_vector(Vector::X);
                step.observe_tracker_pose(
                    1,
                    at(ms),
                    Rotation::from_axis_angle(axis.into_space(), pitch),
                );
                step.advance(at(ms));
                if !step.running() {
                    break;
                }
            }
            assert_eq!(
                step.progress().bones[bone.index()],
                Some(StepIssue::Ready),
                "with_unreliable_accel={with_unreliable_accel}"
            );
            let fit = step.result(bone).expect("clean bend accepted");
            assert!(
                fit.heading_alignment
                    .angle_between(crate::yaw_rotation(0.0))
                    < 0.02,
                "with_unreliable_accel={with_unreliable_accel}: {:?}",
                fit.heading_alignment
            );
        }
    }

    #[test]
    fn guided_clean_bend_keeps_its_angle_and_oblique_stride_defers_legs() {
        let at = |ms| MonoTime::from_elapsed(Duration::from_millis(ms));
        // Straight stride where Step 1 produces noisy thigh axes within 18 deg of clean Bend
        // and finalizes RightLowerLeg slightly off; Bend must keep its own thigh angles and
        // refine the finalized shin.
        {
            let mut step = StepMounting::default();
            step.start_with_trackers(
                at(0),
                StepMountingAlgorithm::Enhanced,
                [
                    (Bone::LeftUpperLeg, 1),
                    (Bone::RightUpperLeg, 2),
                    (Bone::RightLowerLeg, 3),
                ],
            );
            let true_yaws = [
                2.4_f32.to_radians(),
                14.0_f32.to_radians(),
                24.2_f32.to_radians(),
            ];
            let step_yaws = [
                16.4_f32.to_radians(),
                3.0_f32.to_radians(),
                22.0_f32.to_radians(),
            ];
            let mut bend_start = None;
            for ms in (0..=16_000).step_by(20) {
                let t = ((ms as f32 - 800.0) / 1000.0).clamp(0.0, 1.0);
                let phase = std::f32::consts::TAU * t;
                let z = -0.6 * (t - phase.sin() / std::f32::consts::TAU);
                let p = step.progress();
                let mut head_y = 1.60;
                if p.motion == StepMotion::Bend && p.prepare_seconds == 0 {
                    let start = *bend_start.get_or_insert(ms);
                    let u = (ms - start) as f32 * 0.001;
                    let pulse = bend_pulse(u);
                    head_y = 1.60 - 0.20 * pulse;
                    for (idx, (id, pitch)) in
                        [(1, 0.85), (2, 0.85), (3, -0.45)].into_iter().enumerate()
                    {
                        let axis = crate::yaw_rotation(true_yaws[idx]).rotate_vector(Vector::X);
                        step.observe_tracker_pose(
                            id,
                            at(ms),
                            Rotation::from_axis_angle(axis.into_space(), pitch * pulse),
                        );
                    }
                } else {
                    let noise = if ms < 1800 {
                        0.0
                    } else if ms % 40 == 0 {
                        0.6
                    } else {
                        -0.6
                    };
                    let az = -0.6 * std::f32::consts::TAU * phase.sin();
                    for (idx, (id, swing, noisy)) in
                        [(1, 0.50, true), (2, 0.50, true), (3, -0.50, false)]
                            .into_iter()
                            .enumerate()
                    {
                        let accel =
                            Vector::Z.scale(az) + Vector::Y.scale(if noisy { noise } else { 0.0 });
                        let accel_yaw = step_yaws[idx] + if noisy { 0.12 } else { 0.0 };
                        step.observe_tracker_acceleration(
                            id,
                            AccelerationSample {
                                at: at(ms),
                                acceleration: crate::yaw_rotation(accel_yaw).rotate_vector(accel),
                            },
                        );
                        let axis = crate::yaw_rotation(step_yaws[idx]).rotate_vector(Vector::X);
                        step.observe_tracker_pose(
                            id,
                            at(ms),
                            Rotation::from_axis_angle(
                                axis.into_space(),
                                swing * (phase * 0.5).sin(),
                            ),
                        );
                    }
                }
                step.observe_head_pose(at(ms), Point::new(0.0, head_y, z), Rotation::IDENTITY);
                step.advance(at(ms));
                if !step.running() {
                    break;
                }
            }
            assert!(bend_start.is_some());
            assert_eq!(step.status(), StepMountingStatus::Done);
            for (bone, expected) in [
                (Bone::LeftUpperLeg, true_yaws[0]),
                (Bone::RightUpperLeg, true_yaws[1]),
                (Bone::RightLowerLeg, true_yaws[2]),
            ] {
                let fit = step.result(bone).expect("solved bone");
                assert!(
                    fit.heading_alignment
                        .angle_between(crate::yaw_rotation(expected))
                        < 1.0_f32.to_radians(),
                    "{bone:?}: got {:?}, expected {:.2} deg",
                    fit.heading_alignment,
                    expected.to_degrees()
                );
            }
        }

        // Oblique Step 1 (-14 deg off head forward): torso solves via velocity Procrustes while
        // legs defer to Bend without being finalized or vetoed by the oblique stride.
        {
            let mut step = StepMounting::default();
            step.start_with_trackers(
                at(0),
                StepMountingAlgorithm::Enhanced,
                [
                    (Bone::UpperChest, 1),
                    (Bone::LeftUpperLeg, 2),
                    (Bone::RightUpperLeg, 3),
                ],
            );
            let chest_yaw = 13.5_f32.to_radians();
            let left_yaw = 2.4_f32.to_radians();
            let right_yaw = 14.0_f32.to_radians();
            let oblique = (-14.0_f32).to_radians();
            let step_dir = Vector::new(oblique.sin(), 0.0, -oblique.cos());
            let mut bend_start = None;
            let mut saw_legs_deferred = false;
            for ms in (0..=16_000).step_by(20) {
                let t = ((ms as f32 - 800.0) / 1000.0).clamp(0.0, 1.0);
                let phase = std::f32::consts::TAU * t;
                let s = 0.6 * (t - phase.sin() / std::f32::consts::TAU);
                let a = 0.6 * std::f32::consts::TAU * phase.sin();
                let p = step.progress();
                let mut head_y = 1.60;
                if p.motion == StepMotion::Bend {
                    if !saw_legs_deferred {
                        assert_eq!(p.bones[Bone::UpperChest.index()], Some(StepIssue::Ready));
                        assert_ne!(p.bones[Bone::LeftUpperLeg.index()], Some(StepIssue::Ready));
                        assert_ne!(p.bones[Bone::RightUpperLeg.index()], Some(StepIssue::Ready));
                        saw_legs_deferred = true;
                    }
                    if p.prepare_seconds == 0 {
                        let start = *bend_start.get_or_insert(ms);
                        let u = (ms - start) as f32 * 0.001;
                        let pulse = bend_pulse(u);
                        head_y = 1.60 - 0.20 * pulse;
                        for (id, yaw) in [(2, left_yaw), (3, right_yaw)] {
                            let axis = crate::yaw_rotation(yaw).rotate_vector(Vector::X);
                            step.observe_tracker_pose(
                                id,
                                at(ms),
                                Rotation::from_axis_angle(axis.into_space(), 0.85 * pulse),
                            );
                        }
                    } else {
                        for id in [2, 3] {
                            step.observe_tracker_pose(id, at(ms), Rotation::IDENTITY);
                        }
                    }
                } else {
                    step.observe_tracker_acceleration(
                        1,
                        AccelerationSample {
                            at: at(ms),
                            acceleration: crate::yaw_rotation(chest_yaw)
                                .rotate_vector(step_dir.scale(a)),
                        },
                    );
                    // Simulate oblique crab-step where leading thigh aligns with stride and
                    // trailing thigh shifts inward by 20 deg.
                    for (id, yaw) in [(2, left_yaw + 0.30), (3, right_yaw - 0.20)] {
                        step.observe_tracker_acceleration(
                            id,
                            AccelerationSample {
                                at: at(ms),
                                acceleration: crate::yaw_rotation(yaw)
                                    .rotate_vector(step_dir.scale(a)),
                            },
                        );
                        let axis = crate::yaw_rotation(yaw).rotate_vector(Vector::X);
                        step.observe_tracker_pose(
                            id,
                            at(ms),
                            Rotation::from_axis_angle(
                                axis.into_space(),
                                0.55 * (phase * 0.5).sin(),
                            ),
                        );
                    }
                }
                step.observe_head_pose(
                    at(ms),
                    Point::new(step_dir.0[0] * s, head_y, step_dir.0[2] * s),
                    Rotation::IDENTITY,
                );
                step.advance(at(ms));
                if !step.running() {
                    break;
                }
            }
            assert!(saw_legs_deferred);
            assert!(bend_start.is_some());
            assert_eq!(step.status(), StepMountingStatus::Done);
            for (bone, expected) in [
                (Bone::UpperChest, chest_yaw),
                (Bone::LeftUpperLeg, left_yaw),
                (Bone::RightUpperLeg, right_yaw),
            ] {
                let fit = step.result(bone).expect("solved bone");
                assert!(
                    fit.heading_alignment
                        .angle_between(crate::yaw_rotation(expected))
                        < 1.5_f32.to_radians(),
                    "{bone:?}: got {:?}, expected {:.2} deg",
                    fit.heading_alignment,
                    expected.to_degrees()
                );
            }
        }
    }

    #[test]
    fn guided_settled_shin_bend_and_deep_lean_complete_promptly_without_timeout() {
        let at = |ms| MonoTime::from_elapsed(Duration::from_millis(ms));
        // 1. Shin bends 28 deg and settles at 4.6 deg (above 4 deg) -> finishes Bend 0 promptly
        //    as Ready without hanging until RECORD_TIMEOUT.
        {
            let bone = Bone::LeftLowerLeg;
            let mut step = StepMounting::default();
            step.start_with_trackers(at(0), StepMountingAlgorithm::Enhanced, [(bone, 1)]);
            let mut bend_start = None;
            let mut done_at = None;
            for ms in (0..=16_000).step_by(20) {
                let t = ((ms as f32 - 800.0) / 1000.0).clamp(0.0, 1.0);
                let z = -0.6 * t;
                let p = step.progress();
                let mut head_y = 1.60;
                let mut pitch = 0.0;
                if p.motion == StepMotion::Bend && p.prepare_seconds == 0 {
                    let start = *bend_start.get_or_insert(ms);
                    let u = (ms - start) as f32 * 0.001;
                    let pulse = bend_pulse(u);
                    head_y = 1.60 - 0.20 * pulse;
                    let residual = 4.6_f32.to_radians() * ((u - 1.0) / 0.6).clamp(0.0, 1.0);
                    // Include a small 1.0 deg single-frame blip on the first frame to verify
                    // returned() compares against the quiet-hold mean rather than poses.first().
                    let blip = if ms == start {
                        (-1.0_f32).to_radians()
                    } else {
                        0.0
                    };
                    pitch = -28.0_f32.to_radians() * pulse - residual + blip;
                }
                step.observe_head_pose(at(ms), Point::new(0.0, head_y, z), Rotation::IDENTITY);
                step.observe_tracker_pose(1, at(ms), Rotation::from_axis_angle(Vector::X, pitch));
                step.advance(at(ms));
                if !step.running() {
                    done_at = Some(ms);
                    break;
                }
            }
            let start = bend_start.expect("bend cue ran");
            let end = done_at.expect("session finished");
            assert_eq!(step.status(), StepMountingStatus::Done);
            assert_eq!(step.progress().retry, 0);
            assert!(
                end - start < 3_500,
                "shin bend stalled for {} ms",
                end - start
            );
            assert!(
                step.result(bone)
                    .unwrap()
                    .heading_alignment
                    .angle_between(Rotation::IDENTITY)
                    < 1.0_f32.to_radians()
            );
        }

        // 2. Hip leans 76 deg with coupled 15 deg yaw and settles at 8.0 deg -> Ready promptly.
        // 3. Hip leans 76 deg and settles at 10.0 deg (> 8.5 deg limit) -> retries promptly
        //    (< 4 s, not 12 s timeout), then finishes cleanly on Lean 1.
        for (settled_deg, expect_retry) in [(8.0_f32, false), (10.0_f32, true)] {
            let bone = Bone::Hip;
            let mut step = StepMounting::default();
            step.start_with_trackers(at(0), StepMountingAlgorithm::Enhanced, [(bone, 1)]);
            let mut lean_starts = [None; 2];
            let mut retry_triggered_at = None;
            let mut done_at = None;
            for ms in (0..=22_000).step_by(20) {
                let t = ((ms as f32 - 800.0) / 1000.0).clamp(0.0, 1.0);
                let z = -0.6 * t;
                let p = step.progress();
                if p.motion == StepMotion::Lean && p.retry == 1 && retry_triggered_at.is_none() {
                    retry_triggered_at = Some(ms);
                }
                let q = if p.motion == StepMotion::Lean && p.prepare_seconds == 0 {
                    let start = *lean_starts[usize::from(p.retry)].get_or_insert(ms);
                    let u = (ms - start) as f32 * 0.001;
                    let pulse = bend_pulse(u);
                    let end_deg = if p.retry == 0 { settled_deg } else { 2.0 };
                    let residual = end_deg.to_radians() * ((u - 1.0) / 0.6).clamp(0.0, 1.0);
                    let pitch = -76.0_f32.to_radians() * pulse - residual;
                    let twist = -15.0_f32.to_radians() * pulse;
                    (Rotation::<WorldSpace, WorldSpace>::from_axis_angle(Vector::X, pitch)
                        * crate::yaw_rotation(twist))
                    .into_space()
                } else {
                    Rotation::IDENTITY
                };
                step.observe_head_pose(at(ms), Point::new(0.0, 1.60, z), Rotation::IDENTITY);
                step.observe_tracker_pose(1, at(ms), q);
                step.advance(at(ms));
                if !step.running() {
                    done_at = Some(ms);
                    break;
                }
            }
            let start0 = lean_starts[0].expect("lean 0 ran");
            let end = done_at.expect("session finished");
            assert_eq!(step.status(), StepMountingStatus::Done);
            if expect_retry {
                let retried = retry_triggered_at.expect("lean 1 retry ran");
                assert!(
                    retried - start0 < 4_000,
                    "settled hip lean hung for {} ms before retrying",
                    retried - start0
                );
            } else {
                assert_eq!(step.progress().retry, 0);
                assert!(
                    end - start0 < 3_500,
                    "deep hip lean stalled for {} ms",
                    end - start0
                );
            }
            assert!(
                step.result(bone)
                    .unwrap()
                    .heading_alignment
                    .angle_between(Rotation::IDENTITY)
                    < 2.0_f32.to_radians()
            );
        }
    }
}
