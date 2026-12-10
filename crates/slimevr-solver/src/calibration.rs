use std::collections::VecDeque;
use std::time::Duration;

use slimevr_domain::{
    BONE_COUNT, Bone, BoneRegion, BoneSpace, Metres, MonoTime, Point, Rotation, Vector, WorldSpace,
};

/// One position/orientation pair from the headset or lowest positional controller.
#[derive(Debug, Clone, Copy)]
pub struct HeightObservation {
    pub position: Point<WorldSpace>,
    pub rotation: Rotation<BoneSpace, WorldSpace>,
}

/// Current instruction or terminal outcome of a height calibration.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum HeightCalibrationStatus {
    #[default]
    None,
    RecordingFloor,
    WaitingForControllerPitch,
    WaitingForRise,
    WaitingForForwardLook,
    RecordingHeight,
    Done,
    ErrorTooSmall,
    ErrorTooHigh,
    ErrorTimeout,
}

#[derive(Debug, Default)]
struct Stability {
    filtered: Option<Point<WorldSpace>>,
    energy: f32,
    since: Option<MonoTime>,
}

impl Stability {
    fn update(&mut self, at: MonoTime, point: Point<WorldSpace>, threshold: f32) -> Duration {
        let filtered = self.filtered.unwrap_or(point).lerp(point, 0.1);
        self.filtered = Some(filtered);
        self.energy = 0.9 * self.energy + 0.1 * (point - filtered).length_sq();
        if self.energy > threshold * threshold {
            *self = Self::default();
            return Duration::ZERO;
        }
        let since = *self.since.get_or_insert(at);
        at.checked_since(since).unwrap_or_default()
    }
}

/// Floor and eye-height calibration driven by externally sampled observations and monotonic time.
#[derive(Debug, Default)]
pub struct HeightCalibration {
    status: HeightCalibrationStatus,
    started: Option<MonoTime>,
    last_controller_sample: Option<MonoTime>,
    last_head_sample: Option<MonoTime>,
    floor: Option<f32>,
    height: f32,
    stability: Stability,
}

impl HeightCalibration {
    /// Source period for the headset and controller snapshots.
    pub const SAMPLE_INTERVAL: Duration = Duration::from_millis(16);

    /// Starts a new measurement from the floor phase.
    pub fn start(&mut self, at: MonoTime) {
        *self = Self {
            status: HeightCalibrationStatus::RecordingFloor,
            started: Some(at),
            ..Self::default()
        };
    }

    /// Discards the current session and its preview height.
    pub fn cancel(&mut self) {
        *self = Self::default();
    }

    /// Reports timeout even if no positioning samples are arriving.
    pub fn advance(&mut self, at: MonoTime) {
        if self.started.and_then(|start| at.checked_since(start)) >= Some(Duration::from_secs(30)) {
            self.status = HeightCalibrationStatus::ErrorTimeout;
            self.started = None;
        }
    }

    /// Accepts the lowest positional controller's snapshot at the source period.
    pub fn observe_controller(&mut self, at: MonoTime, sample: HeightObservation) {
        use HeightCalibrationStatus::*;
        self.advance(at);
        if !matches!(self.status, RecordingFloor | WaitingForControllerPitch) {
            return;
        }
        if self.last_controller_sample.is_some_and(|prev| {
            at.checked_since(prev)
                .is_none_or(|dt| dt < Self::SAMPLE_INTERVAL)
        }) {
            return;
        }
        self.last_controller_sample = Some(at);
        let y = sample.position.0[1];
        if y > 0.10 {
            self.floor = Option::None;
            self.stability = Stability::default();
            return;
        }
        let forward = sample.rotation.rotate_vector(Vector::Z.scale(-1.0));
        if -forward.0[1] < 0.5 {
            self.floor = Option::None;
            self.status = WaitingForControllerPitch;
            self.stability = Stability::default();
            return;
        }
        let settled = self.stability.update(at, sample.position, 0.005);
        if self.stability.since.is_none() {
            self.floor = Option::None;
            return;
        }
        if settled >= Duration::from_millis(300) {
            self.floor = Some(self.stability.filtered.map_or(y, |point| point.0[1]));
            self.status = WaitingForRise;
            self.stability = Stability::default();
        }
    }

    /// Accepts the positional headset's snapshot at the source period.
    pub fn observe_head(&mut self, at: MonoTime, sample: HeightObservation) {
        use HeightCalibrationStatus::*;
        self.advance(at);
        if !matches!(
            self.status,
            WaitingForRise | WaitingForForwardLook | RecordingHeight
        ) {
            return;
        }
        if self.last_head_sample.is_some_and(|prev| {
            at.checked_since(prev)
                .is_none_or(|dt| dt < Self::SAMPLE_INTERVAL)
        }) {
            return;
        }
        self.last_head_sample = Some(at);
        let Some(floor) = self.floor else { return };
        let height = sample.position.0[1] - floor;
        self.height = height;
        if height <= 1.18 {
            self.status = WaitingForRise;
            self.stability = Stability::default();
        } else if sample.rotation.rotate_vector(Vector::Y).0[1] < 0.965_925_8 {
            self.status = WaitingForForwardLook;
            self.stability = Stability::default();
        } else {
            self.status = RecordingHeight;
            if self.stability.update(at, sample.position, 0.003) >= Duration::from_millis(600) {
                self.status = if height < 1.3 {
                    ErrorTooSmall
                } else if height > 2.0 {
                    ErrorTooHigh
                } else {
                    Done
                };
                self.started = Option::None;
            }
        }
    }

    /// Current wizard instruction or terminal outcome.
    pub const fn status(&self) -> HeightCalibrationStatus {
        self.status
    }

    /// Live height relative to the measured floor, in metres.
    pub const fn height(&self) -> f32 {
        self.height
    }

    /// Height to persist only once the calibration reached `Done`.
    pub const fn result(&self) -> Option<Metres> {
        match self.status {
            HeightCalibrationStatus::Done => Some(Metres(self.height)),
            _ => None,
        }
    }

    /// Measured floor height to apply only once the calibration reached `Done`.
    pub const fn floor(&self) -> Option<Metres> {
        match (self.status, self.floor) {
            (HeightCalibrationStatus::Done, Some(floor)) => Some(Metres(floor)),
            _ => None,
        }
    }
}

/// Algorithm used by Step Mounting calibration.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum StepMountingAlgorithm {
    /// Pre-roll + velocity-domain 2D Procrustes alignment with adaptive second-step prompting.
    #[default]
    Enhanced,
    /// Upstream endpoint double-integrated displacement over a fixed >= 3 s recording window.
    Classic,
}

/// Step Mounting state as shown to the user.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum StepMountingStatus {
    #[default]
    None,
    WaitingForMovement,
    Recording,
    NeedMoreMovement,
    Processing,
    Done,
    ErrorNoData,
    ErrorThresholdExceeded,
    ErrorTimeout,
}

/// Calibrated world-space acceleration with its monotonic capture timestamp.
#[derive(Debug, Clone, Copy)]
pub struct AccelerationSample {
    pub at: MonoTime,
    pub acceleration: Vector<WorldSpace>,
}

/// Estimated heading alignment and fit of the measured stride.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StepMountingResult {
    pub heading_alignment: Rotation<WorldSpace, WorldSpace>,
    pub error_metres: f32,
    pub tracker_offset: Vector<WorldSpace>,
    pub acceleration_bias: Vector<WorldSpace>,
}

#[derive(Debug)]
struct Stride {
    first: MonoTime,
    last: MonoTime,
    velocity: Vector<WorldSpace>,
    offset: Vector<WorldSpace>,
}

impl Stride {
    fn new(at: MonoTime) -> Self {
        Self {
            first: at,
            last: at,
            velocity: Vector::ZERO,
            offset: Vector::ZERO,
        }
    }

    fn record(&mut self, sample: AccelerationSample) {
        let Some(dt) = sample.at.checked_since(self.last) else {
            return;
        };
        self.last = sample.at;
        let dt = dt.as_secs_f32();
        self.offset =
            self.offset + self.velocity.scale(dt) + sample.acceleration.scale(0.5 * dt * dt);
        self.velocity = self.velocity + sample.acceleration.scale(dt);
    }

    fn estimate(&self, head_offset: Vector<WorldSpace>) -> Option<StepMountingResult> {
        let duration = self.last.checked_since(self.first)?.as_secs_f32();
        if duration == 0.0 {
            return None;
        }
        // A constant acceleration bias contributes exactly b*T²/2 to the displacement.
        // Removing it this way gives the same result as integrating a second time.
        let acceleration_bias = self.velocity.scale(duration.recip());
        let tracker_offset = self.offset - acceleration_bias.scale(0.5 * duration * duration);
        let tracker = tracker_offset.project_xz();
        let head = head_offset.project_xz();
        let heading_alignment = if tracker == Vector::ZERO || head == Vector::ZERO {
            Rotation::IDENTITY
        } else {
            let angle = tracker.0[0].atan2(tracker.0[2]) - head.0[0].atan2(head.0[2]);
            Rotation::from_euler_yxz(0.0, angle, 0.0)
        };
        Some(StepMountingResult {
            heading_alignment,
            error_metres: (tracker.length() - head.length()).abs(),
            tracker_offset,
            acceleration_bias,
        })
    }
}

/// Estimates a heading correction assuming the tracker is stationary at the start and end.
/// Returns `None` unless the recording spans a nonzero time interval.
pub fn estimate_step_mounting(
    recording: &[AccelerationSample],
    head_offset: Vector<WorldSpace>,
) -> Option<StepMountingResult> {
    let (first, remaining) = recording.split_first()?;
    let mut stride = Stride::new(first.at);
    for &sample in remaining {
        stride.record(sample);
    }
    stride.estimate(head_offset)
}

#[derive(Debug)]
struct Movement {
    last: MonoTime,
    motion: f32,
    warmup_samples: f32,
    initialized: bool,
    coeff: [f32; 2],
    state0: Vector<WorldSpace>,
    state1: Vector<WorldSpace>,
    output: Vector<WorldSpace>,
}

impl Movement {
    fn new(at: MonoTime) -> Self {
        Self {
            last: at,
            motion: 0.0,
            warmup_samples: 0.0,
            initialized: false,
            coeff: [0.0; 2],
            state0: Vector::ZERO,
            state1: Vector::ZERO,
            output: Vector::ZERO,
        }
    }

    fn observe(&mut self, sample: AccelerationSample) {
        const TAU: f32 = 1.3;
        let dt = if self.warmup_samples == 0.0 {
            0.02
        } else {
            let Some(dt) = sample
                .at
                .checked_since(self.last)
                .filter(|dt| !dt.is_zero())
            else {
                return;
            };
            dt.as_secs_f32()
        };
        self.last = sample.at;
        let c = (dt / (std::f32::consts::SQRT_2 * TAU)).tan();
        let d = c * c + std::f32::consts::SQRT_2 * c + 1.0;
        let b = c * c / d;
        let a1 = 2.0 * (c * c - 1.0) / d;
        let a2 = (1.0 - std::f32::consts::SQRT_2 * c + c * c) / d;
        let input = sample.acceleration;
        if self.initialized {
            let [old_b, old_a1] = self.coeff;
            let out = self.state0 + self.output.scale(old_b - b) + input.scale(b);
            self.state0 = self.state1
                + self.output.scale(2.0 * (old_b - b) - old_a1 + a1)
                + input.scale(2.0 * b)
                - out.scale(a1);
            self.state1 = input.scale(b) - out.scale(a2);
            self.output = out;
        } else {
            self.warmup_samples += 1.0;
            self.state1 = self.state1 + input;
            self.output = self.state1.scale(self.warmup_samples.recip());
            if self.warmup_samples * dt >= TAU {
                self.state0 = self.output.scale(1.0 - b);
                self.state1 = self.output.scale(b - a2);
                self.initialized = true;
            }
        }
        self.coeff = [b, a1];
        self.motion = (input - self.output).length();
    }
}

const PRE_ROLL: Duration = Duration::from_millis(600);
const ACCEL_PRE_ROLL: Duration = Duration::from_millis(2_500);
const WAIT_TIMEOUT: Duration = Duration::from_secs(10);
const RECORD_TIMEOUT: Duration = Duration::from_secs(12);
const CLASSIC_RECORD_TIMEOUT: Duration = Duration::from_secs(8);
const CLASSIC_MIN_DURATION: Duration = Duration::from_secs(3);
const MIN_SEGMENT_DURATION: Duration = Duration::from_secs(1);
const REST_SETTLE_DURATION: Duration = Duration::from_millis(400);
const HEAD_VEL_HALF_WINDOW: Duration = Duration::from_millis(60);
const START_MOTION_THRESHOLD: f32 = 0.4;
const END_MOTION_THRESHOLD: f32 = 0.3;
const HEAD_TRIGGER_MIN_DISP_XZ_METRES: f32 = 0.08;
const HEAD_TRIGGER_MIN_SPEED_XZ_MPS: f32 = 0.14;
const HEAD_ACTIVE_SPEED_XZ_MPS: f32 = 0.12;
const HEAD_ACTIVE_WINDOW_PAD: Duration = Duration::from_millis(120);
const MIN_HEAD_PATH_METRES: f32 = 0.40;
const MIN_STEP_TRIGGER_HEAD_PATH_METRES: f32 = 0.18;
const MAX_SEGMENT_ERROR_METRES: f32 = 0.40;
const TORSO_MIN_CORRELATION: f32 = 0.72;
const ARM_SEG_MIN_CORRELATION: f32 = 0.60;
const ARM_SWING_MIN_HEAD_DISP_METRES: f32 = 0.30;
const ARM_SWING_MAX_ERROR_METRES: f32 = 0.18;
const ARM_SWING_MIN_LINEARITY: f32 = 0.85;
const ARM_SWING_MIN_CORRELATION: f32 = 0.30;
const ARM_SWING_MIN_ANGLE_COS: f32 = 0.94;
const TORSO_MIN_SCALE: f32 = 0.45;
const TORSO_MAX_SCALE: f32 = 1.85;
const ARM_MAX_SCALE: f32 = 2.35;
const LIMB_MAX_ERROR_METRES: f32 = 0.35;
const ENERGY_EPS: f32 = 1e-5;

#[derive(Debug, Clone, Copy)]
struct HeadSample {
    at: MonoTime,
    position: Point<WorldSpace>,
}

#[derive(Debug, Clone, Copy)]
struct AccumulatedBone {
    vel_cos: f32,
    vel_sin: f32,
    vel_head_energy: f32,
    vel_tracker_energy: f32,
    disp_cos: f32,
    disp_sin: f32,
    disp_head_len_sum: f32,
    disp_tracker_len_sum: f32,
    accepted_head_path_metres: f32,
    max_segment_error_metres: f32,
    max_error_ratio: f32,
    max_swing_error_ratio: f32,
    last_tracker_offset: Vector<WorldSpace>,
    last_acceleration_bias: Vector<WorldSpace>,
    segment_count: u32,
    collinear_swing_segments: u32,
    tpose_osc_segments: u32,
    rejected_segments: u32,
}

impl Default for AccumulatedBone {
    fn default() -> Self {
        Self {
            vel_cos: 0.0,
            vel_sin: 0.0,
            vel_head_energy: 0.0,
            vel_tracker_energy: 0.0,
            disp_cos: 0.0,
            disp_sin: 0.0,
            disp_head_len_sum: 0.0,
            disp_tracker_len_sum: 0.0,
            accepted_head_path_metres: 0.0,
            max_segment_error_metres: 0.0,
            max_error_ratio: 0.0,
            max_swing_error_ratio: 0.0,
            last_tracker_offset: Vector::ZERO,
            last_acceleration_bias: Vector::ZERO,
            segment_count: 0,
            collinear_swing_segments: 0,
            tpose_osc_segments: 0,
            rejected_segments: 0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SegmentAccumulation {
    Accumulated,
    NoData,
    TooSmallHeadMotion,
}

fn is_torso_bone(bone: Bone) -> bool {
    bone.region() == BoneRegion::Torso
}

fn is_arm_or_hand_bone(bone: Bone) -> bool {
    matches!(
        bone.region(),
        BoneRegion::LeftArm | BoneRegion::RightArm | BoneRegion::LeftHand | BoneRegion::RightHand
    )
}

fn uses_velocity_procrustes(bone: Bone) -> bool {
    is_torso_bone(bone) || is_arm_or_hand_bone(bone)
}

fn max_segment_error_for(bone: Bone, head_disp_len: f32) -> f32 {
    if uses_velocity_procrustes(bone) {
        MAX_SEGMENT_ERROR_METRES.max(0.50 * head_disp_len).min(0.95)
    } else {
        LIMB_MAX_ERROR_METRES.max(0.48 * head_disp_len).min(0.90)
    }
}

fn max_arm_swing_error_for(head_disp_len: f32) -> f32 {
    ARM_SWING_MAX_ERROR_METRES
        .max(0.30 * head_disp_len)
        .min(0.60)
}

fn trim_head_preroll(buf: &mut VecDeque<HeadSample>, now: MonoTime) {
    while let Some(front) = buf.front() {
        if now
            .checked_since(front.at)
            .is_some_and(|age| age > PRE_ROLL)
        {
            buf.pop_front();
        } else {
            break;
        }
    }
}

fn trim_accel_preroll(buf: &mut VecDeque<AccelerationSample>, now: MonoTime) {
    while let Some(front) = buf.front() {
        if now
            .checked_since(front.at)
            .is_some_and(|age| age > ACCEL_PRE_ROLL)
        {
            buf.pop_front();
        } else {
            break;
        }
    }
}

fn sample_head_at(samples: &[HeadSample], target: MonoTime) -> Option<Point<WorldSpace>> {
    let first = samples.first()?;
    let last = samples.last()?;
    if target <= first.at {
        return Some(first.position);
    }
    if target >= last.at {
        return Some(last.position);
    }
    let idx = samples.partition_point(|s| s.at < target);
    let hi = samples[idx];
    if hi.at == target || idx == 0 {
        return Some(hi.position);
    }
    let lo = samples[idx - 1];
    let span = hi.at.checked_since(lo.at)?.as_secs_f32();
    if span <= 0.0 {
        return Some(hi.position);
    }
    let t = target.checked_since(lo.at)?.as_secs_f32() / span;
    let delta = hi.position - lo.position;
    Some(lo.position + delta.scale(t))
}

fn head_velocity_xz(samples: &[HeadSample], at: MonoTime) -> Option<(f32, f32)> {
    let first = samples.first()?;
    let last = samples.last()?;
    let t0 =
        MonoTime::from_elapsed(at.as_duration().saturating_sub(HEAD_VEL_HALF_WINDOW)).max(first.at);
    let t1 = MonoTime::from_elapsed(at.as_duration() + HEAD_VEL_HALF_WINDOW).min(last.at);
    let span = t1.checked_since(t0)?.as_secs_f32();
    if span <= 1e-4 {
        return None;
    }
    let p0 = sample_head_at(samples, t0)?;
    let p1 = sample_head_at(samples, t1)?;
    let delta = (p1 - p0).project_xz();
    Some((delta.0[0] / span, delta.0[2] / span))
}

fn segment_head_path_xz(samples: &[HeadSample]) -> f32 {
    let Some(first) = samples.first() else {
        return 0.0;
    };
    let Some(last) = samples.last() else {
        return 0.0;
    };
    if samples.len() < 6 {
        return (last.position - first.position).project_xz().length();
    }
    // Sample every 120 ms to measure real horizontal travel without optical jitter inflation.
    let step = Duration::from_millis(120);
    let mut path = 0.0_f32;
    let mut prev_t = first.at;
    let mut prev_p = first.position;
    loop {
        let next_t = MonoTime::from_elapsed(prev_t.as_duration() + step).min(last.at);
        if let Some(next_p) = sample_head_at(samples, next_t) {
            path += (next_p - prev_p).project_xz().length();
            prev_p = next_p;
        }
        if next_t >= last.at {
            break;
        }
        prev_t = next_t;
    }
    path
}

fn sample_head_deque_at(
    samples: &VecDeque<HeadSample>,
    target: MonoTime,
) -> Option<Point<WorldSpace>> {
    let first = samples.front()?;
    let last = samples.back()?;
    if target <= first.at {
        return Some(first.position);
    }
    if target >= last.at {
        return Some(last.position);
    }
    let idx = samples.partition_point(|s| s.at < target);
    let hi = samples[idx];
    if hi.at == target || idx == 0 {
        return Some(hi.position);
    }
    let lo = samples[idx - 1];
    let span = hi.at.checked_since(lo.at)?.as_secs_f32();
    if span <= 0.0 {
        return Some(hi.position);
    }
    let t = target.checked_since(lo.at)?.as_secs_f32() / span;
    let delta = hi.position - lo.position;
    Some(lo.position + delta.scale(t))
}

fn head_preroll_has_horizontal_motion(preroll: &VecDeque<HeadSample>) -> bool {
    if preroll.is_empty() {
        return true;
    }
    if preroll.len() < 4 {
        return false;
    }
    let (Some(first), Some(last)) = (preroll.front(), preroll.back()) else {
        return false;
    };
    // Guard against burst-coalesced IPC frames stamped within < 40 ms right after clicking Start.
    if last
        .at
        .checked_since(first.at)
        .is_none_or(|span| span < Duration::from_millis(40))
    {
        return false;
    }
    let anchor_pos = first.position;
    let disp_ok = (last.position - anchor_pos).project_xz().length()
        >= HEAD_TRIGGER_MIN_DISP_XZ_METRES
        || preroll.iter().any(|s| {
            (s.position - anchor_pos).project_xz().length() >= HEAD_TRIGGER_MIN_DISP_XZ_METRES
        });
    if !disp_ok {
        return false;
    }
    // Evaluate trailing horizontal speed directly across the time-windowed preroll deque without
    // heap allocations or fixed-sample truncation (immune to 500 Hz / burst-coalesced IPC reads).
    let trailing_window = HEAD_VEL_HALF_WINDOW.saturating_mul(2);
    let t0 =
        MonoTime::from_elapsed(last.at.as_duration().saturating_sub(trailing_window)).max(first.at);
    let Some(span_dur) = last.at.checked_since(t0) else {
        return false;
    };
    if span_dur < Duration::from_millis(35) {
        return false;
    }
    let span = span_dur.as_secs_f32();
    let (Some(p0), Some(p1)) = (
        sample_head_deque_at(preroll, t0),
        sample_head_deque_at(preroll, last.at),
    ) else {
        return false;
    };
    let delta = (p1 - p0).project_xz();
    (delta.0[0] / span).hypot(delta.0[2] / span) >= HEAD_TRIGGER_MIN_SPEED_XZ_MPS
}

/// Finds the pre-walk onset timestamp so pre-step arm-raise tails and isolated head blips
/// followed by a rest valley inside the pre-roll are trimmed while preserving the full
/// rest-settled end of the stride (`v_end == 0`) for trailing legs and feet.
fn active_head_walk_onset(samples: &[HeadSample]) -> Option<MonoTime> {
    const REST_VALLEY_SPEED_MPS: f32 = 0.06;
    const REST_VALLEY_MIN_GAP: Duration = Duration::from_millis(100);
    const MICRO_BOUT_MAX_DISP_METRES: f32 = 0.15;

    if samples.len() < 6 {
        return None;
    }
    let mut active_idx: Option<usize> = None;
    let mut last_active_idx: usize = 0;
    let mut rest_floor_at = samples.first()?.at;
    let mut chosen_onset: Option<(MonoTime, MonoTime)> = None;
    let mut fallback_onset: Option<(MonoTime, MonoTime, f32)> = None;

    for (idx, hs) in samples.iter().enumerate() {
        let speed = head_velocity_xz(samples, hs.at).map_or(0.0, |(vx, vz)| vx.hypot(vz));
        if speed >= HEAD_ACTIVE_SPEED_XZ_MPS {
            if active_idx.is_none() {
                active_idx = Some(idx);
            }
            last_active_idx = idx;
        } else if let Some(start_i) = active_idx
            && speed < REST_VALLEY_SPEED_MPS
            && hs
                .at
                .checked_since(samples[last_active_idx].at)
                .is_some_and(|gap| gap >= REST_VALLEY_MIN_GAP)
        {
            let bout_disp = (samples[last_active_idx].position - samples[start_i].position)
                .project_xz()
                .length();
            let bout_start = samples[start_i].at;
            if bout_disp >= MICRO_BOUT_MAX_DISP_METRES && chosen_onset.is_none() {
                chosen_onset = Some((bout_start, rest_floor_at));
            }
            if fallback_onset.is_none_or(|(_, _, best)| bout_disp > best) {
                fallback_onset = Some((bout_start, rest_floor_at, bout_disp));
            }
            active_idx = None;
            rest_floor_at = hs.at;
        }
    }

    if let Some(start_i) = active_idx {
        let bout_disp = (samples[last_active_idx].position - samples[start_i].position)
            .project_xz()
            .length();
        let bout_start = samples[start_i].at;
        if bout_disp >= MICRO_BOUT_MAX_DISP_METRES && chosen_onset.is_none() {
            chosen_onset = Some((bout_start, rest_floor_at));
        }
        if fallback_onset.is_none_or(|(_, _, best)| bout_disp > best) {
            fallback_onset = Some((bout_start, rest_floor_at, bout_disp));
        }
    }

    let (first_active, floor_at) =
        chosen_onset.or_else(|| fallback_onset.map(|(a, f, _)| (a, f)))?;
    let win_start = MonoTime::from_elapsed(
        first_active
            .as_duration()
            .saturating_sub(HEAD_ACTIVE_WINDOW_PAD),
    )
    .max(floor_at)
    .max(samples.first()?.at);
    (win_start < samples.last()?.at).then_some(win_start)
}

/// Sans-I/O Step Mounting session with fixed per-bone storage.
#[derive(Debug)]
pub struct StepMounting {
    algorithm: StepMountingAlgorithm,
    status: StepMountingStatus,
    phase_started: MonoTime,
    recording_started: Option<MonoTime>,
    segment_started: Option<MonoTime>,
    rest_since: Option<MonoTime>,
    movement: [Option<Movement>; BONE_COUNT],
    head_preroll: VecDeque<HeadSample>,
    accel_preroll: [VecDeque<AccelerationSample>; BONE_COUNT],
    head_samples: Vec<HeadSample>,
    tracker_samples: [Vec<AccelerationSample>; BONE_COUNT],
    accumulated: [AccumulatedBone; BONE_COUNT],
    total_head_path_metres: f32,
    selected_trackers: Option<[Option<u64>; BONE_COUNT]>,
    results: [Option<StepMountingResult>; BONE_COUNT],
}

impl Default for StepMounting {
    fn default() -> Self {
        Self {
            algorithm: StepMountingAlgorithm::Enhanced,
            status: StepMountingStatus::None,
            phase_started: MonoTime::ZERO,
            recording_started: None,
            segment_started: None,
            rest_since: None,
            movement: std::array::from_fn(|_| None),
            head_preroll: VecDeque::new(),
            accel_preroll: std::array::from_fn(|_| VecDeque::new()),
            head_samples: Vec::new(),
            tracker_samples: std::array::from_fn(|_| Vec::new()),
            accumulated: [AccumulatedBone::default(); BONE_COUNT],
            total_head_path_metres: 0.0,
            selected_trackers: None,
            results: [None; BONE_COUNT],
        }
    }
}

impl StepMounting {
    /// Starts a new session with the default enhanced algorithm.
    pub fn start(&mut self, at: MonoTime) {
        self.start_with_algorithm(at, StepMountingAlgorithm::Enhanced);
    }

    /// Starts a new session with the requested algorithm and waits for movement.
    pub fn start_with_algorithm(&mut self, at: MonoTime, algorithm: StepMountingAlgorithm) {
        *self = Self {
            algorithm,
            status: StepMountingStatus::WaitingForMovement,
            phase_started: at,
            ..Self::default()
        };
    }

    /// Starts a new session bound to the tracker identities selected at calibration start.
    pub fn start_with_trackers(
        &mut self,
        at: MonoTime,
        algorithm: StepMountingAlgorithm,
        selected: impl IntoIterator<Item = (Bone, u64)>,
    ) {
        self.start_with_algorithm(at, algorithm);
        let mut slots = [None; BONE_COUNT];
        for (bone, tracker_id) in selected {
            slots[bone.index()] = Some(tracker_id);
        }
        self.selected_trackers = Some(slots);
    }

    /// Returns whether this session is bound to tracker identities captured at start.
    #[must_use]
    pub const fn has_selected_trackers(&self) -> bool {
        self.selected_trackers.is_some()
    }

    /// Accepts acceleration for a tracker selected at calibration start, even if reassigned.
    pub fn observe_tracker_acceleration(&mut self, tracker_id: u64, sample: AccelerationSample) {
        let Some(slots) = self.selected_trackers else {
            return;
        };
        if let Some(index) = slots.iter().position(|&slot| slot == Some(tracker_id)) {
            self.observe_acceleration(Bone::ALL[index], sample);
        }
    }

    /// Discards the session and any results.
    pub fn cancel(&mut self) {
        *self = Self::default();
    }

    /// Records timestamped headset position for pre-roll and active step segments.
    pub fn observe_head(&mut self, at: MonoTime, position: Point<WorldSpace>) {
        let sample = HeadSample { at, position };
        match self.status {
            StepMountingStatus::WaitingForMovement | StepMountingStatus::NeedMoreMovement => {
                if let Some(back) = self.head_preroll.back_mut() {
                    if at < back.at {
                        return;
                    }
                    if at == back.at {
                        back.position = position;
                        return;
                    }
                }
                self.head_preroll.push_back(sample);
                trim_head_preroll(&mut self.head_preroll, at);
            }
            StepMountingStatus::Recording => {
                if let Some(last) = self.head_samples.last_mut() {
                    if at < last.at {
                        return;
                    }
                    if at == last.at {
                        last.position = position;
                        return;
                    }
                }
                self.head_samples.push(sample);
            }
            _ => {}
        }
    }

    /// Accepts an assigned, active, non-positional tracker's acceleration.
    pub fn observe_acceleration(&mut self, bone: Bone, sample: AccelerationSample) {
        let index = bone.index();
        if matches!(
            self.status,
            StepMountingStatus::WaitingForMovement
                | StepMountingStatus::Recording
                | StepMountingStatus::NeedMoreMovement
        ) {
            self.movement[index]
                .get_or_insert_with(|| Movement::new(sample.at))
                .observe(sample);
            match self.status {
                StepMountingStatus::WaitingForMovement | StepMountingStatus::NeedMoreMovement => {
                    self.accel_preroll[index].push_back(sample);
                    trim_accel_preroll(&mut self.accel_preroll[index], sample.at);
                }
                StepMountingStatus::Recording => {
                    self.tracker_samples[index].push(sample);
                }
                _ => {}
            }
            self.advance(sample.at);
            if self.algorithm == StepMountingAlgorithm::Classic
                && self.status == StepMountingStatus::Recording
                && self.tracker_samples[index].is_empty()
            {
                self.tracker_samples[index].push(sample);
            }
        }
    }

    fn begin_segment(&mut self, at: MonoTime) {
        self.status = StepMountingStatus::Recording;
        self.phase_started = at;
        self.recording_started.get_or_insert(at);
        self.segment_started = Some(at);
        self.rest_since = None;

        self.head_samples.clear();
        if self.algorithm == StepMountingAlgorithm::Enhanced {
            self.head_samples.extend(self.head_preroll.drain(..));
        } else {
            self.head_preroll.clear();
        }
        for (dst, src) in self
            .tracker_samples
            .iter_mut()
            .zip(self.accel_preroll.iter_mut())
        {
            dst.clear();
            if self.algorithm == StepMountingAlgorithm::Enhanced {
                dst.extend(src.drain(..));
            } else {
                src.clear();
            }
        }
    }

    /// Advances the current phase and evaluates the fit once a step settles.
    pub fn advance(&mut self, at: MonoTime) {
        use StepMountingStatus::*;
        match self.status {
            WaitingForMovement => {
                let elapsed = at.checked_since(self.phase_started).unwrap_or_default();
                let total_elapsed = self
                    .recording_started
                    .and_then(|start| at.checked_since(start))
                    .unwrap_or_default();
                if elapsed >= WAIT_TIMEOUT || total_elapsed >= RECORD_TIMEOUT {
                    self.status = ErrorTimeout;
                } else if self.should_begin_segment() {
                    self.begin_segment(at);
                }
            }
            NeedMoreMovement => {
                let total_elapsed = self
                    .recording_started
                    .and_then(|start| at.checked_since(start))
                    .unwrap_or_default();
                if total_elapsed >= RECORD_TIMEOUT {
                    self.finalize_on_timeout();
                } else if self.should_begin_segment() {
                    self.begin_segment(at);
                }
            }
            Recording => {
                if self.algorithm == StepMountingAlgorithm::Classic {
                    let elapsed = at.checked_since(self.phase_started).unwrap_or_default();
                    if elapsed >= CLASSIC_RECORD_TIMEOUT {
                        self.status = ErrorTimeout;
                    } else if elapsed >= CLASSIC_MIN_DURATION
                        && self.motion() < END_MOTION_THRESHOLD
                    {
                        self.status = Processing;
                        self.finish_classic();
                    }
                    return;
                }
                let total_elapsed = self
                    .recording_started
                    .and_then(|start| at.checked_since(start))
                    .unwrap_or_default();
                let seg_elapsed = self
                    .segment_started
                    .and_then(|start| at.checked_since(start))
                    .unwrap_or_default();

                if self.motion() < END_MOTION_THRESHOLD {
                    self.rest_since.get_or_insert(at);
                } else {
                    self.rest_since = Option::None;
                }

                let settled = seg_elapsed >= MIN_SEGMENT_DURATION
                    && self
                        .rest_since
                        .and_then(|rest| at.checked_since(rest))
                        .is_some_and(|dur| dur >= REST_SETTLE_DURATION);

                if settled {
                    self.status = Processing;
                    self.evaluate_segment(false);
                } else if total_elapsed >= RECORD_TIMEOUT {
                    self.finalize_on_timeout();
                }
            }
            Processing => {
                if self.algorithm == StepMountingAlgorithm::Classic {
                    self.finish_classic();
                } else {
                    self.evaluate_segment(false);
                }
            }
            _ => {}
        }
    }

    fn should_begin_segment(&self) -> bool {
        if self.motion() < START_MOTION_THRESHOLD {
            return false;
        }
        if self.algorithm == StepMountingAlgorithm::Enhanced {
            return head_preroll_has_horizontal_motion(&self.head_preroll);
        }
        true
    }

    fn motion(&self) -> f32 {
        self.movement
            .iter()
            .flatten()
            .map(|m| m.motion)
            .fold(0.0, f32::max)
    }

    fn accumulate_active_segment(&mut self) -> SegmentAccumulation {
        let (Some(first_head), Some(last_head)) =
            (self.head_samples.first(), self.head_samples.last())
        else {
            return SegmentAccumulation::NoData;
        };
        let dense_head = self.head_samples.len() >= 6;
        let walk_start = if dense_head {
            active_head_walk_onset(&self.head_samples)
        } else {
            None
        };
        let (head_disp_xz, head_disp_len, head_path_slice) = if let Some(w0) = walk_start
            && let Some(p0) = sample_head_at(&self.head_samples, w0)
        {
            let d = (last_head.position - p0).project_xz();
            let lo = self
                .head_samples
                .partition_point(|s| s.at < w0)
                .saturating_sub(1);
            (d, d.length(), &self.head_samples[lo..])
        } else {
            let head_disp = last_head.position - first_head.position;
            let d = head_disp.project_xz();
            (d, d.length(), self.head_samples.as_slice())
        };
        let seg_head_path = segment_head_path_xz(head_path_slice);
        if seg_head_path < MIN_STEP_TRIGGER_HEAD_PATH_METRES
            || head_disp_len < MIN_STEP_TRIGGER_HEAD_PATH_METRES
        {
            return SegmentAccumulation::TooSmallHeadMotion;
        }
        self.total_head_path_metres += seg_head_path;

        let mut any_bone = false;
        for (index, all_samples) in self.tracker_samples.iter().enumerate() {
            let Some(bone) = Bone::ALL.get(index).copied() else {
                continue;
            };
            let trim_anchor = walk_start.unwrap_or(first_head.at);
            let lo_idx = {
                let lo = all_samples.partition_point(|s| s.at < trim_anchor);
                if all_samples.len().saturating_sub(lo) >= 4 {
                    lo
                } else {
                    0
                }
            };
            let trimmed_samples = &all_samples[lo_idx..];
            let (Some(trim_first), Some(last)) = (trimmed_samples.first(), trimmed_samples.last())
            else {
                continue;
            };
            let Some(trim_dur) = last
                .at
                .checked_since(trim_first.at)
                .map(|d| d.as_secs_f32())
            else {
                continue;
            };
            if trim_dur <= 0.0 {
                continue;
            }

            let start_is_at_rest = all_samples.first().is_some_and(|buf_first| {
                let tail_ref = trimmed_samples[trimmed_samples.len() - 1].acceleration;
                let start_quiet_hi = MonoTime::from_elapsed(
                    buf_first
                        .at
                        .as_duration()
                        .saturating_add(Duration::from_millis(100)),
                );
                all_samples
                    .iter()
                    .take_while(|s| s.at <= start_quiet_hi)
                    .all(|s| (s.acceleration - tail_ref).length() <= 0.35)
            });

            // Detect whether an arm/hand tracker was mid-lift across the trimmed walk boundary `w0`
            // within a segment whose pre-roll itself began at rest (`v(t_0) == 0`). Integrate from
            // the true rest start up to `w0` so smooth `>= 1.6 s` raises and inflection-point walk
            // onsets (`a(w0) == 0` at peak `v(w0)`) cannot slice mid-lift and alias `-v(w0) / D`
            // into a fake constant bias that masks vertical excursion.
            let mid_motion_at_cut = if is_arm_or_hand_bone(bone) && lo_idx > 0 && start_is_at_rest {
                if let Some(buf_first) = all_samples.first()
                    && let Some(full_dur) =
                        last.at.checked_since(buf_first.at).map(|d| d.as_secs_f32())
                    && full_dur > 0.0
                {
                    let mut raw_all = Vector::ZERO;
                    let mut prev_t = buf_first.at;
                    for s in all_samples.iter().skip(1) {
                        let Some(dt) = s.at.checked_since(prev_t).map(|d| d.as_secs_f32()) else {
                            continue;
                        };
                        prev_t = s.at;
                        raw_all = raw_all + s.acceleration.scale(dt);
                    }
                    let bias_all = raw_all.scale(full_dur.recip());
                    let cut_at = trim_first.at;
                    let mut v_cut = Vector::ZERO;
                    let mut prev_t = buf_first.at;
                    for s in all_samples.iter().skip(1) {
                        if s.at > cut_at {
                            break;
                        }
                        let Some(dt) = s.at.checked_since(prev_t).map(|d| d.as_secs_f32()) else {
                            continue;
                        };
                        prev_t = s.at;
                        v_cut = v_cut + (s.acceleration - bias_all).scale(dt);
                    }
                    v_cut.length() > 0.08 || v_cut.0[1].abs() > 0.05
                } else {
                    false
                }
            } else {
                false
            };

            let samples: &[AccelerationSample] = if mid_motion_at_cut {
                all_samples.as_slice()
            } else {
                trimmed_samples
            };
            let Some(first) = samples.first() else {
                continue;
            };
            let Some(duration) = last.at.checked_since(first.at).map(|d| d.as_secs_f32()) else {
                continue;
            };
            if duration <= 0.0 {
                continue;
            }

            // Pass 1: integrate raw acceleration to estimate constant bias via zero-velocity end.
            let mut raw_vel = Vector::ZERO;
            let mut prev_t = first.at;
            for sample in samples.iter().skip(1) {
                let Some(dt) = sample.at.checked_since(prev_t).map(|d| d.as_secs_f32()) else {
                    continue;
                };
                prev_t = sample.at;
                raw_vel = raw_vel + sample.acceleration.scale(dt);
            }
            let bias = raw_vel.scale(duration.recip());

            // When an arm/hand tracker enters T-pose via an upward 90° lift overlapping the stride,
            // advance the arm's horizontal correlation window past the vertical lift once `|v_y| <= 0.25 m/s`
            // ONLY if >= 0.30 m of clean forward head displacement remains afterward; otherwise
            // reject the unseparated lift segment (`NeedMoreMovement`) so synchronous lateral arm
            // abduction cannot bias mounting orientation by `arctan(d_lat / d_walk)`.
            let samples_start_at_rest = mid_motion_at_cut
                || start_is_at_rest
                || (lo_idx > 0 && {
                    let cut_at = trim_first.at;
                    let tail_ref = trimmed_samples[trimmed_samples.len() - 1].acceleration;
                    let win_lo = MonoTime::from_elapsed(
                        cut_at
                            .as_duration()
                            .saturating_sub(Duration::from_millis(100)),
                    );
                    let mut count = 0usize;
                    all_samples
                        .iter()
                        .filter(|s| s.at >= win_lo && s.at <= cut_at)
                        .all(|s| {
                            count += 1;
                            (s.acceleration - tail_ref).length() <= 0.35
                        })
                        && count >= 2
                });
            let mut eval_start = trim_first.at;
            let mut unseparated_vertical_lift = false;
            if is_arm_or_hand_bone(bone) && samples_start_at_rest {
                let head_y0 = sample_head_at(&self.head_samples, first.at)
                    .unwrap_or(first_head.position)
                    .0[1];
                let mut v_scan = Vector::ZERO;
                let mut y_scan = 0.0_f32;
                let mut max_abs_vy = 0.0_f32;
                let mut min_rel_y = 0.0_f32;
                let mut max_rel_y = 0.0_f32;
                let mut min_rel_y_trim = 0.0_f32;
                let mut max_rel_y_trim = 0.0_f32;
                let mut have_trim_y = false;
                let mut rel_traj: Vec<(MonoTime, f32, f32)> = Vec::with_capacity(samples.len());
                rel_traj.push((first.at, 0.0, 0.0));
                let mut prev_scan = first.at;
                for sample in samples.iter().skip(1) {
                    let Some(dt) = sample.at.checked_since(prev_scan).map(|d| d.as_secs_f32())
                    else {
                        continue;
                    };
                    prev_scan = sample.at;
                    if dt <= 0.0 {
                        continue;
                    }
                    let ay = sample.acceleration.0[1] - bias.0[1];
                    y_scan += v_scan.0[1] * dt + 0.5 * ay * dt * dt;
                    v_scan = v_scan + (sample.acceleration - bias).scale(dt);
                    max_abs_vy = max_abs_vy.max(v_scan.0[1].abs());
                    let head_dy = sample_head_at(&self.head_samples, sample.at)
                        .unwrap_or(last_head.position)
                        .0[1]
                        - head_y0;
                    let rel_y = y_scan - head_dy;
                    min_rel_y = min_rel_y.min(rel_y);
                    max_rel_y = max_rel_y.max(rel_y);
                    if sample.at >= trim_first.at {
                        if !have_trim_y {
                            min_rel_y_trim = rel_y;
                            max_rel_y_trim = rel_y;
                            have_trim_y = true;
                        } else {
                            min_rel_y_trim = min_rel_y_trim.min(rel_y);
                            max_rel_y_trim = max_rel_y_trim.max(rel_y);
                        }
                    }
                    rel_traj.push((sample.at, rel_y, v_scan.0[1]));
                }
                let full_excursion = max_rel_y - min_rel_y;
                let trim_excursion = if have_trim_y {
                    max_rel_y_trim - min_rel_y_trim
                } else {
                    0.0
                };
                let lift_overlaps_window = max_abs_vy > 0.35
                    || trim_excursion > 0.25
                    || (mid_motion_at_cut && full_excursion > 0.25 && trim_excursion > 0.10);
                if lift_overlaps_window {
                    let rel_y_end = rel_traj.last().map_or(0.0, |&(_, ry, _)| ry);
                    // A vertical arm lift is only genuinely settled once the arm remains within
                    // 2.5 cm of its final T-pose height (relative to Head, cancelling common-mode
                    // gait bounce) with `|v_y| <= 0.15 m/s`, and at least `MIN_HEAD_PATH_METRES`
                    // (`0.40 m`) of clean forward head travel still follows.
                    let last_unsettled_idx = rel_traj
                        .iter()
                        .rposition(|&(_, ry, _)| (ry - rel_y_end).abs() > 0.025);
                    let search_from = last_unsettled_idx.map_or(0, |i| i + 1);
                    let settled_after_lift = rel_traj[search_from..]
                        .iter()
                        .find(|&&(t, _, vy)| t >= trim_first.at && vy.abs() <= 0.15)
                        .map(|&(t, _, _)| t);
                    if let Some(cand_at) = settled_after_lift
                        && let Some(p_cand) = sample_head_at(&self.head_samples, cand_at)
                        && (last_head.position - p_cand).project_xz().length()
                            >= MIN_HEAD_PATH_METRES
                    {
                        eval_start = cand_at;
                    } else {
                        unseparated_vertical_lift = true;
                    }
                }
            }
            if unseparated_vertical_lift {
                self.accumulated[index].rejected_segments += 1;
                any_bone = true;
                continue;
            }

            let eval_head_pos = (eval_start > trim_first.at)
                .then(|| sample_head_at(&self.head_samples, eval_start))
                .flatten();
            let (bone_head_disp_xz, bone_head_disp_len, eval_head_dy) =
                if let Some(p_eval) = eval_head_pos {
                    let d = (last_head.position - p_eval).project_xz();
                    (d, d.length(), last_head.position.0[1] - p_eval.0[1])
                } else {
                    (
                        head_disp_xz,
                        head_disp_len,
                        last_head.position.0[1] - first_head.position.0[1],
                    )
                };

            // Pass 2: integrate unbiased acceleration for velocity trajectory and displacement.
            let mut vel = Vector::ZERO;
            let mut offset = Vector::ZERO;
            let mut offset_at_eval: Option<Vector<WorldSpace>> =
                (first.at >= eval_start).then_some(Vector::ZERO);
            let mut prev_t = first.at;
            let mut seg_vel_cos = 0.0_f32;
            let mut seg_vel_sin = 0.0_f32;
            let mut seg_vel_head_energy = 0.0_f32;
            let mut seg_vel_tracker_energy = 0.0_f32;
            let mut seg_gxx = 0.0_f32;
            let mut seg_gzz = 0.0_f32;
            let mut seg_gxz = 0.0_f32;
            for sample in samples.iter().skip(1) {
                let Some(dt) = sample.at.checked_since(prev_t).map(|d| d.as_secs_f32()) else {
                    continue;
                };
                prev_t = sample.at;
                if dt <= 0.0 {
                    continue;
                }
                let a = sample.acceleration - bias;
                let v_mid = vel + a.scale(0.5 * dt);
                offset = offset + vel.scale(dt) + a.scale(0.5 * dt * dt);
                vel = vel + a.scale(dt);
                if offset_at_eval.is_none() && sample.at >= eval_start {
                    offset_at_eval = Some(offset);
                }

                if sample.at >= eval_start
                    && dense_head
                    && let Some((vh_x, vh_z)) = head_velocity_xz(&self.head_samples, sample.at)
                {
                    let vt_x = v_mid.0[0];
                    let vt_z = v_mid.0[2];
                    seg_vel_cos += dt * (vh_x * vt_x + vh_z * vt_z);
                    seg_vel_sin += dt * (vh_z * vt_x - vh_x * vt_z);
                    seg_vel_head_energy += dt * (vh_x * vh_x + vh_z * vh_z);
                    seg_vel_tracker_energy += dt * (vt_x * vt_x + vt_z * vt_z);
                    seg_gxx += dt * vt_x * vt_x;
                    seg_gzz += dt * vt_z * vt_z;
                    seg_gxz += dt * vt_x * vt_z;
                }
            }

            let eval_offset = offset - offset_at_eval.unwrap_or(Vector::ZERO);
            if is_arm_or_hand_bone(bone) && (eval_offset.0[1] - eval_head_dy).abs() > 0.22 {
                let acc = &mut self.accumulated[index];
                acc.rejected_segments += 1;
                acc.last_tracker_offset = eval_offset;
                acc.last_acceleration_bias = bias;
                any_bone = true;
                continue;
            }
            let tracker_xz = eval_offset.project_xz();
            let tracker_disp_len = tracker_xz.length();
            let seg_error = (tracker_disp_len - bone_head_disp_len).abs();
            let seg_disp_cos =
                bone_head_disp_xz.0[0] * tracker_xz.0[0] + bone_head_disp_xz.0[2] * tracker_xz.0[2];
            let seg_disp_sin =
                bone_head_disp_xz.0[2] * tracker_xz.0[0] - bone_head_disp_xz.0[0] * tracker_xz.0[2];

            let acc = &mut self.accumulated[index];
            let max_seg_err = max_segment_error_for(bone, bone_head_disp_len);
            let max_swing_err = max_arm_swing_error_for(bone_head_disp_len);
            let mut used_collinear_swing = false;
            let mut used_tpose_osc = false;
            if is_arm_or_hand_bone(bone)
                && dense_head
                && seg_vel_head_energy > ENERGY_EPS
                && seg_vel_tracker_energy > ENERGY_EPS
            {
                let seg_rho = seg_vel_cos.hypot(seg_vel_sin)
                    / (seg_vel_head_energy * seg_vel_tracker_energy).sqrt();
                let seg_scale = (seg_vel_tracker_energy / seg_vel_head_energy).sqrt();
                let steady_ok = seg_rho >= ARM_SEG_MIN_CORRELATION
                    && (TORSO_MIN_SCALE..=ARM_MAX_SCALE).contains(&seg_scale)
                    && seg_error < max_seg_err;
                let trace = seg_gxx + seg_gzz;
                let linearity = if trace > ENERGY_EPS {
                    0.5 * (trace + (seg_gxx - seg_gzz).hypot(2.0 * seg_gxz)) / trace
                } else {
                    0.0
                };
                let vel_norm = seg_vel_cos.hypot(seg_vel_sin);
                let disp_norm = seg_disp_cos.hypot(seg_disp_sin);
                let angle_cos = if vel_norm > ENERGY_EPS && disp_norm > ENERGY_EPS {
                    (seg_vel_cos * seg_disp_cos + seg_vel_sin * seg_disp_sin)
                        / (vel_norm * disp_norm)
                } else {
                    0.0
                };
                let collinear_swing_ok = bone_head_disp_len >= ARM_SWING_MIN_HEAD_DISP_METRES
                    && seg_error <= max_swing_err
                    && linearity >= ARM_SWING_MIN_LINEARITY
                    && seg_rho >= ARM_SWING_MIN_CORRELATION
                    && angle_cos >= ARM_SWING_MIN_ANGLE_COS;
                let disp_ratio = if bone_head_disp_len > 1e-3 {
                    tracker_disp_len / bone_head_disp_len
                } else {
                    0.0
                };
                // Cautious VR T-pose walks (~0.28..0.40 m/s with 0.60 m outstretched arms, thorax
                // gait counter-rotation, and minor lateral abduction wobble) can yield `seg_rho`
                // in 0.45..0.60 with IMU scale drift > 0.18 m; require principal-axis linearity
                // (`>= 0.82`) so orthogonal L-shaped arm waves cannot bias the heading angle.
                let tpose_osc_ok = bone_head_disp_len >= ARM_SWING_MIN_HEAD_DISP_METRES
                    && linearity >= 0.82
                    && seg_rho >= 0.45
                    && (0.62..=ARM_MAX_SCALE).contains(&seg_scale)
                    && (0.62..=1.45).contains(&disp_ratio)
                    && angle_cos >= ARM_SWING_MIN_ANGLE_COS
                    && seg_error < max_seg_err;
                if !(steady_ok || collinear_swing_ok || tpose_osc_ok) {
                    acc.rejected_segments += 1;
                    acc.last_tracker_offset = eval_offset;
                    acc.last_acceleration_bias = bias;
                    any_bone = true;
                    continue;
                }
                used_collinear_swing = collinear_swing_ok;
                used_tpose_osc = !steady_ok && !collinear_swing_ok && tpose_osc_ok;
            } else if seg_error >= max_seg_err
                || (!uses_velocity_procrustes(bone)
                    && dense_head
                    && bone_head_disp_len >= MIN_HEAD_PATH_METRES
                    && tracker_disp_len < 0.35 * bone_head_disp_len)
            {
                // Reject outlier segments per bone rather than latching `max_segment_error_metres`
                // across subsequent clean steps in `NeedMoreMovement`.
                acc.rejected_segments += 1;
                acc.last_tracker_offset = eval_offset;
                acc.last_acceleration_bias = bias;
                any_bone = true;
                continue;
            }

            acc.vel_cos += seg_vel_cos;
            acc.vel_sin += seg_vel_sin;
            acc.vel_head_energy += seg_vel_head_energy;
            acc.vel_tracker_energy += seg_vel_tracker_energy;
            acc.disp_cos += seg_disp_cos;
            acc.disp_sin += seg_disp_sin;
            acc.disp_head_len_sum += bone_head_disp_len;
            acc.disp_tracker_len_sum += tracker_disp_len;
            let eval_head_path = if eval_start > trim_first.at {
                bone_head_disp_len
            } else {
                seg_head_path
            };
            acc.accepted_head_path_metres += eval_head_path;
            acc.max_segment_error_metres = acc.max_segment_error_metres.max(seg_error);
            acc.max_error_ratio = acc.max_error_ratio.max(seg_error / max_seg_err);
            acc.max_swing_error_ratio = acc.max_swing_error_ratio.max(seg_error / max_swing_err);
            acc.last_tracker_offset = eval_offset;
            acc.last_acceleration_bias = bias;
            acc.segment_count += 1;
            if used_collinear_swing {
                acc.collinear_swing_segments += 1;
            }
            if used_tpose_osc {
                acc.tpose_osc_segments += 1;
            }
            any_bone = true;
        }
        if any_bone {
            SegmentAccumulation::Accumulated
        } else {
            SegmentAccumulation::NoData
        }
    }

    fn compute_candidates(&self) -> (bool, bool, [Option<StepMountingResult>; BONE_COUNT]) {
        let mut results = [None; BONE_COUNT];
        let mut any_bone = false;
        let mut all_confident = true;

        for (index, acc) in self.accumulated.iter().enumerate() {
            if acc.segment_count == 0 {
                if acc.rejected_segments > 0 {
                    any_bone = true;
                    all_confident = false;
                }
                continue;
            }
            let Some(bone) = Bone::ALL.get(index).copied() else {
                continue;
            };
            any_bone = true;

            let has_dense_vel =
                acc.vel_head_energy > ENERGY_EPS && acc.vel_tracker_energy > ENERGY_EPS;
            let rho = if has_dense_vel {
                acc.vel_cos.hypot(acc.vel_sin)
                    / (acc.vel_head_energy * acc.vel_tracker_energy).sqrt()
            } else {
                0.0
            };
            let scale = if has_dense_vel {
                (acc.vel_tracker_energy / acc.vel_head_energy).sqrt()
            } else {
                1.0
            };

            let vel_tracked = uses_velocity_procrustes(bone);
            let use_velocity = vel_tracked && has_dense_vel;

            let (c, s) = if use_velocity {
                (acc.vel_cos, acc.vel_sin)
            } else {
                (acc.disp_cos, acc.disp_sin)
            };

            let heading_alignment = if c.hypot(s) <= ENERGY_EPS {
                Rotation::IDENTITY
            } else {
                Rotation::from_euler_yxz(0.0, s.atan2(c), 0.0)
            };

            let path_ok = if vel_tracked {
                acc.accepted_head_path_metres >= MIN_HEAD_PATH_METRES
                    || acc.disp_head_len_sum >= MIN_HEAD_PATH_METRES
            } else {
                acc.disp_head_len_sum >= MIN_HEAD_PATH_METRES && c.hypot(s) > ENERGY_EPS
            };
            let error_ok = acc.max_error_ratio < 1.0;
            let vel_ok = if vel_tracked && has_dense_vel {
                let (min_corr, max_scale) = if is_arm_or_hand_bone(bone) {
                    (ARM_SEG_MIN_CORRELATION, ARM_MAX_SCALE)
                } else {
                    (TORSO_MIN_CORRELATION, TORSO_MAX_SCALE)
                };
                let steady_ok = rho >= min_corr && (TORSO_MIN_SCALE..=max_scale).contains(&scale);
                let heading_agreed = {
                    let vel_norm = acc.vel_cos.hypot(acc.vel_sin);
                    let disp_norm = acc.disp_cos.hypot(acc.disp_sin);
                    vel_norm > ENERGY_EPS
                        && disp_norm > ENERGY_EPS
                        && (acc.vel_cos * acc.disp_cos + acc.vel_sin * acc.disp_sin)
                            / (vel_norm * disp_norm)
                            >= ARM_SWING_MIN_ANGLE_COS
                };
                let arm_swing_ok = is_arm_or_hand_bone(bone)
                    && acc.collinear_swing_segments > 0
                    && rho >= ARM_SWING_MIN_CORRELATION
                    && acc.max_swing_error_ratio <= 1.0
                    && heading_agreed;
                let disp_ratio = if acc.disp_head_len_sum > 1e-3 {
                    acc.disp_tracker_len_sum / acc.disp_head_len_sum
                } else {
                    0.0
                };
                let arm_tpose_osc_ok = is_arm_or_hand_bone(bone)
                    && acc.tpose_osc_segments > 0
                    && rho >= 0.45
                    && (0.62..=ARM_MAX_SCALE).contains(&scale)
                    && (0.62..=1.45).contains(&disp_ratio)
                    && heading_agreed;
                steady_ok || arm_swing_ok || arm_tpose_osc_ok
            } else {
                true
            };

            if !(path_ok && error_ok && vel_ok) {
                all_confident = false;
            }

            results[index] = Some(StepMountingResult {
                heading_alignment,
                error_metres: acc.max_segment_error_metres,
                tracker_offset: acc.last_tracker_offset,
                acceleration_bias: acc.last_acceleration_bias,
            });
        }

        (any_bone, all_confident, results)
    }

    fn clear_active_segment(&mut self) {
        self.head_samples.clear();
        for samples in &mut self.tracker_samples {
            samples.clear();
        }
        self.rest_since = None;
        self.segment_started = None;
    }

    fn evaluate_segment(&mut self, final_attempt: bool) {
        use StepMountingStatus::*;
        let outcome = self.accumulate_active_segment();
        self.clear_active_segment();

        if outcome == SegmentAccumulation::TooSmallHeadMotion && !final_attempt {
            if self.total_head_path_metres > 0.0 {
                self.status = NeedMoreMovement;
            } else {
                self.recording_started = Option::None;
                self.status = WaitingForMovement;
            }
            return;
        }

        let (any_bone, all_confident, results) = self.compute_candidates();
        if !any_bone {
            self.status = ErrorNoData;
            return;
        }
        if all_confident {
            self.results = results;
            self.status = Done;
        } else if final_attempt {
            self.status = ErrorThresholdExceeded;
        } else {
            self.status = NeedMoreMovement;
        }
    }

    fn finish_classic(&mut self) {
        use StepMountingStatus::*;
        let (Some(first), Some(last)) = (self.head_samples.first(), self.head_samples.last())
        else {
            self.status = ErrorNoData;
            return;
        };
        let head_offset = last.position - first.position;
        for (output, samples) in self.results.iter_mut().zip(&self.tracker_samples) {
            *output = estimate_step_mounting(samples, head_offset);
        }
        let classic_max_err = max_segment_error_for(Bone::Hip, head_offset.project_xz().length());
        self.status = if self
            .results
            .iter()
            .flatten()
            .any(|it| it.error_metres >= classic_max_err)
        {
            ErrorThresholdExceeded
        } else if self.results.iter().all(Option::is_none) {
            ErrorNoData
        } else {
            Done
        };
    }

    fn finalize_on_timeout(&mut self) {
        if self.status == StepMountingStatus::Recording && !self.head_samples.is_empty() {
            self.evaluate_segment(true);
            return;
        }
        let (any_bone, all_confident, results) = self.compute_candidates();
        if any_bone && all_confident {
            self.results = results;
            self.status = StepMountingStatus::Done;
        } else if any_bone {
            self.status = StepMountingStatus::ErrorThresholdExceeded;
        } else {
            self.status = StepMountingStatus::ErrorTimeout;
        }
    }

    /// Current wizard instruction or terminal outcome.
    pub const fn status(&self) -> StepMountingStatus {
        self.status
    }

    /// Accepted calibration for an assigned bone. A failed session never yields partial results.
    pub fn result(&self, bone: Bone) -> Option<StepMountingResult> {
        if self.status == StepMountingStatus::Done {
            self.results[bone.index()]
        } else {
            None
        }
    }

    /// Accepted calibration for a tracker identity selected at calibration start.
    pub fn result_for_tracker(&self, tracker_id: u64) -> Option<StepMountingResult> {
        if self.status != StepMountingStatus::Done {
            return None;
        }
        let slots = self.selected_trackers?;
        let index = slots.iter().position(|&slot| slot == Some(tracker_id))?;
        self.results[index]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(ms: u64) -> MonoTime {
        MonoTime::from_elapsed(Duration::from_millis(ms))
    }

    fn head(y: f32) -> HeightObservation {
        HeightObservation {
            position: Point::new(0.0, y, 0.0),
            rotation: Rotation::IDENTITY,
        }
    }

    fn down(y: f32) -> HeightObservation {
        HeightObservation {
            rotation: Rotation::from_two_vectors(Vector::Z.scale(-1.0), Vector::Y.scale(-1.0)),
            ..head(y)
        }
    }

    #[test]
    fn height_requires_floor_direction_rise_and_level_head() {
        use HeightCalibrationStatus::*;
        let mut cal = HeightCalibration::default();
        cal.start(at(0));
        cal.observe_controller(at(16), down(0.5));
        assert_eq!(cal.status(), RecordingFloor);
        cal.observe_controller(at(32), head(0.05));
        assert_eq!(cal.status(), WaitingForControllerPitch);
        for ms in (48..=352).step_by(16) {
            cal.observe_controller(at(ms), down(0.05));
        }
        assert_eq!(cal.status(), WaitingForRise);
        cal.observe_head(at(368), head(0.5));
        assert_eq!(cal.status(), WaitingForRise);
        cal.observe_head(
            at(384),
            HeightObservation {
                rotation: Rotation::from_two_vectors(Vector::Y, Vector::X),
                ..head(1.7)
            },
        );
        assert_eq!(cal.status(), WaitingForForwardLook);
        for ms in (400..=1008).step_by(16) {
            cal.observe_head(at(ms), head(1.7));
        }
        assert_eq!(cal.status(), Done);
        assert_eq!(cal.result(), Some(Metres(1.7 - 0.05)));
        cal.advance(at(31_000));
        assert_eq!(cal.status(), Done);
    }

    #[test]
    fn height_windows_restart_on_movement_and_enforce_range() {
        use HeightCalibrationStatus::*;
        for (height, expected) in [(1.2, ErrorTooSmall), (2.2, ErrorTooHigh)] {
            let mut cal = HeightCalibration::default();
            cal.start(at(0));
            cal.observe_controller(at(16), down(0.0));
            cal.observe_controller(
                at(280),
                HeightObservation {
                    position: Point::new(1.0, 0.0, 0.0),
                    ..down(0.0)
                },
            );
            cal.observe_controller(at(320), down(0.0));
            assert_eq!(cal.status(), RecordingFloor);
            cal.observe_controller(at(624), down(0.0));
            assert_eq!(cal.status(), WaitingForRise);
            cal.observe_head(at(640), head(height));
            cal.observe_head(at(1200), head(height + 0.3));
            cal.observe_head(at(1248), head(height));
            assert_eq!(cal.status(), RecordingHeight);
            cal.observe_head(at(1856), head(height));
            assert_eq!(cal.status(), expected);
            assert_eq!(cal.result(), Option::None);
        }
    }

    #[test]
    fn height_discards_early_low_outlier_after_movement_reset() {
        use HeightCalibrationStatus::*;
        let mut cal = HeightCalibration::default();
        cal.start(at(0));
        // Early low outlier (-0.25 m) followed by movement reset before settling at true 0.02 m floor.
        cal.observe_controller(at(16), down(-0.25));
        for ms in (32..=368).step_by(16) {
            cal.observe_controller(at(ms), down(0.02));
        }
        assert_eq!(cal.status(), WaitingForRise);
        for ms in (384..=1024).step_by(16) {
            cal.observe_head(at(ms), head(1.72));
        }
        assert_eq!(cal.status(), Done);
        assert!(
            (cal.floor().expect("floor recorded").0 - 0.02).abs() < 1e-4,
            "stale low outlier poisoned floor: {:?}",
            cal.floor()
        );
    }

    #[test]
    fn height_window_uses_filtered_mean_rather_than_small_negative_noise() {
        use HeightCalibrationStatus::*;
        let mut cal = HeightCalibration::default();
        cal.start(at(0));
        // Zero floor with one small -3 mm noise dip that stays inside the stability threshold.
        for ms in (16..=352).step_by(16) {
            let y = if ms == 160 { -0.003 } else { 0.0 };
            cal.observe_controller(at(ms), down(y));
        }
        assert_eq!(cal.status(), WaitingForRise);
        for ms in (368..=1008).step_by(16) {
            cal.observe_head(at(ms), head(1.70));
        }
        assert_eq!(cal.status(), Done);
        let floor = cal.floor().expect("floor recorded").0;
        assert!(
            floor.abs() < 5e-4,
            "expected filtered floor near 0.0 instead of raw min -0.003, got {floor}"
        );
    }

    #[test]
    fn calibration_times_out_without_samples_and_can_restart() {
        let mut height = HeightCalibration::default();
        height.start(at(0));
        height.advance(at(30_000));
        assert_eq!(height.status(), HeightCalibrationStatus::ErrorTimeout);
        height.cancel();
        assert_eq!(height.status(), HeightCalibrationStatus::None);
        let mut step = StepMounting::default();
        step.start(at(0));
        step.advance(at(10_000));
        assert_eq!(step.status(), StepMountingStatus::ErrorTimeout);
        step.start(at(11_000));
        assert_eq!(step.status(), StepMountingStatus::WaitingForMovement);
    }

    #[test]
    fn step_heading_estimate_cancels_constant_acceleration_bias() {
        let samples = [(0, 0.0), (1000, 1.0), (2000, -1.0)].map(|(ms, x)| AccelerationSample {
            at: at(ms),
            acceleration: Vector::new(x + 0.2, 1.0, 0.0),
        });
        let out = estimate_step_mounting(&samples, Vector::Z).expect("a two-second stride");
        assert!(out.tracker_offset.distance(Vector::X) < 1e-6);
        assert!(out.acceleration_bias.distance(Vector::new(0.2, 1.0, 0.0)) < 1e-6);
        assert!(
            out.heading_alignment
                .rotate_vector(Vector::Z)
                .distance(Vector::X)
                < 1e-6
        );
        assert!(out.error_metres < 1e-6);
    }

    #[test]
    fn step_session_requires_movement_and_rejects_bad_fits() {
        let bone = Bone::Hip;
        let mut step = StepMounting::default();
        for (head_distance, expected) in [
            (0.5, StepMountingStatus::Done),
            (2.0, StepMountingStatus::ErrorThresholdExceeded),
        ] {
            step.start(at(0));
            for ms in (0..1320).step_by(20) {
                step.observe_acceleration(
                    bone,
                    AccelerationSample {
                        at: at(ms),
                        acceleration: Vector::ZERO,
                    },
                );
            }
            step.observe_acceleration(
                bone,
                AccelerationSample {
                    at: at(1320),
                    acceleration: Vector::X.scale(2.0),
                },
            );
            assert_eq!(step.status(), StepMountingStatus::Recording);
            step.observe_head(at(1320), Point::ORIGIN);
            for ms in (1340..=14_000).step_by(20) {
                let accel = if ms < 1820 {
                    2.0
                } else if ms < 2320 {
                    -2.0
                } else {
                    0.0
                };
                step.observe_acceleration(
                    bone,
                    AccelerationSample {
                        at: at(ms),
                        acceleration: Vector::X.scale(accel),
                    },
                );
                if ms == 2320 {
                    step.observe_head(at(ms), Point::new(0.0, 0.0, head_distance));
                }
                step.advance(at(ms));
                if matches!(
                    step.status(),
                    StepMountingStatus::Done | StepMountingStatus::ErrorThresholdExceeded
                ) {
                    break;
                }
            }
            assert_eq!(step.status(), expected);
            assert_eq!(
                step.result(bone).is_some(),
                expected == StepMountingStatus::Done
            );
        }
    }

    fn feed_warmup(step: &mut StepMounting, bones: &[Bone], head_pos: Point<WorldSpace>) {
        for ms in (0..1400).step_by(20) {
            step.observe_head(at(ms), head_pos);
            for &bone in bones {
                step.observe_acceleration(
                    bone,
                    AccelerationSample {
                        at: at(ms),
                        acceleration: Vector::ZERO,
                    },
                );
            }
        }
    }

    /// Smooth bell-shaped 1D displacement `0 -> dist` over `[0, duration]`.
    fn smooth_step_kinematics(t: f32, duration: f32, dist: f32) -> (f32, f32) {
        if t <= 0.0 {
            return (0.0, 0.0);
        }
        if t >= duration {
            return (dist, 0.0);
        }
        let u = t / duration;
        let pi2 = std::f32::consts::TAU;
        let pos = dist * (u - (pi2 * u).sin() / pi2);
        let acc = dist * pi2 * (pi2 * u).sin() / (duration * duration);
        (pos, acc)
    }

    #[test]
    fn step_mounting_handles_lateral_sway_before_forward_step() {
        let bone = Bone::UpperChest;
        let true_yaw = 35.0_f32.to_radians();
        let mount_rot: Rotation<WorldSpace, WorldSpace> =
            Rotation::from_euler_yxz(0.0, true_yaw, 0.0);
        let mut step = StepMounting::default();
        step.start(at(0));
        feed_warmup(&mut step, &[bone], Point::ORIGIN);

        // 0.0..0.4s: lateral sway of 0.15 m in X (corded HMD tug),
        // 0.3..1.5s: forward step of 0.75 m in Z, then rest until Done.
        for ms in (1400..=5000).step_by(20) {
            let t = (ms - 1400) as f32 / 1000.0;
            let (sx, ax) = smooth_step_kinematics(t, 0.4, 0.15);
            let (sz, az) = smooth_step_kinematics(t - 0.3, 1.2, 0.75);
            step.observe_head(at(ms), Point::new(sx, 0.0, sz));
            let world_acc = mount_rot.rotate_vector(Vector::new(ax, 0.0, az));
            step.observe_acceleration(
                bone,
                AccelerationSample {
                    at: at(ms),
                    acceleration: world_acc,
                },
            );
            step.advance(at(ms));
            if step.status() == StepMountingStatus::Done {
                break;
            }
        }
        assert_eq!(step.status(), StepMountingStatus::Done);
        let result = step.result(bone).expect("chest result");
        let rotated = result.heading_alignment.rotate_vector(Vector::Z);
        let expected = mount_rot.rotate_vector(Vector::Z);
        let err_deg = (rotated.0[0].atan2(rotated.0[2]) - expected.0[0].atan2(expected.0[2]))
            .abs()
            .to_degrees();
        assert!(
            err_deg < 3.0,
            "expected < 3 deg error, got {err_deg:.2} deg"
        );
    }

    #[test]
    fn step_mounting_prompts_need_more_movement_and_cancels_bias_on_step_back() {
        let bone = Bone::UpperChest;
        let true_yaw = -25.0_f32.to_radians();
        let mount_rot: Rotation<WorldSpace, WorldSpace> =
            Rotation::from_euler_yxz(0.0, true_yaw, 0.0);
        let mut step = StepMounting::default();
        step.start(at(0));
        feed_warmup(&mut step, &[bone], Point::ORIGIN);

        // Segment 1: short hesitant step (0.28 m < 0.40 m threshold) -> NeedMoreMovement.
        let mut t_ms = 1400_u64;
        while t_ms <= 5000 {
            let t = (t_ms - 1400) as f32 / 1000.0;
            let (sz, az) = smooth_step_kinematics(t, 0.9, 0.28);
            step.observe_head(at(t_ms), Point::new(0.0, 0.0, sz));
            let acc =
                mount_rot.rotate_vector(Vector::new(0.0, 0.0, az)) + Vector::new(0.05, 0.0, 0.0);
            step.observe_acceleration(
                bone,
                AccelerationSample {
                    at: at(t_ms),
                    acceleration: acc,
                },
            );
            step.advance(at(t_ms));
            t_ms += 20;
            if step.status() == StepMountingStatus::NeedMoreMovement {
                break;
            }
        }
        assert_eq!(step.status(), StepMountingStatus::NeedMoreMovement);

        // Pause 600 ms while reading prompt, then step back to origin (-0.28 m).
        let pause_end = t_ms + 600;
        while t_ms < pause_end {
            step.observe_head(at(t_ms), Point::new(0.0, 0.0, 0.28));
            step.observe_acceleration(
                bone,
                AccelerationSample {
                    at: at(t_ms),
                    acceleration: Vector::new(0.05, 0.0, 0.0),
                },
            );
            step.advance(at(t_ms));
            t_ms += 20;
        }

        let step2_start = t_ms;
        while t_ms <= step2_start + 4000 {
            let t = (t_ms - step2_start) as f32 / 1000.0;
            let (sz, az) = smooth_step_kinematics(t, 0.9, -0.28);
            step.observe_head(at(t_ms), Point::new(0.0, 0.0, 0.28 + sz));
            let acc =
                mount_rot.rotate_vector(Vector::new(0.0, 0.0, az)) + Vector::new(0.05, 0.0, 0.0);
            step.observe_acceleration(
                bone,
                AccelerationSample {
                    at: at(t_ms),
                    acceleration: acc,
                },
            );
            step.advance(at(t_ms));
            t_ms += 20;
            if step.status() == StepMountingStatus::Done {
                break;
            }
        }
        assert_eq!(step.status(), StepMountingStatus::Done);
        let result = step.result(bone).expect("chest result after step-back");
        let rotated = result.heading_alignment.rotate_vector(Vector::Z);
        let expected = mount_rot.rotate_vector(Vector::Z);
        let err_deg = (rotated.0[0].atan2(rotated.0[2]) - expected.0[0].atan2(expected.0[2]))
            .abs()
            .to_degrees();
        assert!(
            err_deg < 2.0,
            "expected < 2 deg error after step-back, got {err_deg:.2} deg"
        );
    }

    #[test]
    fn step_mounting_accepts_trailing_foot_tracker() {
        let chest = Bone::UpperChest;
        let foot = Bone::LeftFoot;
        let true_yaw = 50.0_f32.to_radians();
        let mount_rot: Rotation<WorldSpace, WorldSpace> =
            Rotation::from_euler_yxz(0.0, true_yaw, 0.0);
        let mut step = StepMounting::default();
        step.start(at(0));
        feed_warmup(&mut step, &[chest, foot], Point::ORIGIN);

        // Head & chest move 0.70 m over [0.0, 1.2s]; trailing foot moves 0.70 m over [0.6, 1.3s].
        for ms in (1400..=5000).step_by(20) {
            let t = (ms - 1400) as f32 / 1000.0;
            let (sz_head, az_chest) = smooth_step_kinematics(t, 1.2, 0.70);
            let (_sz_foot, az_foot) = smooth_step_kinematics(t - 0.6, 0.7, 0.70);
            step.observe_head(at(ms), Point::new(0.0, 0.0, sz_head));
            step.observe_acceleration(
                chest,
                AccelerationSample {
                    at: at(ms),
                    acceleration: mount_rot.rotate_vector(Vector::new(0.0, 0.0, az_chest)),
                },
            );
            step.observe_acceleration(
                foot,
                AccelerationSample {
                    at: at(ms),
                    acceleration: mount_rot.rotate_vector(Vector::new(0.0, 0.0, az_foot)),
                },
            );
            step.advance(at(ms));
            if step.status() == StepMountingStatus::Done {
                break;
            }
        }
        assert_eq!(step.status(), StepMountingStatus::Done);
        for bone in [chest, foot] {
            let result = step.result(bone).expect("bone result");
            let rotated = result.heading_alignment.rotate_vector(Vector::Z);
            let expected = mount_rot.rotate_vector(Vector::Z);
            let err_deg = (rotated.0[0].atan2(rotated.0[2]) - expected.0[0].atan2(expected.0[2]))
                .abs()
                .to_degrees();
            assert!(
                err_deg < 3.0,
                "{bone:?}: expected < 3 deg error, got {err_deg:.2} deg"
            );
        }
    }

    #[test]
    fn step_mounting_classic_mode_matches_upstream_endpoint_behavior() {
        let bone = Bone::Hip;
        let mut step = StepMounting::default();
        step.start_with_algorithm(at(0), StepMountingAlgorithm::Classic);
        feed_warmup(&mut step, &[bone], Point::ORIGIN);

        step.observe_acceleration(
            bone,
            AccelerationSample {
                at: at(1400),
                acceleration: Vector::X.scale(2.0),
            },
        );
        assert_eq!(step.status(), StepMountingStatus::Recording);
        step.observe_head(at(1400), Point::ORIGIN);

        for ms in (1420..=4500).step_by(20) {
            let accel = if ms < 1900 {
                2.0
            } else if ms < 2400 {
                -2.0
            } else {
                0.0
            };
            step.observe_acceleration(
                bone,
                AccelerationSample {
                    at: at(ms),
                    acceleration: Vector::X.scale(accel),
                },
            );
            if ms == 2400 {
                step.observe_head(at(ms), Point::new(0.0, 0.0, 0.5));
            }
            step.advance(at(ms));
            // Classic mode must not finish before 3 s and must never enter NeedMoreMovement.
            assert_ne!(step.status(), StepMountingStatus::NeedMoreMovement);
            if ms < 4400 {
                assert_eq!(step.status(), StepMountingStatus::Recording);
            }
            if step.status() == StepMountingStatus::Done {
                break;
            }
        }
        assert_eq!(step.status(), StepMountingStatus::Done);
        assert!(step.result(bone).is_some());
    }

    #[test]
    fn height_calibration_enforces_fixed_sample_interval() {
        let mut cal = HeightCalibration::default();
        cal.start(at(0));
        let floor_ctrl = HeightObservation {
            position: Point::new(0.0, 0.02, 0.0),
            rotation: Rotation::from_euler_yxz(-std::f32::consts::FRAC_PI_2, 0.0, 0.0),
        };
        cal.observe_controller(at(0), floor_ctrl);
        // Sub-16ms sample (too high) must be ignored.
        cal.observe_controller(
            at(5),
            HeightObservation {
                position: Point::new(0.0, 0.5, 0.0),
                rotation: floor_ctrl.rotation,
            },
        );
        for ms in (16..=320).step_by(16) {
            cal.observe_controller(at(ms), floor_ctrl);
        }
        assert_eq!(cal.status(), HeightCalibrationStatus::WaitingForRise);
    }

    #[test]
    fn step_mounting_retains_tracker_identities_selected_at_start() {
        let mut step = StepMounting::default();
        step.start_with_trackers(
            at(0),
            StepMountingAlgorithm::Classic,
            [(Bone::LeftFoot, 42)],
        );
        assert!(step.has_selected_trackers());
        for i in 0..70 {
            let t = at(i * 20);
            step.observe_head(t, Point::ORIGIN);
            step.observe_tracker_acceleration(
                42,
                AccelerationSample {
                    at: t,
                    acceleration: Vector::ZERO,
                },
            );
        }
        // Unselected tracker ID 99 must be ignored.
        step.observe_tracker_acceleration(
            99,
            AccelerationSample {
                at: at(1400),
                acceleration: Vector::X.scale(5.0),
            },
        );
        assert_eq!(step.status(), StepMountingStatus::WaitingForMovement);

        // Selected tracker ID 42 triggers recording and completes.
        step.observe_tracker_acceleration(
            42,
            AccelerationSample {
                at: at(1400),
                acceleration: Vector::X.scale(2.0),
            },
        );
        assert_eq!(step.status(), StepMountingStatus::Recording);
        step.observe_head(at(1400), Point::ORIGIN);
        for ms in (1420..=4500).step_by(20) {
            let accel = if ms < 1900 {
                2.0
            } else if ms < 2400 {
                -2.0
            } else {
                0.0
            };
            step.observe_tracker_acceleration(
                42,
                AccelerationSample {
                    at: at(ms),
                    acceleration: Vector::X.scale(accel),
                },
            );
            if ms == 2400 {
                step.observe_head(at(ms), Point::new(0.0, 0.0, 0.5));
            }
            step.advance(at(ms));
            if step.status() == StepMountingStatus::Done {
                break;
            }
        }
        assert_eq!(step.status(), StepMountingStatus::Done);
        assert!(step.result_for_tracker(42).is_some());
        assert!(step.result_for_tracker(99).is_none());
    }

    #[test]
    fn step_mounting_bipedal_weight_shift_does_not_cross_legs() {
        let bones_and_yaws = [
            (Bone::UpperChest, 15.0_f32.to_radians()),
            (Bone::LeftUpperLeg, 30.0_f32.to_radians()),
            (Bone::RightUpperLeg, -40.0_f32.to_radians()),
            (Bone::LeftLowerLeg, -20.0_f32.to_radians()),
            (Bone::RightLowerLeg, 55.0_f32.to_radians()),
        ];
        let bones: Vec<Bone> = bones_and_yaws.iter().map(|&(b, _)| b).collect();
        let mut step = StepMounting::default();
        step.start(at(0));
        feed_warmup(&mut step, &bones, Point::ORIGIN);

        // Simulate a 0.65 m forward (-Z) bipedal step over 1.2 s with +/-0.12 m lateral weight shift:
        // Phase 1 (0.0..0.6 s): right leg swings -0.65 m while head/chest shift -0.12 m left and -0.325 m forward.
        // Phase 2 (0.6..1.2 s): left leg swings -0.65 m while head/chest shift +0.12 m right (back to x=0) and -0.325 m forward.
        for ms in (1400..=5000).step_by(20) {
            let t = (ms - 1400) as f32 / 1000.0;
            let (hx1, ax1) = smooth_step_kinematics(t, 0.6, -0.12);
            let (hx2, ax2) = smooth_step_kinematics(t - 0.6, 0.6, 0.12);
            let (hz1, az1) = smooth_step_kinematics(t, 0.6, -0.325);
            let (hz2, az2) = smooth_step_kinematics(t - 0.6, 0.6, -0.325);
            let (_rz, arz) = smooth_step_kinematics(t, 0.6, -0.65);
            let (_lz, alz) = smooth_step_kinematics(t - 0.6, 0.6, -0.65);

            step.observe_head(at(ms), Point::new(hx1 + hx2, 0.0, hz1 + hz2));
            for &(bone, yaw_rad) in &bones_and_yaws {
                let mount_rot: Rotation<WorldSpace, WorldSpace> =
                    Rotation::from_euler_yxz(0.0, yaw_rad, 0.0);
                let world_acc = match bone {
                    Bone::UpperChest => Vector::new(ax1 + ax2, 0.0, az1 + az2),
                    Bone::RightUpperLeg | Bone::RightLowerLeg => Vector::new(0.0, 0.0, arz),
                    Bone::LeftUpperLeg | Bone::LeftLowerLeg => Vector::new(0.0, 0.0, alz),
                    _ => Vector::ZERO,
                };
                step.observe_acceleration(
                    bone,
                    AccelerationSample {
                        at: at(ms),
                        acceleration: mount_rot.rotate_vector(world_acc),
                    },
                );
            }
            step.advance(at(ms));
            if step.status() == StepMountingStatus::Done {
                break;
            }
        }
        assert_eq!(step.status(), StepMountingStatus::Done);
        for &(bone, yaw_rad) in &bones_and_yaws {
            let mount_rot: Rotation<WorldSpace, WorldSpace> =
                Rotation::from_euler_yxz(0.0, yaw_rad, 0.0);
            let result = step.result(bone).expect("bone result");
            let rotated = result.heading_alignment.rotate_vector(Vector::Z);
            let expected = mount_rot.rotate_vector(Vector::Z);
            let err_deg = (rotated.0[0].atan2(rotated.0[2]) - expected.0[0].atan2(expected.0[2]))
                .abs()
                .to_degrees();
            assert!(
                err_deg < 3.0,
                "{bone:?}: expected < 3 deg error, got {err_deg:.2} deg"
            );
        }
    }

    #[test]
    fn step_mounting_ignores_pre_step_arm_lowering_and_rejects_swinging_forearm_until_clean_step() {
        let chest = Bone::UpperChest;
        let forearm = Bone::RightLowerArm;
        let hand = Bone::RightHand;
        let chest_yaw = 20.0_f32.to_radians();
        let forearm_yaw = -65.0_f32.to_radians();
        let hand_yaw = 110.0_f32.to_radians();
        let chest_rot: Rotation<WorldSpace, WorldSpace> =
            Rotation::from_euler_yxz(0.0, chest_yaw, 0.0);
        let forearm_rot: Rotation<WorldSpace, WorldSpace> =
            Rotation::from_euler_yxz(0.0, forearm_yaw, 0.0);
        let hand_rot: Rotation<WorldSpace, WorldSpace> =
            Rotation::from_euler_yxz(0.0, hand_yaw, 0.0);

        let mut step = StepMounting::default();
        step.start(at(0));
        feed_warmup(&mut step, &[chest, forearm, hand], Point::ORIGIN);

        // Phase 1: User lowers controller hand after clicking Start while head stays still.
        let mut t_ms = 1400_u64;
        while t_ms <= 3600 {
            let t = (t_ms - 1400) as f32 / 1000.0;
            let (_, ax_drop) = smooth_step_kinematics(t, 0.6, 0.35);
            step.observe_head(at(t_ms), Point::ORIGIN);
            step.observe_acceleration(
                chest,
                AccelerationSample {
                    at: at(t_ms),
                    acceleration: Vector::ZERO,
                },
            );
            step.observe_acceleration(
                forearm,
                AccelerationSample {
                    at: at(t_ms),
                    acceleration: forearm_rot.rotate_vector(Vector::new(ax_drop, 0.0, 0.0)),
                },
            );
            step.observe_acceleration(
                hand,
                AccelerationSample {
                    at: at(t_ms),
                    acceleration: hand_rot.rotate_vector(Vector::new(ax_drop, 0.0, 0.0)),
                },
            );
            step.advance(at(t_ms));
            t_ms += 20;
            if t_ms > 2600 && step.status() == StepMountingStatus::WaitingForMovement {
                break;
            }
        }
        assert_eq!(step.status(), StepMountingStatus::WaitingForMovement);

        // Phase 2: Step 1 forward 0.65 m while forearm/hand swing orthogonally/out-of-phase -> NeedMoreMovement.
        let seg1_start = t_ms;
        while t_ms <= seg1_start + 3500 {
            let t = (t_ms - seg1_start) as f32 / 1000.0;
            let (sz, az) = smooth_step_kinematics(t, 1.0, -0.65);
            let (_, a_swing_x) = smooth_step_kinematics(t, 0.5, 0.50);
            let (_, a_swing_z) = smooth_step_kinematics(t - 0.5, 0.5, -0.65);
            step.observe_head(at(t_ms), Point::new(0.0, 0.0, sz));
            step.observe_acceleration(
                chest,
                AccelerationSample {
                    at: at(t_ms),
                    acceleration: chest_rot.rotate_vector(Vector::new(0.0, 0.0, az)),
                },
            );
            step.observe_acceleration(
                forearm,
                AccelerationSample {
                    at: at(t_ms),
                    acceleration: forearm_rot.rotate_vector(Vector::new(a_swing_x, 0.0, a_swing_z)),
                },
            );
            step.observe_acceleration(
                hand,
                AccelerationSample {
                    at: at(t_ms),
                    acceleration: hand_rot.rotate_vector(Vector::new(a_swing_x, 0.0, a_swing_z)),
                },
            );
            step.advance(at(t_ms));
            t_ms += 20;
            if step.status() == StepMountingStatus::NeedMoreMovement {
                break;
            }
        }
        assert_eq!(step.status(), StepMountingStatus::NeedMoreMovement);

        // Phase 3: Clean step back (+0.65 m) with arms held steady at sides -> Done with < 3 deg error.
        let seg2_start = t_ms + 200;
        while t_ms < seg2_start {
            step.observe_head(at(t_ms), Point::new(0.0, 0.0, -0.65));
            for bone in [chest, forearm, hand] {
                step.observe_acceleration(
                    bone,
                    AccelerationSample {
                        at: at(t_ms),
                        acceleration: Vector::ZERO,
                    },
                );
            }
            step.advance(at(t_ms));
            t_ms += 20;
        }
        while t_ms <= seg2_start + 3500 {
            let t = (t_ms - seg2_start) as f32 / 1000.0;
            let (sz, az) = smooth_step_kinematics(t, 1.0, 0.65);
            step.observe_head(at(t_ms), Point::new(0.0, 0.0, -0.65 + sz));
            for (bone, rot) in [(chest, chest_rot), (forearm, forearm_rot), (hand, hand_rot)] {
                step.observe_acceleration(
                    bone,
                    AccelerationSample {
                        at: at(t_ms),
                        acceleration: rot.rotate_vector(Vector::new(0.0, 0.0, az)),
                    },
                );
            }
            step.advance(at(t_ms));
            t_ms += 20;
            if step.status() == StepMountingStatus::Done {
                break;
            }
        }
        assert_eq!(step.status(), StepMountingStatus::Done);
        for (bone, expected_rot) in [(chest, chest_rot), (forearm, forearm_rot), (hand, hand_rot)] {
            let result = step.result(bone).expect("bone result");
            let rotated = result.heading_alignment.rotate_vector(Vector::Z);
            let expected = expected_rot.rotate_vector(Vector::Z);
            let mut diff =
                (rotated.0[0].atan2(rotated.0[2]) - expected.0[0].atan2(expected.0[2])).abs();
            if diff > std::f32::consts::PI {
                diff = std::f32::consts::TAU - diff;
            }
            let err_deg = diff.to_degrees();
            assert!(
                err_deg < 3.0,
                "{bone:?}: expected < 3 deg error after clean step, got {err_deg:.2} deg"
            );
        }
    }

    #[test]
    fn step_mounting_fails_on_timeout_when_arm_never_has_correlated_step() {
        let chest = Bone::UpperChest;
        let hand = Bone::RightHand;
        let mut step = StepMounting::default();
        step.start(at(0));
        feed_warmup(&mut step, &[chest, hand], Point::ORIGIN);

        let mut t_ms = 1400_u64;
        while t_ms <= 16_000 {
            let t = (t_ms - 1400) as f32 / 1000.0;
            let (sz, az) = smooth_step_kinematics(t, 1.0, -0.65);
            let (_, a_swing_x) = smooth_step_kinematics(t, 0.5, 0.50);
            let (_, a_swing_z) = smooth_step_kinematics(t - 0.5, 0.5, -0.65);
            step.observe_head(at(t_ms), Point::new(0.0, 0.0, sz));
            step.observe_acceleration(
                chest,
                AccelerationSample {
                    at: at(t_ms),
                    acceleration: Vector::new(0.0, 0.0, az),
                },
            );
            step.observe_acceleration(
                hand,
                AccelerationSample {
                    at: at(t_ms),
                    acceleration: Vector::new(a_swing_x, 0.0, a_swing_z),
                },
            );
            step.advance(at(t_ms));
            if step.status() == StepMountingStatus::ErrorThresholdExceeded {
                break;
            }
            t_ms += 20;
        }
        assert_eq!(step.status(), StepMountingStatus::ErrorThresholdExceeded);
        assert!(step.result(hand).is_none());
    }

    #[test]
    fn step_mounting_accepts_natural_forward_backward_gait_arm_swing_and_rejects_chest_drop() {
        let chest = Bone::UpperChest;
        let left_hand = Bone::LeftHand;
        let right_hand = Bone::RightHand;
        let left_yaw = 40.0_f32.to_radians();
        let right_yaw = -75.0_f32.to_radians();
        let left_rot: Rotation<WorldSpace, WorldSpace> =
            Rotation::from_euler_yxz(0.0, left_yaw, 0.0);
        let right_rot: Rotation<WorldSpace, WorldSpace> =
            Rotation::from_euler_yxz(0.0, right_yaw, 0.0);

        // 1. Vigorous opposite-phase forward/backward gait arm swing (±0.35 m with 8° inward arc)
        //    on a 0.65 m forward step, returning to neutral at rest: must finish cleanly in 1 step.
        let mut step = StepMounting::default();
        step.start(at(0));
        feed_warmup(&mut step, &[chest, left_hand, right_hand], Point::ORIGIN);
        let inward = 8.0_f32.to_radians().sin();
        for ms in (1400..=5000).step_by(20) {
            let t = (ms - 1400) as f32 / 1000.0;
            let (sz, az) = smooth_step_kinematics(t, 1.2, -0.65);
            let (_, swing_out) = smooth_step_kinematics(t, 0.6, -0.35);
            let (_, swing_back) = smooth_step_kinematics(t - 0.6, 0.6, 0.35);
            let a_swing = swing_out + swing_back;
            let left_world = Vector::new(-a_swing * inward, 0.0, az + a_swing);
            let right_world = Vector::new(a_swing * inward, 0.0, az - a_swing);
            step.observe_head(at(ms), Point::new(0.0, 0.0, sz));
            step.observe_acceleration(
                chest,
                AccelerationSample {
                    at: at(ms),
                    acceleration: Vector::new(0.0, 0.0, az),
                },
            );
            step.observe_acceleration(
                left_hand,
                AccelerationSample {
                    at: at(ms),
                    acceleration: left_rot.rotate_vector(left_world),
                },
            );
            step.observe_acceleration(
                right_hand,
                AccelerationSample {
                    at: at(ms),
                    acceleration: right_rot.rotate_vector(right_world),
                },
            );
            step.advance(at(ms));
            if step.status() == StepMountingStatus::Done {
                break;
            }
        }
        assert_eq!(step.status(), StepMountingStatus::Done);
        for (bone, expected_rot) in [(left_hand, left_rot), (right_hand, right_rot)] {
            let result = step.result(bone).expect("arm result during gait swing");
            let rotated = result.heading_alignment.rotate_vector(Vector::Z);
            let expected = expected_rot.rotate_vector(Vector::Z);
            let mut diff =
                (rotated.0[0].atan2(rotated.0[2]) - expected.0[0].atan2(expected.0[2])).abs();
            if diff > std::f32::consts::PI {
                diff = std::f32::consts::TAU - diff;
            }
            assert!(
                diff.to_degrees() < 3.0,
                "{bone:?}: expected < 3 deg error during forward/back arm swing, got {:.2} deg",
                diff.to_degrees()
            );
        }

        // 2. Dropping a raised controller straight backward (+0.35 m) while stepping forward (-0.55 m)
        //    leaves a 0.35 m net displacement mismatch (> 0.18 m) and must still prompt NeedMoreMovement.
        let mut drop_step = StepMounting::default();
        drop_step.start(at(0));
        feed_warmup(&mut drop_step, &[chest, right_hand], Point::ORIGIN);
        for ms in (1400..=5000).step_by(20) {
            let t = (ms - 1400) as f32 / 1000.0;
            let (sz, az) = smooth_step_kinematics(t, 1.0, -0.55);
            let (_, a_drop_back) = smooth_step_kinematics(t, 0.5, 0.35);
            drop_step.observe_head(at(ms), Point::new(0.0, 0.0, sz));
            drop_step.observe_acceleration(
                chest,
                AccelerationSample {
                    at: at(ms),
                    acceleration: Vector::new(0.0, 0.0, az),
                },
            );
            drop_step.observe_acceleration(
                right_hand,
                AccelerationSample {
                    at: at(ms),
                    acceleration: right_rot.rotate_vector(Vector::new(0.0, 0.0, az + a_drop_back)),
                },
            );
            drop_step.advance(at(ms));
            if drop_step.status() == StepMountingStatus::NeedMoreMovement {
                break;
            }
        }
        assert_eq!(drop_step.status(), StepMountingStatus::NeedMoreMovement);
    }

    #[test]
    fn step_mounting_is_pose_invariant_when_stepping_in_t_pose() {
        use crate::{ResetTracker, ResetsManager, TrackerCalibration};
        use slimevr_domain::{ActiveStatus, RawRotation, ResetKind, SensorSpace, TrackerStatus};

        // Arm tracker mounted at arbitrary yaw + tilt; user runs Full Reset with arms down,
        // then raises arms 90° into a T-pose with 60° forearm pronation and steps forward.
        let mount = Rotation::<WorldSpace, WorldSpace>::from_euler_yxz(
            12.0_f32.to_radians(),
            -55.0_f32.to_radians(),
            -8.0_f32.to_radians(),
        );
        let sensor_world_drift =
            Rotation::<WorldSpace, WorldSpace>::from_euler_yxz(0.0, 32.0_f32.to_radians(), 0.0);
        let raw_standing = sensor_world_drift * mount;
        let t_pose_rot = Rotation::<WorldSpace, WorldSpace>::from_axis_angle(
            Vector::Z,
            -std::f32::consts::FRAC_PI_2,
        ) * Rotation::<WorldSpace, WorldSpace>::from_axis_angle(
            Vector::Y,
            60.0_f32.to_radians(),
        );
        let true_sensor_t_pose = t_pose_rot * mount;
        let raw_t_pose = sensor_world_drift * true_sensor_t_pose;

        let mut manager = ResetsManager::default();
        let mut trackers = [
            ResetTracker {
                tracker_id: Some(1),
                bone: Some(Bone::Head),
                raw: RawRotation::from_wire_xyzw(
                    Rotation::<WorldSpace, WorldSpace>::IDENTITY.xyzw(),
                ),
                position: Some(Point::new(0.0, 1.65, 0.0)),
                status: TrackerStatus::Active(ActiveStatus::Ok),
                calibration: TrackerCalibration {
                    reliable_reference: true,
                    ..TrackerCalibration::default()
                },
                manual_mounting: Rotation::IDENTITY,
                is_hmd: true,
                yaw_smoothing: None,
                mounting_applied: false,
            },
            ResetTracker {
                tracker_id: Some(2),
                bone: Some(Bone::LeftLowerArm),
                raw: RawRotation::from_wire_xyzw(raw_standing.xyzw()),
                position: None,
                status: TrackerStatus::Active(ActiveStatus::Ok),
                calibration: TrackerCalibration::default(),
                manual_mounting: Rotation::IDENTITY,
                is_hmd: false,
                yaw_smoothing: None,
                mounting_applied: false,
            },
        ];

        manager.apply(at(0), &ResetKind::Full, &mut trackers);
        trackers[1].raw = RawRotation::from_wire_xyzw(raw_t_pose.xyzw());
        manager.apply(at(20), &ResetKind::MountingStep, &mut trackers);

        for i in 0..70 {
            let t = at(20 + i * 20);
            manager
                .step_mounting
                .observe_head(t, Point::new(0.0, 1.65, 0.0));
            manager.step_mounting.observe_tracker_acceleration(
                2,
                AccelerationSample {
                    at: t,
                    acceleration: Vector::ZERO,
                },
            );
            manager.advance(t, &mut trackers);
        }
        for ms in (1420..=5000).step_by(20) {
            let t = (ms - 1420) as f32 / 1000.0;
            let (sz, az) = smooth_step_kinematics(t, 1.0, -0.65);
            let a_world = Vector::<WorldSpace>::new(0.0, 0.0, az);
            let a_sensor: Vector<SensorSpace> = true_sensor_t_pose
                .inverse()
                .rotate_vector(a_world)
                .into_space();
            let a_cal = trackers[1]
                .calibration
                .world_acceleration(trackers[1].raw, 0.0, a_sensor);
            manager
                .step_mounting
                .observe_head(at(ms), Point::new(0.0, 1.65, sz));
            manager.step_mounting.observe_tracker_acceleration(
                2,
                AccelerationSample {
                    at: at(ms),
                    acceleration: a_cal,
                },
            );
            manager.advance(at(ms), &mut trackers);
            if manager.lifecycle() == crate::ResetLifecycle::Done {
                break;
            }
        }
        assert_eq!(manager.lifecycle(), crate::ResetLifecycle::Done);
        let calibrated_t_pose = trackers[1].calibration.calibrated(trackers[1].raw, 0.0);
        let expected: Rotation<slimevr_domain::BoneSpace, WorldSpace> = t_pose_rot.into_space();
        let err_deg = calibrated_t_pose.angle_between(expected).to_degrees();
        assert!(
            err_deg < 3.0,
            "T-pose step mounting must recover true arm orientation, got {err_deg:.2} deg error"
        );
    }

    #[test]
    fn step_mounting_raising_arms_into_t_pose_after_start_does_not_abort_or_corrupt_walk() {
        let chest = Bone::UpperChest;
        let left_arm = Bone::LeftLowerArm;
        let right_arm = Bone::RightLowerArm;
        let chest_rot: Rotation<WorldSpace, WorldSpace> =
            Rotation::from_euler_yxz(0.0, 20.0_f32.to_radians(), 0.0);
        let left_rot: Rotation<WorldSpace, WorldSpace> =
            Rotation::from_euler_yxz(0.0, -65.0_f32.to_radians(), 0.0);
        let right_rot: Rotation<WorldSpace, WorldSpace> =
            Rotation::from_euler_yxz(0.0, 110.0_f32.to_radians(), 0.0);

        let mut step = StepMounting::default();
        step.start(at(0));
        feed_warmup(
            &mut step,
            &[chest, left_arm, right_arm],
            Point::new(0.0, 1.65, 0.0),
        );

        // 1. User stands still (`Head` fixed) and raises both arms 90 deg laterally/upward into T-pose
        //    over 800 ms (~3.5 m/s^2 peak acceleration). Session MUST remain in `WaitingForMovement`
        //    rather than prematurely triggering `Recording` at 33.3% while standing in place.
        for ms in (1400..2200).step_by(20) {
            let t = (ms - 1400) as f32 / 1000.0;
            let (_, a_lat) = smooth_step_kinematics(t, 0.8, 0.55);
            let (_, a_up) = smooth_step_kinematics(t, 0.8, 0.55);
            step.observe_head(at(ms), Point::new(0.0, 1.65, 0.0));
            step.observe_acceleration(
                chest,
                AccelerationSample {
                    at: at(ms),
                    acceleration: Vector::ZERO,
                },
            );
            step.observe_acceleration(
                left_arm,
                AccelerationSample {
                    at: at(ms),
                    acceleration: left_rot.rotate_vector(Vector::new(-a_lat, a_up, 0.0)),
                },
            );
            step.observe_acceleration(
                right_arm,
                AccelerationSample {
                    at: at(ms),
                    acceleration: right_rot.rotate_vector(Vector::new(a_lat, a_up, 0.0)),
                },
            );
            step.advance(at(ms));
            assert_eq!(
                step.status(),
                StepMountingStatus::WaitingForMovement,
                "arm raise while HMD is stationary must not trigger Recording prematurely at {ms} ms"
            );
        }

        // 2. Immediately after raising arms (only 200 ms pause, while 600 ms preroll still holds the
        //    arm-raise tail and outstretched T-pose arms have realistic lateral/vertical wobble),
        //    user walks forward 0.65 m and stops -> must complete in `Done` with accurate mounting!
        for ms in (2200..=6200).step_by(20) {
            let t = (ms as f32 - 2400.0) / 1000.0;
            let (sz, az) = smooth_step_kinematics(t, 1.1, -0.65);
            let wobble = if (0.0..1.1).contains(&t) {
                0.45 * (t * 9.0).sin()
            } else {
                0.0
            };
            step.observe_head(at(ms), Point::new(0.0, 1.65, sz));
            step.observe_acceleration(
                chest,
                AccelerationSample {
                    at: at(ms),
                    acceleration: chest_rot.rotate_vector(Vector::new(0.0, 0.0, az)),
                },
            );
            step.observe_acceleration(
                left_arm,
                AccelerationSample {
                    at: at(ms),
                    acceleration: left_rot.rotate_vector(Vector::new(wobble, -0.5 * wobble, az)),
                },
            );
            step.observe_acceleration(
                right_arm,
                AccelerationSample {
                    at: at(ms),
                    acceleration: right_rot.rotate_vector(Vector::new(-wobble, 0.5 * wobble, az)),
                },
            );
            step.advance(at(ms));
            if step.status() == StepMountingStatus::Done {
                break;
            }
        }

        assert_eq!(step.status(), StepMountingStatus::Done);
        for (bone, expected_rot) in [
            (chest, chest_rot),
            (left_arm, left_rot),
            (right_arm, right_rot),
        ] {
            let res = step.result(bone).expect("solved bone in T-pose step");
            let got = res.heading_alignment.rotate_vector(Vector::Z);
            let exp = expected_rot.rotate_vector(Vector::Z);
            let mut diff = (got.0[0].atan2(got.0[2]) - exp.0[0].atan2(exp.0[2])).abs();
            if diff > std::f32::consts::PI {
                diff = std::f32::consts::TAU - diff;
            }
            assert!(
                diff.to_degrees() < 3.5,
                "{bone:?}: expected < 3.5 deg error after T-pose arm raise + walk, got {:.2} deg",
                diff.to_degrees()
            );
        }
    }

    #[test]
    fn step_mounting_t_pose_with_postural_head_sway_early_click_and_late_trailing_foot_succeeds() {
        let chest = Bone::UpperChest;
        let left_arm = Bone::LeftLowerArm;
        let right_arm = Bone::RightLowerArm;
        let lead_shin = Bone::RightLowerLeg;
        let trail_shin = Bone::LeftLowerLeg;
        let trail_foot = Bone::LeftFoot;

        let bones_and_yaws = [
            (chest, 18.0_f32.to_radians()),
            (left_arm, -70.0_f32.to_radians()),
            (right_arm, 125.0_f32.to_radians()),
            (lead_shin, -35.0_f32.to_radians()),
            (trail_shin, 42.0_f32.to_radians()),
            (trail_foot, -50.0_f32.to_radians()),
        ];

        let mut step = StepMounting::default();
        step.start(at(0));

        // 1. First 3 HMD frames right after clicking Start (`preroll.len() < 4`) with immediate
        //    controller-click / arm-lift acceleration must NOT prematurely trigger Recording.
        for ms in [0_u64, 20, 40] {
            step.observe_head(at(ms), Point::new(0.0, 1.65, 0.0));
            for &(bone, _) in &bones_and_yaws {
                let acc = if matches!(bone, Bone::LeftLowerArm | Bone::RightLowerArm) {
                    Vector::new(1.5, 2.0, 0.0)
                } else {
                    Vector::ZERO
                };
                step.observe_acceleration(
                    bone,
                    AccelerationSample {
                        at: at(ms),
                        acceleration: acc,
                    },
                );
            }
            step.advance(at(ms));
            assert_eq!(
                step.status(),
                StepMountingStatus::WaitingForMovement,
                "early click frames (< 4 head samples) must not trigger Recording at {ms} ms"
            );
        }

        for ms in (60..1400).step_by(20) {
            step.observe_head(at(ms), Point::new(0.0, 1.65, 0.0));
            for &(bone, _) in &bones_and_yaws {
                step.observe_acceleration(
                    bone,
                    AccelerationSample {
                        at: at(ms),
                        acceleration: Vector::ZERO,
                    },
                );
            }
        }

        // 2. User raises both arms into T-pose over 800 ms while HMD naturally sways ~4.5 cm
        //    horizontally (postural straightening). Must stay in `WaitingForMovement` (0% progress).
        for ms in (1400..2200).step_by(20) {
            let t = (ms - 1400) as f32 / 1000.0;
            let (sway_z, a_sway_z) = smooth_step_kinematics(t, 0.8, -0.042);
            let (sway_x, a_sway_x) = smooth_step_kinematics(t, 0.8, 0.015);
            let (_, a_lat) = smooth_step_kinematics(t, 0.8, 0.55);
            let (_, a_up) = smooth_step_kinematics(t, 0.8, 0.55);
            step.observe_head(at(ms), Point::new(sway_x, 1.65, sway_z));
            for &(bone, yaw) in &bones_and_yaws {
                let rot: Rotation<WorldSpace, WorldSpace> = Rotation::from_euler_yxz(0.0, yaw, 0.0);
                let world_acc = match bone {
                    Bone::UpperChest => Vector::new(a_sway_x, 0.0, a_sway_z),
                    Bone::LeftLowerArm => Vector::new(-a_lat + a_sway_x, a_up, a_sway_z),
                    Bone::RightLowerArm => Vector::new(a_lat + a_sway_x, a_up, a_sway_z),
                    _ => Vector::ZERO,
                };
                step.observe_acceleration(
                    bone,
                    AccelerationSample {
                        at: at(ms),
                        acceleration: rot.rotate_vector(world_acc),
                    },
                );
            }
            step.advance(at(ms));
            assert_eq!(
                step.status(),
                StepMountingStatus::WaitingForMovement,
                "4.5 cm postural HMD sway during T-pose arm raise must not trigger Recording at {ms} ms"
            );
        }

        // 3. Step-and-close stride in T-pose:
        //    - HMD & torso walk -0.68 m over [2400..3350 ms] (stopping at t_walk = 0.95 s).
        //    - T-pose arms translate with torso + realistic ±8 deg thorax counter-rotation on 0.60 m lever arm.
        //    - Trailing shin & foot swing -0.68 m over [2950..3750 ms], planting 400 ms AFTER HMD stopped!
        for ms in (2200..=6000).step_by(20) {
            let t_walk = (ms as f32 - 2400.0) / 1000.0;
            let (sz, az) = smooth_step_kinematics(t_walk, 0.95, -0.68);
            let (_, a_lead) = smooth_step_kinematics(t_walk, 0.65, -0.68);
            let (_, a_trail) = smooth_step_kinematics(t_walk - 0.55, 0.80, -0.68);
            let gait_yaw_acc = if (0.0..0.95).contains(&t_walk) {
                0.85 * (t_walk * std::f32::consts::TAU / 0.95).sin()
            } else {
                0.0
            };
            step.observe_head(at(ms), Point::new(0.015, 1.65, -0.042 + sz));
            for &(bone, yaw) in &bones_and_yaws {
                let rot: Rotation<WorldSpace, WorldSpace> = Rotation::from_euler_yxz(0.0, yaw, 0.0);
                let world_acc = match bone {
                    Bone::UpperChest => Vector::new(0.0, 0.0, az),
                    Bone::LeftLowerArm => Vector::new(0.0, 0.0, az + gait_yaw_acc),
                    Bone::RightLowerArm => Vector::new(0.0, 0.0, az - gait_yaw_acc),
                    Bone::RightLowerLeg => Vector::new(0.0, 0.0, a_lead),
                    Bone::LeftLowerLeg | Bone::LeftFoot => Vector::new(0.0, 0.0, a_trail),
                    _ => Vector::ZERO,
                };
                step.observe_acceleration(
                    bone,
                    AccelerationSample {
                        at: at(ms),
                        acceleration: rot.rotate_vector(world_acc),
                    },
                );
            }
            step.advance(at(ms));
            if step.status() == StepMountingStatus::Done {
                break;
            }
        }

        assert_eq!(step.status(), StepMountingStatus::Done);
        for &(bone, yaw) in &bones_and_yaws {
            let exp_rot: Rotation<WorldSpace, WorldSpace> = Rotation::from_euler_yxz(0.0, yaw, 0.0);
            let res = step.result(bone).expect("solved bone");
            let got = res.heading_alignment.rotate_vector(Vector::Z);
            let exp = exp_rot.rotate_vector(Vector::Z);
            let mut diff = (got.0[0].atan2(got.0[2]) - exp.0[0].atan2(exp.0[2])).abs();
            if diff > std::f32::consts::PI {
                diff = std::f32::consts::TAU - diff;
            }
            assert!(
                diff.to_degrees() < 4.0,
                "{bone:?}: expected < 4 deg error, got {:.2} deg",
                diff.to_degrees()
            );
        }
    }

    #[test]
    fn step_mounting_handles_500hz_burst_coalesced_preroll_pre_walk_blip_and_multistep_cautious_t_pose()
     {
        let chest = Bone::UpperChest;
        let left_arm = Bone::LeftLowerArm;
        let right_arm = Bone::RightLowerArm;
        let lead_shin = Bone::RightLowerLeg;
        let trail_shin = Bone::LeftLowerLeg;
        let trail_foot = Bone::LeftFoot;

        let bones_and_yaws = [
            (chest, -22.0_f32.to_radians()),
            (left_arm, 78.0_f32.to_radians()),
            (right_arm, -135.0_f32.to_radians()),
            (lead_shin, 30.0_f32.to_radians()),
            (trail_shin, -48.0_f32.to_radians()),
            (trail_foot, 55.0_f32.to_radians()),
        ];

        let mut step = StepMounting::default();
        step.start(at(0));

        // 1. Coalesced startup burst of 20 HMD frames all stamped within 20 ms (< 40 ms minimum
        //    preroll span) right after clicking Start must NOT prematurely trigger Recording.
        for i in 0..20_u64 {
            let t_burst = MonoTime::from_elapsed(Duration::from_micros(i * 50));
            step.observe_head(t_burst, Point::new(0.0, 1.55, -0.006 * i as f32));
        }
        for &(bone, _) in &bones_and_yaws {
            step.observe_acceleration(
                bone,
                AccelerationSample {
                    at: at(10),
                    acceleration: Vector::new(1.5, 2.0, 0.0),
                },
            );
        }
        step.advance(at(10));
        assert_eq!(
            step.status(),
            StepMountingStatus::WaitingForMovement,
            "single <40 ms IPC burst must not prematurely enter Recording"
        );

        // Warmup Movement filter with 500 Hz burst-coalesced HMD batches (20 HMD updates arriving
        // every 20 ms within a 95 µs socket-drain burst, including duplicate timestamps).
        for ms in (20..1400).step_by(20) {
            for b in 0..20_u64 {
                let ts = MonoTime::from_elapsed(
                    Duration::from_millis(ms) + Duration::from_micros((b / 2) * 10),
                );
                step.observe_head(ts, Point::new(0.0, 1.55, 0.0));
            }
            for &(bone, _) in &bones_and_yaws {
                step.observe_acceleration(
                    bone,
                    AccelerationSample {
                        at: at(ms),
                        acceleration: Vector::ZERO,
                    },
                );
            }
        }

        // 2. Pre-walk micro-blip (11 cm lateral sway over [1400..1650 ms]) followed by a 250 ms
        //    standstill rest valley ([1650..1900 ms]), then a cautious 2.5-step (1.55 m over 2.4 s)
        //    T-pose walk with 28% IMU scale drift (`seg_error > 0.42 m`) and thorax yaw oscillation
        //    (`seg_rho` in 0.48..0.58) while HMD poses arrive in 20-sample IPC bursts!
        let mut entered_recording = false;
        for ms in (1400..=8500).step_by(20) {
            let t_blip = (ms as f32 - 1400.0) / 1000.0;
            let (blip_x, _) = smooth_step_kinematics(t_blip, 0.25, 0.11);

            let t_walk = (ms as f32 - 1900.0) / 1000.0;
            let (sz, az) = smooth_step_kinematics(t_walk, 2.40, -1.55);
            // 36% double-integration over-estimation (`> 0.42 m` error, above old 0.35/0.40 m caps).
            let scale_drift = 1.36_f32;
            let (_, a_lead) = smooth_step_kinematics(t_walk, 2.15, -1.55 * 1.35);
            let (_, a_trail) = smooth_step_kinematics(t_walk - 0.30, 2.25, -1.55 * 1.35);
            // Full-cycle thorax gait yaw counter-rotation on 0.60 m outstretched T-pose arms
            // plus subtle lateral arm wobble (`seg_rho ~ 0.52`, `linearity >= 0.85`, `v_end == 0`).
            let (yaw_osc, lat_wobble) = if (0.0..2.40).contains(&t_walk) {
                let cycle = t_walk * std::f32::consts::TAU / 2.40;
                (1.45 * (3.0 * cycle).sin(), 0.25 * (2.0 * cycle).sin())
            } else {
                (0.0, 0.0)
            };

            // Deliver 20 burst-coalesced HMD samples within 95 µs at `ms`.
            for b in 0..20_u64 {
                let ts = MonoTime::from_elapsed(
                    Duration::from_millis(ms) + Duration::from_micros(b * 5),
                );
                step.observe_head(ts, Point::new(blip_x, 1.55, sz));
            }

            for &(bone, yaw) in &bones_and_yaws {
                let rot: Rotation<WorldSpace, WorldSpace> = Rotation::from_euler_yxz(0.0, yaw, 0.0);
                let world_acc = if t_walk < 0.0 {
                    Vector::ZERO
                } else {
                    match bone {
                        Bone::UpperChest => Vector::new(0.0, 0.0, az * scale_drift),
                        Bone::LeftLowerArm => {
                            Vector::new(lat_wobble, 0.0, az * scale_drift + yaw_osc)
                        }
                        Bone::RightLowerArm => {
                            Vector::new(-lat_wobble, 0.0, az * scale_drift - yaw_osc)
                        }
                        Bone::RightLowerLeg => Vector::new(0.0, 0.0, a_lead),
                        Bone::LeftLowerLeg | Bone::LeftFoot => Vector::new(0.0, 0.0, a_trail),
                        _ => Vector::ZERO,
                    }
                };
                step.observe_acceleration(
                    bone,
                    AccelerationSample {
                        at: at(ms),
                        acceleration: rot.rotate_vector(world_acc),
                    },
                );
            }
            step.advance(at(ms));
            if step.status() == StepMountingStatus::Recording {
                entered_recording = true;
            }
            if step.status() == StepMountingStatus::Done {
                break;
            }
        }

        assert!(
            entered_recording,
            "burst-coalesced 500 Hz HMD stream must enter Recording when user walks"
        );
        assert_eq!(
            step.status(),
            StepMountingStatus::Done,
            "multi-step cautious T-pose walk with 0.43 m IMU scale drift must succeed"
        );
        // Pre-walk 11 cm lateral blip must have been trimmed from `total_head_path_metres`.
        assert!(
            (step.total_head_path_metres - 1.55).abs() < 0.06,
            "expected trimmed head path ~1.55 m (excluding 0.11 m pre-walk blip), got {:.3} m",
            step.total_head_path_metres
        );
        for &(bone, yaw) in &bones_and_yaws {
            let exp_rot: Rotation<WorldSpace, WorldSpace> = Rotation::from_euler_yxz(0.0, yaw, 0.0);
            let res = step.result(bone).expect("solved bone");
            let min_exercised_err = if bone == Bone::LeftLowerArm {
                0.19 // > old ARM_SWING_MAX_ERROR_METRES (0.18 m)
            } else if uses_velocity_procrustes(bone) {
                0.40 // > old MAX_SEGMENT_ERROR_METRES (0.40 m)
            } else {
                0.35 // > old LIMB_MAX_ERROR_METRES (0.35 m)
            };
            assert!(
                res.error_metres > min_exercised_err,
                "{bone:?}: test must exercise error > {min_exercised_err:.2} m cap, got {:.3} m",
                res.error_metres
            );
            let got = res.heading_alignment.rotate_vector(Vector::Z);
            let exp = exp_rot.rotate_vector(Vector::Z);
            let mut diff = (got.0[0].atan2(got.0[2]) - exp.0[0].atan2(exp.0[2])).abs();
            if diff > std::f32::consts::PI {
                diff = std::f32::consts::TAU - diff;
            }
            assert!(
                diff.to_degrees() < 4.0,
                "{bone:?}: expected < 4 deg error, got {:.2} deg",
                diff.to_degrees()
            );
        }
    }

    #[test]
    fn step_mounting_t_pose_premature_recording_on_arm_raise_sway_recovers_paused_and_continuous_walk()
     {
        let bones_and_yaws = [
            (Bone::UpperChest, 24.0_f32.to_radians()),
            (Bone::LeftLowerArm, -72.0_f32.to_radians()),
            (Bone::RightLowerArm, 118.0_f32.to_radians()),
            (Bone::LeftLowerLeg, 36.0_f32.to_radians()),
        ];

        // Subcase 1: User clicks Start, raises both arms 90° (`±0.52 m` lateral, `+0.48 m` vertical)
        // while rocking HMD `-0.11 m` forward and `+0.06 m` back (`net = 0.05 m`, `path = 0.17 m`),
        // triggering `Recording` (33.3% progress bar), pauses 500 ms in T-pose, and then walks 0.75 m.
        let mut paused = StepMounting::default();
        paused.start(at(0));
        for ms in (0..600).step_by(20) {
            paused.observe_head(at(ms), Point::new(0.0, 1.65, 0.0));
            for &(bone, _) in &bones_and_yaws {
                paused.observe_acceleration(
                    bone,
                    AccelerationSample {
                        at: at(ms),
                        acceleration: Vector::ZERO,
                    },
                );
            }
        }
        let mut triggered_during_raise = false;
        for ms in (600..=2_200).step_by(20) {
            let t = (ms - 600) as f32 / 1000.0;
            let (sz1, az1) = smooth_step_kinematics(t, 0.45, -0.11);
            let (sz2, az2) = smooth_step_kinematics(t - 0.45, 0.45, 0.06);
            let (_, a_lat) = smooth_step_kinematics(t, 0.75, 0.52);
            let (_, a_up) = smooth_step_kinematics(t, 0.75, 0.48);
            paused.observe_head(at(ms), Point::new(0.0, 1.65, sz1 + sz2));
            for &(bone, yaw) in &bones_and_yaws {
                let rot: Rotation<WorldSpace, WorldSpace> = Rotation::from_euler_yxz(0.0, yaw, 0.0);
                let world_acc = match bone {
                    Bone::UpperChest => Vector::new(0.0, 0.0, az1 + az2),
                    Bone::LeftLowerArm => Vector::new(-a_lat, a_up, az1 + az2),
                    Bone::RightLowerArm => Vector::new(a_lat, a_up, az1 + az2),
                    _ => Vector::ZERO,
                };
                paused.observe_acceleration(
                    bone,
                    AccelerationSample {
                        at: at(ms),
                        acceleration: rot.rotate_vector(world_acc),
                    },
                );
            }
            paused.advance(at(ms));
            if paused.status() == StepMountingStatus::Recording {
                triggered_during_raise = true;
            }
        }
        assert!(
            triggered_during_raise,
            "11 cm HMD sway during T-pose arm raise must exercise premature Recording trigger"
        );
        assert_eq!(
            paused.status(),
            StepMountingStatus::WaitingForMovement,
            "in-place T-pose arm raise (< 18 cm net walk) must return to WaitingForMovement cleanly"
        );

        for ms in (2_220..=5_200).step_by(20) {
            let t = (ms - 2_220) as f32 / 1000.0;
            let (sz, az) = smooth_step_kinematics(t, 1.15, -0.75);
            paused.observe_head(at(ms), Point::new(0.0, 1.65, -0.05 + sz));
            for &(bone, yaw) in &bones_and_yaws {
                let rot: Rotation<WorldSpace, WorldSpace> = Rotation::from_euler_yxz(0.0, yaw, 0.0);
                paused.observe_acceleration(
                    bone,
                    AccelerationSample {
                        at: at(ms),
                        acceleration: rot.rotate_vector(Vector::new(0.0, 0.0, az)),
                    },
                );
            }
            paused.advance(at(ms));
            if paused.status() == StepMountingStatus::Done {
                break;
            }
        }
        assert_eq!(paused.status(), StepMountingStatus::Done);

        // Subcase 2: Continuous arm-raise into walk with ZERO pause — user lifts both arms 90°
        // (`t = 0.6..1.35 s`) and begins walking `-0.95 m` forward at `t = 0.95..2.35 s` inside
        // a single continuous `Recording` segment.
        let mut cont = StepMounting::default();
        cont.start(at(0));
        for ms in (0..600).step_by(20) {
            cont.observe_head(at(ms), Point::new(0.0, 1.65, 0.0));
            for &(bone, _) in &bones_and_yaws {
                cont.observe_acceleration(
                    bone,
                    AccelerationSample {
                        at: at(ms),
                        acceleration: Vector::ZERO,
                    },
                );
            }
        }
        for ms in (600..=4_200).step_by(20) {
            let t_raise = (ms as f32 - 600.0) / 1000.0;
            let t_walk = (ms as f32 - 950.0) / 1000.0;
            let (sway_z, a_sway_z) = smooth_step_kinematics(t_raise, 0.60, -0.09);
            let (_, a_lat) = smooth_step_kinematics(t_raise, 0.75, 0.52);
            let (_, a_up) = smooth_step_kinematics(t_raise, 0.75, 0.48);
            let (walk_z, a_walk_z) = smooth_step_kinematics(t_walk, 1.40, -0.95);
            cont.observe_head(at(ms), Point::new(0.0, 1.65, sway_z + walk_z));
            for &(bone, yaw) in &bones_and_yaws {
                let rot: Rotation<WorldSpace, WorldSpace> = Rotation::from_euler_yxz(0.0, yaw, 0.0);
                let world_acc = match bone {
                    Bone::UpperChest => Vector::new(0.0, 0.0, a_sway_z + a_walk_z),
                    Bone::LeftLowerArm => Vector::new(-a_lat, a_up, a_sway_z + a_walk_z),
                    Bone::RightLowerArm => Vector::new(a_lat, a_up, a_sway_z + a_walk_z),
                    _ => Vector::new(0.0, 0.0, a_walk_z),
                };
                cont.observe_acceleration(
                    bone,
                    AccelerationSample {
                        at: at(ms),
                        acceleration: rot.rotate_vector(world_acc),
                    },
                );
            }
            cont.advance(at(ms));
            if cont.status() == StepMountingStatus::Done {
                break;
            }
        }
        assert_eq!(
            cont.status(),
            StepMountingStatus::Done,
            "continuous T-pose arm lift overlapping walk onset must finish in Done"
        );
        for &(bone, yaw) in &bones_and_yaws {
            let exp_rot: Rotation<WorldSpace, WorldSpace> = Rotation::from_euler_yxz(0.0, yaw, 0.0);
            for (label, session) in [("paused", &paused), ("continuous", &cont)] {
                let res = session.result(bone).expect("solved bone");
                let got = res.heading_alignment.rotate_vector(Vector::Z);
                let exp = exp_rot.rotate_vector(Vector::Z);
                let mut diff = (got.0[0].atan2(got.0[2]) - exp.0[0].atan2(exp.0[2])).abs();
                if diff > std::f32::consts::PI {
                    diff = std::f32::consts::TAU - diff;
                }
                assert!(
                    diff.to_degrees() < 4.0,
                    "{label} {bone:?}: expected < 4 deg error, got {:.2} deg",
                    diff.to_degrees()
                );
            }
        }
    }

    #[test]
    fn step_mounting_rejects_full_stride_t_pose_arm_raise_and_recovers_on_follow_up_step() {
        let bones_and_yaws = [
            (Bone::UpperChest, 24.0_f32.to_radians()),
            (Bone::LeftLowerArm, -72.0_f32.to_radians()),
            (Bone::RightLowerArm, 118.0_f32.to_radians()),
            (Bone::LeftLowerLeg, 36.0_f32.to_radians()),
        ];

        // Test both normal-speed (`1.30 s`, `|v_y| > 0.35 m/s`) and slow (`2.20 s`, `|v_y| < 0.35 m/s`)
        // simultaneous arm-raises spanning the ENTIRE `1.20 m` forward walk (`< 0.30 m` remaining after lift).
        for stride_secs in [1.30_f32, 2.20_f32] {
            let mut step = StepMounting::default();
            step.start(at(0));
            for ms in (0..600).step_by(20) {
                step.observe_head(at(ms), Point::new(0.0, 1.65, 0.0));
                for &(bone, _) in &bones_and_yaws {
                    step.observe_acceleration(
                        bone,
                        AccelerationSample {
                            at: at(ms),
                            acceleration: Vector::ZERO,
                        },
                    );
                }
            }

            let mut t_ms = 600_u64;
            let step1_end_ms = 600 + (stride_secs * 1000.0) as u64 + 1400;
            while t_ms <= step1_end_ms {
                let t = (t_ms - 600) as f32 / 1000.0;
                let (walk_z, a_walk_z) = smooth_step_kinematics(t, stride_secs, -1.20);
                let (_, a_lat) = smooth_step_kinematics(t, stride_secs, 0.52);
                let (_, a_up) = smooth_step_kinematics(t, stride_secs, 0.48);
                step.observe_head(at(t_ms), Point::new(0.0, 1.65, walk_z));
                for &(bone, yaw) in &bones_and_yaws {
                    let rot: Rotation<WorldSpace, WorldSpace> =
                        Rotation::from_euler_yxz(0.0, yaw, 0.0);
                    let world_acc = match bone {
                        Bone::LeftLowerArm => Vector::new(-a_lat, a_up, a_walk_z),
                        Bone::RightLowerArm => Vector::new(a_lat, a_up, a_walk_z),
                        _ => Vector::new(0.0, 0.0, a_walk_z),
                    };
                    step.observe_acceleration(
                        bone,
                        AccelerationSample {
                            at: at(t_ms),
                            acceleration: rot.rotate_vector(world_acc),
                        },
                    );
                }
                step.advance(at(t_ms));
                t_ms += 20;
                if step.status() == StepMountingStatus::NeedMoreMovement {
                    break;
                }
            }
            assert_eq!(
                step.status(),
                StepMountingStatus::NeedMoreMovement,
                "full-stride synchronous arm raise (stride_secs={stride_secs}) must prompt NeedMoreMovement instead of accepting ±23.4 deg corrupted arm alignment"
            );

            // Brief stationary hold in T-pose followed by one clean step completes `Done` with < 3 deg error.
            let step2_start_ms = t_ms + 300;
            while t_ms < step2_start_ms {
                step.observe_head(at(t_ms), Point::new(0.0, 1.65, -1.20));
                for &(bone, _) in &bones_and_yaws {
                    step.observe_acceleration(
                        bone,
                        AccelerationSample {
                            at: at(t_ms),
                            acceleration: Vector::ZERO,
                        },
                    );
                }
                step.advance(at(t_ms));
                t_ms += 20;
            }
            while t_ms <= step2_start_ms + 3500 {
                let t = (t_ms - step2_start_ms) as f32 / 1000.0;
                let (walk_z, a_walk_z) = smooth_step_kinematics(t, 1.10, -0.70);
                step.observe_head(at(t_ms), Point::new(0.0, 1.65, -1.20 + walk_z));
                for &(bone, yaw) in &bones_and_yaws {
                    let rot: Rotation<WorldSpace, WorldSpace> =
                        Rotation::from_euler_yxz(0.0, yaw, 0.0);
                    step.observe_acceleration(
                        bone,
                        AccelerationSample {
                            at: at(t_ms),
                            acceleration: rot.rotate_vector(Vector::new(0.0, 0.0, a_walk_z)),
                        },
                    );
                }
                step.advance(at(t_ms));
                t_ms += 20;
                if step.status() == StepMountingStatus::Done {
                    break;
                }
            }
            assert_eq!(step.status(), StepMountingStatus::Done);
            for &(bone, yaw) in &bones_and_yaws {
                let exp_rot: Rotation<WorldSpace, WorldSpace> =
                    Rotation::from_euler_yxz(0.0, yaw, 0.0);
                let res = step.result(bone).expect("solved bone");
                let got = res.heading_alignment.rotate_vector(Vector::Z);
                let exp = exp_rot.rotate_vector(Vector::Z);
                let mut diff = (got.0[0].atan2(got.0[2]) - exp.0[0].atan2(exp.0[2])).abs();
                if diff > std::f32::consts::PI {
                    diff = std::f32::consts::TAU - diff;
                }
                assert!(
                    diff.to_degrees() < 3.0,
                    "{bone:?} (stride_secs={stride_secs}): expected < 3 deg error, got {:.2} deg",
                    diff.to_degrees()
                );
            }
        }
    }

    #[test]
    fn step_mounting_rejects_pre_walk_inflection_arm_raise_spanning_stride_even_past_600ms_lead_in()
    {
        let bones_and_yaws = [
            (Bone::UpperChest, 24.0_f32.to_radians()),
            (Bone::LeftLowerArm, -72.0_f32.to_radians()),
            (Bone::RightLowerArm, 118.0_f32.to_radians()),
            (Bone::LeftLowerLeg, 36.0_f32.to_radians()),
        ];

        // User stands still for 800 ms, begins a smooth 2.0 s T-pose arm raise at `t = 800 ms`
        // (`|a_max| < 1.0 m/s^2`), and starts walking `-1.20 m` at `t = 1550 ms` (750 ms into the
        // arm raise, > 600 ms head pre-roll AND right near the arm lift's midpoint inflection
        // `a(w0) ~ 0`, with lateral abduction opening during `[1500..2800 ms]`).
        // Must reject the unseparated arm segment (`NeedMoreMovement`) rather than slicing at `w0`
        // and accepting ~20 deg corrupted arm mounting!
        let mut step = StepMounting::default();
        step.start(at(0));
        for ms in (0..800).step_by(20) {
            step.observe_head(at(ms), Point::new(0.0, 1.65, 0.0));
            for &(bone, _) in &bones_and_yaws {
                step.observe_acceleration(
                    bone,
                    AccelerationSample {
                        at: at(ms),
                        acceleration: Vector::ZERO,
                    },
                );
            }
        }

        let mut t_ms = 800_u64;
        while t_ms <= 4_200 {
            let t_up = (t_ms as f32 - 800.0) / 1000.0;
            let t_lat = (t_ms as f32 - 1500.0) / 1000.0;
            let t_walk = (t_ms as f32 - 1550.0) / 1000.0;
            let (_, a_up) = smooth_step_kinematics(t_up, 2.00, 0.48);
            let (_, a_lat) = smooth_step_kinematics(t_lat, 1.35, 0.52);
            let (walk_z, a_walk_z) = smooth_step_kinematics(t_walk, 1.40, -1.20);
            step.observe_head(at(t_ms), Point::new(0.0, 1.65, walk_z));
            for &(bone, yaw) in &bones_and_yaws {
                let rot: Rotation<WorldSpace, WorldSpace> = Rotation::from_euler_yxz(0.0, yaw, 0.0);
                let world_acc = match bone {
                    Bone::LeftLowerArm => Vector::new(-a_lat, a_up, a_walk_z),
                    Bone::RightLowerArm => Vector::new(a_lat, a_up, a_walk_z),
                    _ => Vector::new(0.0, 0.0, a_walk_z),
                };
                step.observe_acceleration(
                    bone,
                    AccelerationSample {
                        at: at(t_ms),
                        acceleration: rot.rotate_vector(world_acc),
                    },
                );
            }
            step.advance(at(t_ms));
            t_ms += 20;
            if step.status() == StepMountingStatus::NeedMoreMovement {
                break;
            }
        }
        assert_eq!(
            step.status(),
            StepMountingStatus::NeedMoreMovement,
            "750 ms pre-walk inflection-point T-pose arm raise spanning stride must prompt NeedMoreMovement"
        );

        // Follow-up clean T-pose step completes `Done` with < 3 deg error on all bones.
        let step2_start = t_ms + 300;
        while t_ms < step2_start {
            step.observe_head(at(t_ms), Point::new(0.0, 1.65, -1.20));
            for &(bone, _) in &bones_and_yaws {
                step.observe_acceleration(
                    bone,
                    AccelerationSample {
                        at: at(t_ms),
                        acceleration: Vector::ZERO,
                    },
                );
            }
            step.advance(at(t_ms));
            t_ms += 20;
        }
        while t_ms <= step2_start + 3_200 {
            let t = (t_ms - step2_start) as f32 / 1000.0;
            let (walk_z, a_walk_z) = smooth_step_kinematics(t, 1.10, -0.72);
            step.observe_head(at(t_ms), Point::new(0.0, 1.65, -1.20 + walk_z));
            for &(bone, yaw) in &bones_and_yaws {
                let rot: Rotation<WorldSpace, WorldSpace> = Rotation::from_euler_yxz(0.0, yaw, 0.0);
                step.observe_acceleration(
                    bone,
                    AccelerationSample {
                        at: at(t_ms),
                        acceleration: rot.rotate_vector(Vector::new(0.0, 0.0, a_walk_z)),
                    },
                );
            }
            step.advance(at(t_ms));
            t_ms += 20;
            if step.status() == StepMountingStatus::Done {
                break;
            }
        }
        assert_eq!(step.status(), StepMountingStatus::Done);
        for &(bone, yaw) in &bones_and_yaws {
            let exp_rot: Rotation<WorldSpace, WorldSpace> = Rotation::from_euler_yxz(0.0, yaw, 0.0);
            let res = step.result(bone).expect("solved bone");
            let got = res.heading_alignment.rotate_vector(Vector::Z);
            let exp = exp_rot.rotate_vector(Vector::Z);
            let mut diff = (got.0[0].atan2(got.0[2]) - exp.0[0].atan2(exp.0[2])).abs();
            if diff > std::f32::consts::PI {
                diff = std::f32::consts::TAU - diff;
            }
            assert!(
                diff.to_degrees() < 3.0,
                "{bone:?}: expected < 3 deg error, got {:.2} deg",
                diff.to_degrees()
            );
        }
    }
}
