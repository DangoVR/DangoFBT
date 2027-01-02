use std::collections::VecDeque;
use std::time::Duration;

use dangofbt_domain::{
    BONE_COUNT, Bone, BoneRegion, BoneSpace, Metres, MonoTime, Point, Rotation, Vector, WorldSpace,
};

mod diagnostics;
mod functional;
mod quick_measure;
mod session;
mod sides;
mod window;

pub use diagnostics::{StepAxisReport, StepMotionWindow};
pub use quick_measure::{
    ARM_MEASURE_MAX_ASYMMETRY_M, ARM_MEASURE_MAX_REACH_M, ARM_MEASURE_MAX_SPREAD_M,
    ARM_MEASURE_MIN_REACH_M, ARM_MEASURE_WARN_ASYMMETRY_M, ARM_MEASURE_WARN_LEVEL_M,
    ARM_MEASURE_WARN_SPREAD_M, ArmMeasureError, ArmMeasureInspection, ArmMeasureIssue,
    ArmMeasureMode, ArmMeasurePose, ArmMeasureResult, ArmPoseSample, QUICK_MEASURE_MAX_SPREAD_M,
    QUICK_MEASURE_MAX_TILT_DEG, QUICK_MEASURE_WARN_SPREAD_M, QUICK_MEASURE_WARN_TILT_DEG,
    QuickMeasureError, QuickMeasureResult, QuickMeasureSample, evaluate_arm_length_samples,
    evaluate_arm_measure_poses, evaluate_quick_leg_measure, inspect_arm_length_from_pose,
    inspect_arm_pose, quick_measure_tilt_deg,
};
use window::{Movement, StepPose};

/// One position/orientation pair from the headset.
#[derive(Debug, Clone, Copy)]
pub struct HeightObservation {
    pub position: Point<WorldSpace>,
    pub rotation: Rotation<BoneSpace, WorldSpace>,
}

/// Current instruction or terminal outcome of a height calibration.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, bincode::Encode, bincode::Decode)]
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

#[derive(Debug, Default, Clone, bincode::Encode, bincode::Decode)]
struct Stability {
    filtered: Option<f32>,
    energy: f32,
    since: Option<MonoTime>,
    last: Option<MonoTime>,
}

impl Stability {
    fn update(&mut self, at: MonoTime, y: f32, threshold: f32) -> Duration {
        if self.last.and_then(|last| at.checked_since(last)) > Some(Duration::from_millis(100)) {
            *self = Self::default();
        }
        self.last = Some(at);
        let previous = self.filtered.unwrap_or(y);
        let filtered = previous + 0.1 * (y - previous);
        self.filtered = Some(filtered);
        self.energy = 0.9 * self.energy + 0.1 * (y - filtered).powi(2);
        if self.energy > threshold * threshold {
            *self = Self::default();
            return Duration::ZERO;
        }
        let since = *self.since.get_or_insert(at);
        at.checked_since(since).unwrap_or_default()
    }
}

/// Floor and eye-height calibration driven by externally sampled observations and monotonic time.
#[derive(Debug, Default, Clone, bincode::Encode, bincode::Decode)]
pub struct HeightCalibration {
    status: HeightCalibrationStatus,
    started: Option<MonoTime>,
    paused_at: Option<MonoTime>,
    resumed_at: MonoTime,
    controllers: [Stability; 2],
    upward: [bool; 2],
    floor_reference: Option<Metres>,
    floor_at: Option<MonoTime>,
    last_head_sample: Option<MonoTime>,
    floor: Option<f32>,
    floor_controller_origin_y: Option<f32>,
    floor_controller_forward_y: Option<f32>,
    height: f32,
    stability: Stability,
}

impl HeightCalibration {
    /// Source period for the headset and controller snapshots.
    pub const SAMPLE_INTERVAL: Duration = Duration::from_millis(16);

    /// Starts a new measurement from the floor phase.
    pub fn start(&mut self, at: MonoTime, floor_reference: Option<Metres>) {
        *self = Self {
            status: HeightCalibrationStatus::RecordingFloor,
            started: Some(at),
            floor_reference,
            ..Self::default()
        };
    }

    /// Discards the current session and its preview height.
    pub fn cancel(&mut self) {
        *self = Self::default();
    }

    pub fn paused(&self) -> bool {
        self.paused_at.is_some()
    }

    pub fn set_paused(&mut self, at: MonoTime, paused: bool) {
        if self.started.is_none() || paused == self.paused() {
            return;
        }
        if paused {
            self.paused_at = Some(at);
        } else if let Some(start) = self.paused_at.take() {
            let gap = at.checked_since(start).unwrap_or_default();
            for time in [&mut self.started, &mut self.floor_at]
                .into_iter()
                .flatten()
            {
                *time = MonoTime::from_elapsed(time.as_duration() + gap);
            }
            self.resumed_at = at;
            self.controllers = Default::default();
            self.upward = [false; 2];
            self.last_head_sample = None;
            self.stability = Stability::default();
        }
    }

    /// Reports timeout even if no positioning samples are arriving.
    pub fn advance(&mut self, at: MonoTime) {
        if self.paused() {
            return;
        }
        if self.started.and_then(|start| at.checked_since(start)) >= Some(Duration::from_secs(30)) {
            self.status = HeightCalibrationStatus::ErrorTimeout;
            self.started = None;
        }
    }

    /// Raw tracking origin in metres, before wrist offsets. Each hand has its own dwell.
    pub fn observe_controller(&mut self, at: MonoTime, side: usize, y: f32, forward_y: f32) {
        use HeightCalibrationStatus::*;
        self.advance(at);
        if self.paused()
            || at < self.resumed_at
            || !matches!(self.status, RecordingFloor | WaitingForControllerPitch)
            || self.started.is_none_or(|start| at < start)
        {
            return;
        }
        let Some(window) = self.controllers.get_mut(side) else {
            return;
        };
        if window.last.is_some_and(|prev| {
            at.checked_since(prev)
                .is_none_or(|dt| dt < Self::SAMPLE_INTERVAL)
        }) {
            return;
        }
        // Full resets infer the floor from eye height; never extend the gate to desk height.
        const MAX_ORIGIN: f32 = 0.18;
        let reference = self
            .floor_reference
            .map(|level| level.0)
            .filter(|&level| level.abs() <= 0.25)
            .unwrap_or(0.0);
        let near_floor =
            y.is_finite() && (y <= MAX_ORIGIN || (reference..=reference + MAX_ORIGIN).contains(&y));
        // Only reject near-vertical, tip-up devices. The wrist may have a different pitch.
        self.upward[side] = near_floor && forward_y > 70.0_f32.to_radians().sin();
        if !near_floor || self.upward[side] {
            *window = Stability {
                last: Some(at),
                ..Stability::default()
            };
            let other = 1 - side;
            let recent = self.controllers[other]
                .last
                .and_then(|last| at.checked_since(last))
                .is_some_and(|age| age <= Duration::from_millis(100));
            self.status = if recent && self.controllers[other].since.is_some() {
                RecordingFloor
            } else if self.upward[side] || (recent && self.upward[other]) {
                WaitingForControllerPitch
            } else {
                RecordingFloor
            };
            return;
        }
        self.status = RecordingFloor;
        if window.update(at, y, 0.010) >= Duration::from_millis(300) {
            let origin = window.filtered.unwrap_or(y);
            // Prefer tracking-space zero over a large reset offset when the grip fits both.
            let floor = if origin <= MAX_ORIGIN && reference.abs() > 0.05 {
                0.0
            } else {
                reference
            };
            self.floor = Some(floor.min(origin));
            self.floor_controller_origin_y = Some(origin);
            self.floor_controller_forward_y = Some(forward_y);
            self.floor_at = Some(at);
            self.status = WaitingForRise;
        }
    }

    /// Accepts the positional headset's snapshot at the source period.
    pub fn observe_head(&mut self, at: MonoTime, sample: HeightObservation) {
        use HeightCalibrationStatus::*;
        self.advance(at);
        if self.paused()
            || at < self.resumed_at
            || !matches!(
                self.status,
                WaitingForRise | WaitingForForwardLook | RecordingHeight
            )
        {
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
        let since_floor = self.floor_at.and_then(|t| at.checked_since(t));
        if since_floor < Some(Duration::from_secs(3)) || height <= 1.18 {
            self.status = WaitingForRise;
            self.stability = Stability::default();
        } else if sample.rotation.rotate_vector(Vector::Y).0[1] < 0.965_925_8 {
            self.status = WaitingForForwardLook;
            self.stability = Stability::default();
        } else {
            self.status = RecordingHeight;
            if self.stability.update(at, height, 0.003) >= Duration::from_secs(1) {
                self.height = self.stability.filtered.unwrap_or(height);
                self.status = if self.height < 1.3 {
                    ErrorTooSmall
                } else if self.height > 2.0 {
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

    /// Raw controller origin Y recorded during the floor dwell, in metres.
    pub const fn floor_controller_origin_y(&self) -> Option<f32> {
        self.floor_controller_origin_y
    }

    /// Controller forward-axis Y component recorded during the floor dwell.
    pub const fn floor_controller_forward_y(&self) -> Option<f32> {
        self.floor_controller_forward_y
    }
}

/// Algorithm used by Step Mounting calibration.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, bincode::Encode, bincode::Decode)]
pub enum StepMountingAlgorithm {
    /// Rest-to-rest translation with functional rotation axes and directed recovery.
    #[default]
    Enhanced,
    /// One settled forward stride, without retries or directed recovery.
    Quick,
    /// Upstream endpoint double-integrated displacement over a fixed >= 3 s recording window.
    Classic,
}

/// Step Mounting state as shown to the user.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, bincode::Encode, bincode::Decode)]
pub enum StepMountingStatus {
    #[default]
    None,
    WaitingForMovement,
    Recording,
    NeedMoreMovement,
    Processing,
    Done,
    Partial,
    ErrorHeadTracking,
    ErrorNoData,
    ErrorThresholdExceeded,
    ErrorTimeout,
}

pub use dangofbt_domain::StepMotion;

#[derive(Debug, Clone, Copy, PartialEq, Eq, bincode::Encode, bincode::Decode)]
pub enum StepIssue {
    Pending,
    Missing,
    Gap,
    Moving,
    Weak,
    Inconsistent,
    Ready,
    ReadyEstimate,
    Applied,
    AppliedEstimate,
    Unavailable,
}

/// Both ready states are provisional until the live tracker accepts the alignment.
#[derive(Debug, Clone, Copy, PartialEq, Eq, bincode::Encode, bincode::Decode)]
pub struct StepProgress {
    pub algorithm: StepMountingAlgorithm,
    pub motion: StepMotion,
    pub retry: u8,
    pub prepare_seconds: u8,
    pub bones: [Option<StepIssue>; BONE_COUNT],
    /// Both assignments of a pair whose right tracker appeared to lead the stride.
    pub reversed: [bool; BONE_COUNT],
}

impl Default for StepProgress {
    fn default() -> Self {
        Self {
            algorithm: StepMountingAlgorithm::default(),
            motion: StepMotion::Stand,
            retry: 0,
            prepare_seconds: 0,
            bones: [None; BONE_COUNT],
            reversed: [false; BONE_COUNT],
        }
    }
}

/// Calibrated world-space acceleration with its monotonic capture timestamp.
#[derive(Debug, Clone, Copy, bincode::Encode, bincode::Decode)]
pub struct AccelerationSample {
    pub at: MonoTime,
    pub acceleration: Vector<WorldSpace>,
}

#[derive(Debug, Clone, Copy, PartialEq, bincode::Encode, bincode::Decode)]
pub struct StepMountingResult {
    pub heading_alignment: Rotation<WorldSpace, WorldSpace>,
    /// Directed rotation alone provides no displacement measurement.
    pub stride: Option<StrideFit>,
}

#[derive(Debug, Clone, Copy, PartialEq, bincode::Encode, bincode::Decode)]
pub struct StrideFit {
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
        let distance = tracker.length();
        if !distance.is_finite() || distance < 0.05 || head.length() < 0.05 {
            return None;
        }
        let angle = tracker.0[0].atan2(tracker.0[2]) - head.0[0].atan2(head.0[2]);
        let heading_alignment = crate::yaw_rotation(angle);
        Some(StepMountingResult {
            heading_alignment,
            stride: Some(StrideFit {
                error_metres: (distance - head.length()).abs(),
                tracker_offset,
                acceleration_bias,
            }),
        })
    }
}

/// Estimates a heading correction assuming the tracker is stationary at the start and end.
/// Both horizontal displacements must have a measurable direction.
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

#[derive(Debug, Clone, Copy, bincode::Encode, bincode::Decode)]
struct HeadSample {
    at: MonoTime,
    position: Point<WorldSpace>,
}

#[derive(Debug, Clone, Copy, Default, bincode::Encode, bincode::Decode)]
struct AccumulatedBone {
    disp_head_len_sum: f32,
    max_segment_error_metres: f32,
    segment_count: u32,
    orientation_weight: f32,
    direction_cos: f32,
    direction_sin: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SegmentAccumulation {
    Accumulated,
    NoData,
    TooSmallHeadMotion,
}

const CUE_AGREEMENT: f32 = 14_f32.to_radians();
const LEG_CUE_AGREEMENT: f32 = 18_f32.to_radians();
const HEEL_CUE_AGREEMENT: f32 = 22_f32.to_radians();
const STRIDE_TRAVEL_AGREEMENT: f32 = 22_f32.to_radians();

fn nearest_axis_delta(axis: f32, yaw: f32) -> f32 {
    let diff = 2.0 * (axis - yaw);
    0.5 * diff.sin().atan2(diff.cos())
}

fn fuse_stride_axis(axis: f32, yaw: f32) -> Option<f32> {
    let delta = nearest_axis_delta(axis, yaw);
    (delta.abs() <= 22_f32.to_radians()).then_some(yaw + 0.8 * delta)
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

fn head_preroll_has_horizontal_motion(preroll: &VecDeque<HeadSample>, since: MonoTime) -> bool {
    // The fit still needs the quiet lead-in, but only motion after the cue can start it.
    let (Some(front), Some(last)) = (preroll.front(), preroll.back()) else {
        return false;
    };
    let start = if front.at < since {
        preroll.partition_point(|s| s.at < since)
    } else {
        0
    };
    if preroll.len() - start < 4 {
        return false;
    }
    let first = &preroll[start];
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
        || preroll.range(start..).any(|s| {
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

#[derive(Debug, Clone, Copy, Default, bincode::Encode, bincode::Decode)]
enum StepEstimate {
    #[default]
    Empty,
    Candidate(StepMountingResult),
    Disputed(StepMountingResult),
}

/// Sans-I/O Step Mounting session with fixed per-bone storage.
#[derive(Debug, Clone, bincode::Encode, bincode::Decode)]
pub struct StepMounting {
    status: StepMountingStatus,
    paused: bool,
    phase_started: MonoTime,
    recording_started: Option<MonoTime>,
    segment_started: Option<MonoTime>,
    movement: [Movement; BONE_COUNT],
    progress: StepProgress,
    head_pose: Option<StepPose>,
    head_facing: Option<StepPose>,
    reference_yaw: Option<Rotation<WorldSpace, WorldSpace>>,
    head_rest: Option<HeadSample>,
    last_head: Option<HeadSample>,
    motion_index: usize,
    automatic_retry: bool,
    head_preroll: VecDeque<HeadSample>,
    accel_preroll: [VecDeque<AccelerationSample>; BONE_COUNT],
    head_samples: Vec<HeadSample>,
    tracker_samples: [Vec<AccelerationSample>; BONE_COUNT],
    accumulated: [AccumulatedBone; BONE_COUNT],
    total_head_path_metres: f32,
    sides_checked: bool,
    selected_trackers: Option<[Option<u64>; BONE_COUNT]>,
    results: [Option<StepMountingResult>; BONE_COUNT],
    estimates: [StepEstimate; BONE_COUNT],
    applied_yaw_deg: [Option<f32>; BONE_COUNT],
}

impl Default for StepMounting {
    fn default() -> Self {
        Self {
            status: StepMountingStatus::None,
            paused: false,
            phase_started: MonoTime::ZERO,
            recording_started: None,
            segment_started: None,
            movement: std::array::from_fn(|_| Movement::default()),
            progress: StepProgress::default(),
            head_pose: None,
            head_facing: None,
            reference_yaw: None,
            head_rest: None,
            last_head: None,
            motion_index: 0,
            automatic_retry: false,
            head_preroll: VecDeque::new(),
            accel_preroll: std::array::from_fn(|_| VecDeque::new()),
            head_samples: Vec::new(),
            tracker_samples: std::array::from_fn(|_| Vec::new()),
            accumulated: [AccumulatedBone::default(); BONE_COUNT],
            total_head_path_metres: 0.0,
            sides_checked: false,
            selected_trackers: None,
            results: [None; BONE_COUNT],
            estimates: [StepEstimate::Empty; BONE_COUNT],
            applied_yaw_deg: [None; BONE_COUNT],
        }
    }
}

impl StepMounting {
    /// Invalidate an applied alignment after the engine exchanges a pair of assignments.
    pub fn discard_swapped_result(&mut self, bone: Bone) {
        let i = bone.index();
        self.progress.bones[i] = Some(StepIssue::Unavailable);
        self.results[i] = None;
        self.estimates[i] = StepEstimate::Empty;
        self.applied_yaw_deg[i] = None;
        self.status = StepMountingStatus::Partial;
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
        let quick = self.progress.algorithm == StepMountingAlgorithm::Quick;
        let forward = self
            .reference_yaw
            .map(|reference| -reference.inverse().rotate_vector(head_disp_xz).0[2]);
        let forward_stride = dense_head
            && head_disp_len.is_finite()
            && forward.is_some_and(|d| d >= head_disp_len * std::f32::consts::FRAC_1_SQRT_2);
        if quick && !forward_stride {
            return SegmentAccumulation::NoData;
        }
        let oblique =
            quick && forward.is_some_and(|d| d < head_disp_len * 20_f32.to_radians().cos());
        let oblique_leg_stride =
            !quick && forward.is_some_and(|d| d < head_disp_len * 8_f32.to_radians().cos());
        let stride_yaw = crate::yaw_rotation((-head_disp_xz.0[0]).atan2(-head_disp_xz.0[2]));
        self.total_head_path_metres += seg_head_path;

        let mut any_bone = false;
        for (index, all_samples) in self.tracker_samples.iter().enumerate() {
            if self.progress.bones[index].is_none() || self.results[index].is_some() {
                continue;
            }
            let bone = Bone::ALL[index];
            let trim_anchor = walk_start.unwrap_or(first_head.at);
            let limb = !uses_velocity_procrustes(bone);
            let m = &self.movement[index];
            let window = match m.window(all_samples, trim_anchor, last_head.at, bone, false) {
                Ok(window) => window,
                Err(StepIssue::Missing)
                    if m.pose_fresh(last_head.at) || (!quick && m.pose_settled(last_head.at)) =>
                {
                    self.progress.bones[index] = Some(StepIssue::Weak);
                    continue;
                }
                Err(issue) => {
                    self.progress.bones[index] = Some(issue);
                    continue;
                }
            };
            self.progress.bones[index] = Some(StepIssue::Weak);
            let all_samples = if is_arm_or_hand_bone(bone) {
                all_samples.as_slice()
            } else {
                window
            };
            let lo_idx = {
                let lo = all_samples.partition_point(|s| s.at < trim_anchor);
                if !limb && all_samples.len().saturating_sub(lo) >= 4 {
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

            let samples: &[AccelerationSample] = if mid_motion_at_cut || is_torso_bone(bone) {
                all_samples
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
            for pair in samples.windows(2) {
                let dt = pair[1]
                    .at
                    .checked_since(pair[0].at)
                    .unwrap_or_default()
                    .as_secs_f32();
                raw_vel = raw_vel + (pair[0].acceleration + pair[1].acceleration).scale(0.5 * dt);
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
                self.progress.bones[index] = Some(StepIssue::Inconsistent);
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
            let mut seg_vel_cos = 0.0_f32;
            let mut seg_vel_sin = 0.0_f32;
            let mut seg_vel_head_energy = 0.0_f32;
            let mut seg_vel_tracker_energy = 0.0_f32;
            let mut seg_gxx = 0.0_f32;
            let mut seg_gzz = 0.0_f32;
            let mut seg_gxz = 0.0_f32;
            for pair in samples.windows(2) {
                let sample = pair[1];
                let dt = sample
                    .at
                    .checked_since(pair[0].at)
                    .unwrap_or_default()
                    .as_secs_f32();
                let a = (pair[0].acceleration + sample.acceleration).scale(0.5) - bias;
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
                self.progress.bones[index] = Some(StepIssue::Inconsistent);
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

            let max_seg_err = max_segment_error_for(bone, bone_head_disp_len);
            let max_swing_err = max_arm_swing_error_for(bone_head_disp_len);
            if !tracker_disp_len.is_finite()
                || !bias.length().is_finite()
                || tracker_disp_len < 0.35 * bone_head_disp_len
                || (seg_error >= max_seg_err && !is_arm_or_hand_bone(bone))
                || (seg_disp_cos.hypot(seg_disp_sin) <= ENERGY_EPS)
            {
                continue;
            }
            let mut yaw = seg_disp_sin.atan2(seg_disp_cos);
            if !limb {
                if !dense_head
                    || seg_vel_head_energy <= ENERGY_EPS
                    || seg_vel_tracker_energy <= ENERGY_EPS
                {
                    continue;
                }
                let seg_rho = seg_vel_cos.hypot(seg_vel_sin)
                    / (seg_vel_head_energy * seg_vel_tracker_energy).sqrt();
                let seg_scale = (seg_vel_tracker_energy / seg_vel_head_energy).sqrt();
                let arm = is_arm_or_hand_bone(bone);
                let (min_rho, max_scale) = if arm {
                    (ARM_SEG_MIN_CORRELATION, ARM_MAX_SCALE)
                } else {
                    (TORSO_MIN_CORRELATION, TORSO_MAX_SCALE)
                };
                // Arm swing changes travel distance. Trust a larger mismatch only when
                // the measured velocity tracks the headset throughout the stride.
                let steady_ok = seg_rho >= min_rho
                    && (TORSO_MIN_SCALE..=max_scale).contains(&seg_scale)
                    && (seg_error < max_seg_err
                        || (seg_rho >= 0.85
                            && tracker_disp_len <= TORSO_MAX_SCALE * bone_head_disp_len));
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
                if angle_cos < ARM_SWING_MIN_ANGLE_COS
                    || !(steady_ok || arm && (collinear_swing_ok || tpose_osc_ok))
                {
                    self.progress.bones[index] = Some(StepIssue::Inconsistent);
                    continue;
                }
                yaw = seg_vel_sin.atan2(seg_vel_cos);
            }

            if functional::supports(bone, StepMotion::Step)
                && let Some(reference) = self.reference_yaw
            {
                if oblique_leg_stride {
                    continue;
                }
                if quick && !m.pose_fresh(last_head.at) {
                    self.progress.bones[index] = Some(StepIssue::Gap);
                    continue;
                }
                let step_ref = if quick { reference } else { stride_yaw };
                match functional::estimate_axis(
                    &m.poses,
                    bone,
                    StepMotion::Step,
                    step_ref,
                    self.progress.algorithm,
                ) {
                    Ok(axis) => {
                        // The stride supplies the sign of an otherwise undirected flexion axis.
                        let Some(fused) = fuse_stride_axis(axis, yaw) else {
                            self.progress.bones[index] = Some(StepIssue::Inconsistent);
                            continue;
                        };
                        if !quick
                            && forward_stride
                            && nearest_axis_delta(axis, yaw).abs() > CUE_AGREEMENT
                        {
                            self.progress.bones[index] = Some(StepIssue::Inconsistent);
                            continue;
                        }
                        yaw = fused;
                    }
                    Err(issue) => {
                        if quick {
                            self.progress.bones[index] = Some(issue);
                        }
                        continue;
                    }
                }
            }
            let acc = &mut self.accumulated[index];
            if acc.segment_count > 0 {
                let delta = yaw - acc.direction_sin.atan2(acc.direction_cos);
                if delta.cos() < 14_f32.to_radians().cos() {
                    self.progress.bones[index] = Some(StepIssue::Inconsistent);
                    *acc = AccumulatedBone::default();
                    continue;
                }
            }
            let weight = bone_head_disp_len.min(1.0);
            acc.direction_cos += weight * yaw.cos();
            acc.direction_sin += weight * yaw.sin();
            acc.orientation_weight += weight;
            acc.disp_head_len_sum += bone_head_disp_len;
            acc.segment_count += 1;
            acc.max_segment_error_metres = acc.max_segment_error_metres.max(seg_error);
            let enough = acc.disp_head_len_sum >= MIN_HEAD_PATH_METRES
                && acc.direction_cos.hypot(acc.direction_sin) >= 0.98 * acc.orientation_weight;
            if enough {
                self.results[index] = Some(StepMountingResult {
                    heading_alignment: crate::yaw_rotation(
                        acc.direction_sin.atan2(acc.direction_cos),
                    ),
                    stride: Some(StrideFit {
                        error_metres: acc.max_segment_error_metres,
                        tracker_offset: eval_offset,
                        acceleration_bias: bias,
                    }),
                });
                self.progress.bones[index] = Some(if oblique {
                    StepIssue::ReadyEstimate
                } else {
                    StepIssue::Ready
                });
            }
            any_bone = true;
        }
        if forward_stride {
            let onset = walk_start.unwrap_or(first_head.at);
            let finish = *last_head;
            if !self.sides_checked {
                self.sides_checked = true;
                self.check_stride_sides(head_disp_xz, onset, finish);
            }
            self.estimate_stride_fallbacks(head_disp_xz, onset, finish.at);
        }
        if any_bone {
            SegmentAccumulation::Accumulated
        } else {
            SegmentAccumulation::NoData
        }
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

    #[test]
    fn height_requires_floor_contact_rise_and_level_head() {
        use HeightCalibrationStatus::*;
        let mut cal = HeightCalibration::default();
        cal.start(at(0), Option::None);
        cal.observe_controller(at(16), 0, 0.5, 0.0);
        cal.observe_controller(at(32), 0, 0.05, 1.0);
        assert_eq!(cal.status(), WaitingForControllerPitch);
        cal.observe_controller(at(48), 0, 0.5, 1.0);
        assert_eq!(cal.status(), RecordingFloor);
        for ms in (64..=368).step_by(16) {
            cal.observe_controller(at(ms), 0, 0.05, -1.0);
        }
        assert_eq!(cal.status(), WaitingForRise);
        for ms in (384..=3360).step_by(16) {
            cal.observe_head(at(ms), head(1.42));
        }
        assert_eq!(cal.status(), WaitingForRise);
        cal.observe_head(
            at(3376),
            HeightObservation {
                rotation: Rotation::from_two_vectors(Vector::Y, Vector::X),
                ..head(1.7)
            },
        );
        assert_eq!(cal.status(), WaitingForForwardLook);
        for ms in (3392..=4384).step_by(16) {
            cal.observe_head(at(ms), head(1.7));
        }
        assert_eq!(cal.status(), RecordingHeight);
        cal.observe_head(at(4400), head(1.705));
        assert_eq!(cal.status(), Done);
        assert!((cal.result().unwrap().0 - 1.70).abs() < 0.001);
        cal.advance(at(31_000));
        assert_eq!(cal.status(), Done);
    }

    #[test]
    fn height_rejects_stale_samples_and_never_combines_short_contact_from_each_hand() {
        let mut cal = HeightCalibration::default();
        cal.start(at(400), None);
        for ms in (0..=576).step_by(16) {
            cal.observe_controller(at(ms), 0, 0.12, 0.0);
        }
        for ms in (592..=768).step_by(16) {
            cal.observe_controller(at(ms), 1, 0.12, 0.0);
        }
        assert_eq!(cal.status(), HeightCalibrationStatus::RecordingFloor);
        for ms in (784..=912).step_by(16) {
            cal.observe_controller(at(ms), 0, 0.90, 0.0);
            cal.observe_controller(at(ms), 1, 0.12, 0.0);
        }
        assert_eq!(cal.status(), HeightCalibrationStatus::WaitingForRise);
    }

    #[test]
    fn height_distinguishes_tracking_centres_from_floor_and_remeasures_on_restart() {
        let mut cal = HeightCalibration::default();
        for (reference, origin, floor) in [
            (None, 0.049, 0.0),
            (None, 0.051, 0.0),
            (None, 0.18, 0.0),
            (Some(Metres(0.04)), 0.02, 0.02),
            (Some(Metres(0.13)), 0.15, 0.0),
            (Some(Metres(0.13)), 0.26, 0.13),
            (Some(Metres(0.02)), 0.14, 0.02),
            (Some(Metres(0.20)), 0.32, 0.20),
            (None, -0.15, -0.15),
        ] {
            cal.start(at(0), reference);
            assert_eq!(cal.result(), None);
            for ms in (0..=304).step_by(16) {
                cal.observe_controller(at(ms), 1, origin, 0.0);
            }
            assert_eq!(cal.status(), HeightCalibrationStatus::WaitingForRise);
            for ms in (3312..=4320).step_by(16) {
                cal.observe_head(at(ms), head(1.68 + floor));
            }
            assert_eq!(cal.floor(), Some(Metres(floor)));
            assert!((cal.result().unwrap().0 - 1.68).abs() < 1e-5);
        }
        for y in [0.70, 1.05] {
            cal.start(at(0), Some(Metres(y)));
            for ms in (0..=400).step_by(16) {
                cal.observe_controller(at(ms), 0, y, 0.0);
            }
            assert_eq!(cal.status(), HeightCalibrationStatus::RecordingFloor);
            assert_eq!(cal.result(), None);
        }
    }

    #[test]
    fn height_windows_restart_on_movement_and_enforce_range() {
        use HeightCalibrationStatus::*;
        for (height, expected) in [(1.2, ErrorTooSmall), (2.2, ErrorTooHigh)] {
            let mut cal = HeightCalibration::default();
            cal.start(at(0), Option::None);
            cal.observe_controller(at(16), 0, 0.0, 0.0);
            cal.observe_controller(at(280), 0, 0.0, 0.0);
            cal.observe_controller(at(320), 0, 0.0, 0.0);
            assert_eq!(cal.status(), RecordingFloor);
            cal.observe_controller(at(624), 0, 0.0, 0.0);
            assert_eq!(cal.status(), RecordingFloor);
            for ms in (640..=928).step_by(16) {
                cal.observe_controller(at(ms), 0, 0.0, 0.0);
            }
            assert_eq!(cal.status(), WaitingForRise);
            cal.observe_head(at(3928), head(height));
            cal.observe_head(at(5000), head(height));
            assert_eq!(cal.status(), RecordingHeight);
            for ms in (5016..=5800).step_by(16) {
                cal.observe_head(at(ms), head(height));
            }
            cal.observe_head(at(5816), head(height + 0.3));
            for ms in (5832..=6824).step_by(16) {
                cal.observe_head(at(ms), head(height));
            }
            assert_eq!(cal.status(), RecordingHeight);
            cal.observe_head(at(6840), head(height));
            assert_eq!(cal.status(), expected);
            assert_eq!(cal.result(), Option::None);
        }
    }

    #[test]
    fn height_discards_early_low_outlier_after_movement_reset() {
        use HeightCalibrationStatus::*;
        let mut cal = HeightCalibration::default();
        cal.start(at(0), Some(Metres(0.02)));
        cal.observe_controller(at(16), 0, -0.25, 0.0);
        for ms in (32..=368).step_by(16) {
            cal.observe_controller(at(ms), 0, 0.02, 0.0);
        }
        assert_eq!(cal.status(), WaitingForRise);
        for ms in (3360..=4368).step_by(16) {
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
        cal.start(at(0), Option::None);
        // Zero floor with one small -3 mm noise dip that stays inside the stability threshold.
        for ms in (16..=352).step_by(16) {
            let y = if ms == 160 { -0.003 } else { 0.0 };
            cal.observe_controller(at(ms), 0, y, 0.0);
        }
        assert_eq!(cal.status(), WaitingForRise);
        for ms in (3328..=4336).step_by(16) {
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
        height.start(at(0), None);
        height.advance(at(30_000));
        assert_eq!(height.status(), HeightCalibrationStatus::ErrorTimeout);
        height.cancel();
        assert_eq!(height.status(), HeightCalibrationStatus::None);
        let mut step = StepMounting::default();
        step.start_with_algorithm(at(0), StepMountingAlgorithm::Quick);
        step.advance(at(10_000));
        assert_eq!(step.status(), StepMountingStatus::ErrorTimeout);
        step.start(at(11_000));
        assert_eq!(step.progress().algorithm, StepMountingAlgorithm::Enhanced);
        assert_eq!(step.status(), StepMountingStatus::WaitingForMovement);
    }

    #[test]
    fn step_heading_estimate_cancels_constant_acceleration_bias() {
        let samples = [(0, 0.0), (1000, 1.0), (2000, -1.0)].map(|(ms, x)| AccelerationSample {
            at: at(ms),
            acceleration: Vector::new(x + 0.2, 1.0, 0.0),
        });
        let out = estimate_step_mounting(&samples, Vector::Z).expect("a two-second stride");
        let fit = out.stride.unwrap();
        assert!(fit.tracker_offset.distance(Vector::X) < 1e-6);
        assert!(fit.acceleration_bias.distance(Vector::new(0.2, 1.0, 0.0)) < 1e-6);
        assert!(
            out.heading_alignment
                .rotate_vector(Vector::Z)
                .distance(Vector::X)
                < 1e-6
        );
        assert!(fit.error_metres < 1e-6);
    }

    #[test]
    fn step_session_requires_movement_and_rejects_bad_fits() {
        let bone = Bone::Hip;
        let mut step = StepMounting::default();
        for (head_distance, expected) in [
            (0.5, StepMountingStatus::Done),
            (2.0, StepMountingStatus::ErrorThresholdExceeded),
        ] {
            step.start_with_algorithm(at(0), StepMountingAlgorithm::Enhanced);
            feed_warmup(&mut step, &[bone], Point::ORIGIN);
            assert_eq!(step.status(), StepMountingStatus::WaitingForMovement);
            for ms in (1400..=18_000).step_by(20) {
                let t = (ms - 1400) as f32 / 1000.0;
                let (z, _) = smooth_step_kinematics(t, 1.0, head_distance);
                let (_, accel) = smooth_step_kinematics(t, 1.0, 0.5);
                step.observe_head(at(ms), Point::new(0.0, 0.0, z));
                step.observe_acceleration(
                    bone,
                    AccelerationSample {
                        at: at(ms),
                        acceleration: Vector::X.scale(accel),
                    },
                );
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

    fn flexion(yaw: f32, angle: f32) -> Rotation<BoneSpace, WorldSpace> {
        let basis = crate::yaw_rotation(yaw);
        (basis * Rotation::from_axis_angle(Vector::X, angle) * basis.inverse()).into_space()
    }

    #[test]
    fn step_recovers_the_same_heading_at_different_offsets_on_one_rigid_shin() {
        let yaw = -1.1;
        let basis = crate::yaw_rotation(yaw);
        let leg = Bone::LeftLowerLeg;
        for distance in [0.0, 0.2, 0.36] {
            let mut step = StepMounting::default();
            step.start_with_trackers(at(0), StepMountingAlgorithm::Enhanced, [(leg, 42)]);
            for ms in (0..=3300).step_by(10) {
                let t = ms as f32 / 1000.0 - 0.8;
                let (z, a) = smooth_step_kinematics(t, 1.0, -0.61);
                let (angle, omega, alpha) = if (0.0..=1.0).contains(&t) {
                    let k = std::f32::consts::TAU;
                    let (s, c) = (k * t).sin_cos();
                    (0.25 * (1.0 - c), 0.25 * k * s, 0.25 * k * k * c)
                } else {
                    (0.0, 0.0, 0.0)
                };
                // The offset rotates with the shin: a_sensor = a_knee + α × r + ω × (ω × r).
                let r = Rotation::<WorldSpace, WorldSpace>::from_axis_angle(Vector::X, angle)
                    .rotate_vector(Vector::new(0.04, -distance, 0.025));
                let w = Vector::X.scale(omega);
                let acceleration =
                    Vector::Z.scale(a) + Vector::X.scale(alpha).cross(r) + w.cross(w.cross(r));
                step.observe_head_pose(at(ms), Point::new(0.0, 1.55, z), Rotation::IDENTITY);
                step.observe_tracker_pose(42, at(ms), flexion(yaw, angle));
                step.observe_tracker_acceleration(
                    42,
                    AccelerationSample {
                        at: at(ms),
                        acceleration: basis.rotate_vector(acceleration),
                    },
                );
                step.advance(at(ms));
            }
            let result = step.result(leg).expect("closed stride with shin rotation");
            assert!(result.heading_alignment.angle_between(basis) < 0.01);
            assert!(result.stride.unwrap().error_metres < 0.015);
        }
    }

    #[test]
    fn step_leading_limb_uses_rotation_and_displacement_and_rejects_disagreement() {
        let leg = Bone::LeftUpperLeg;
        let yaw = 135_f32.to_radians();
        for accel_error in [0.08, 0.9] {
            let mut step = StepMounting::default();
            step.start_with_trackers(at(0), StepMountingAlgorithm::Enhanced, [(leg, 42)]);
            for ms in (0..=3300).step_by(20) {
                let t = ms as f32 / 1000.0;
                let (z, _) = smooth_step_kinematics(t - 1.2, 1.1, -0.61);
                let (_, a) = smooth_step_kinematics(t - 0.8, 0.9, -0.61);
                let phase = ((t - 0.8) / 0.9).clamp(0.0, 1.0);
                step.observe_head_pose(at(ms), Point::new(0.0, 1.55, z), Rotation::IDENTITY);
                step.observe_tracker_pose(
                    42,
                    at(ms),
                    flexion(yaw, 0.65 * (std::f32::consts::PI * phase).sin()),
                );
                step.observe_tracker_acceleration(
                    42,
                    AccelerationSample {
                        at: at(ms),
                        acceleration: crate::yaw_rotation(yaw + accel_error)
                            .rotate_vector(Vector::Z.scale(a)),
                    },
                );
                step.advance(at(ms));
            }
            if accel_error < 0.1 {
                let result = step.result(leg).expect("complete leading leg pulse");
                assert!(
                    result
                        .heading_alignment
                        .angle_between(crate::yaw_rotation(yaw))
                        < 0.025
                );
                assert!(result.stride.unwrap().error_metres < 0.015);
            } else {
                assert_eq!(step.progress().motion, StepMotion::Bend);
                assert_eq!(
                    step.progress().bones[leg.index()],
                    Some(StepIssue::Inconsistent)
                );
                for ms in (3320..=32_000).step_by(20) {
                    step.observe_head_pose(
                        at(ms),
                        Point::new(0.0, 1.55, -0.61),
                        Rotation::IDENTITY,
                    );
                    step.observe_tracker_pose(42, at(ms), flexion(yaw, 0.0));
                    step.advance(at(ms));
                }
                assert_eq!(step.status(), StepMountingStatus::ErrorThresholdExceeded);
                assert!(step.result(leg).is_none());
            }
        }
    }

    #[test]
    fn guided_stride_estimates_wait_for_retries_and_require_live_matching_trackers() {
        use Bone::{LeftLowerLeg, LeftUpperLeg, RightLowerLeg, RightUpperLeg};
        let mut step = StepMounting::default();
        step.start_with_trackers(
            at(0),
            StepMountingAlgorithm::Enhanced,
            [
                (LeftUpperLeg, 1),
                (RightUpperLeg, 2),
                (LeftLowerLeg, 3),
                (RightLowerLeg, 4),
            ],
        );
        let mut retried = false;
        for ms in (0..=32_000).step_by(20) {
            let t = ms as f32 * 0.001 - 0.8;
            let (z, a) = smooth_step_kinematics(t, 1.0, -0.6);
            let swing = (std::f32::consts::PI * t.clamp(0.0, 1.0)).sin();
            step.observe_head_pose(at(ms), Point::new(0.0, 1.6, z), Rotation::IDENTITY);
            for (id, pitch) in [(1, 0.6), (2, 0.0), (3, 0.0)] {
                step.observe_tracker_pose(id, at(ms), flexion(-0.3, pitch * swing));
                step.observe_tracker_acceleration(
                    id,
                    AccelerationSample {
                        at: at(ms),
                        acceleration: crate::yaw_rotation(-0.3)
                            .rotate_vector(Vector::Z.scale(0.22 * a)),
                    },
                );
            }
            if ms == 6000 {
                step.tracker_gap(3);
            }
            step.advance(at(ms));
            if step.status() == StepMountingStatus::Partial {
                break;
            }
            if step.progress().motion == StepMotion::Bend {
                retried |= step.progress().retry == 1;
                assert!(step.result(LeftUpperLeg).is_none());
                assert!(step.result(RightUpperLeg).is_none());
            }
        }
        assert!(retried);
        assert_eq!(step.status(), StepMountingStatus::Partial);
        assert!(step.result(LeftLowerLeg).is_none());
        assert!(step.result(RightLowerLeg).is_none());
        for bone in [LeftUpperLeg, RightUpperLeg] {
            assert_eq!(
                step.progress().bones[bone.index()],
                Some(StepIssue::ReadyEstimate)
            );
            assert!(
                step.result(bone)
                    .unwrap()
                    .heading_alignment
                    .angle_between(crate::yaw_rotation(-0.3))
                    < 0.01
            );
        }
        step.record_applied(1, LeftUpperLeg, Some(-17.2));
        step.record_applied(3, RightUpperLeg, Some(45.0));
        assert!(step.finish_application());
        assert_eq!(
            step.progress().bones[LeftUpperLeg.index()],
            Some(StepIssue::AppliedEstimate)
        );
        assert_eq!(
            step.progress().bones[RightUpperLeg.index()],
            Some(StepIssue::Unavailable)
        );
        assert!(step.result(RightUpperLeg).is_none());
    }

    fn quick_stride(
        bones: &[Bone],
        distance: f32,
        sway: f32,
        mut feed: impl FnMut(&mut StepMounting, u64, f32, f32),
    ) -> StepMounting {
        let mut step = StepMounting::default();
        step.start_with_trackers(
            at(0),
            StepMountingAlgorithm::Quick,
            bones.iter().enumerate().map(|(i, &bone)| (bone, i as u64)),
        );
        for ms in (0..=3200).step_by(20) {
            let t = ms as f32 / 1000.0 - 0.8;
            let (z, a) = smooth_step_kinematics(t, 1.0, distance);
            let x = sway * (std::f32::consts::PI * t.clamp(0.0, 1.0)).sin().powi(2);
            step.observe_head_pose(at(ms), Point::new(x, 1.55, z), Rotation::IDENTITY);
            feed(&mut step, ms, t, a);
            step.advance(at(ms));
            assert_ne!(step.status(), StepMountingStatus::NeedMoreMovement);
        }
        let progress = step.progress();
        assert_eq!(progress.algorithm, StepMountingAlgorithm::Quick);
        assert_eq!(progress.motion, StepMotion::Step);
        assert_eq!((progress.retry, progress.prepare_seconds), (0, 0));
        step
    }

    fn stride_leg(leading: bool, t: f32) -> Rotation<BoneSpace, WorldSpace> {
        let swing = |start: f32| {
            let phase = ((t - start) / 0.46).clamp(0.0, 1.0);
            (std::f32::consts::PI * phase).sin().powi(2)
        };
        let (early, late) = (swing(0.02), swing(0.52));
        let (yaw, pitch) = if leading {
            (2.4, 0.53 * early - 0.17 * late)
        } else {
            (-1.2, -0.2 * early + 0.46 * late)
        };
        let turn = Rotation::<WorldSpace, WorldSpace>::from_axis_angle(Vector::X, pitch);
        (turn * crate::yaw_rotation(yaw)).into_space()
    }

    #[test]
    fn quick_stride_flags_only_reciprocally_swapped_pairs_with_sparse_rest() {
        use Bone::*;
        let bones = [
            LeftUpperLeg,
            RightUpperLeg,
            LeftLowerLeg,
            RightLowerLeg,
            LeftFoot,
            RightFoot,
        ];
        for swapped in [false, true] {
            let step = quick_stride(&bones, -0.6, 0.0, |step, ms, t, _| {
                if !(0.0..=1.0).contains(&t) && ms % 200 != 0 {
                    return;
                }
                for id in 0..6 {
                    let reversed = swapped && !(2..4).contains(&id);
                    let leading = (id % 2 == 0) != reversed;
                    step.observe_tracker_pose(id, at(ms), stride_leg(leading, t));
                }
            });
            let mut expected = [false; BONE_COUNT];
            for bone in [LeftUpperLeg, RightUpperLeg, LeftFoot, RightFoot] {
                expected[bone.index()] = swapped;
            }
            assert_eq!(step.progress().reversed, expected);
        }
    }

    #[test]
    fn swapped_pair_loses_both_applied_angles_but_keeps_the_warning() {
        let bones = [Bone::LeftLowerLeg, Bone::RightLowerLeg];
        let mut step = quick_stride(&bones, -0.6, 0.0, |step, ms, t, a| {
            for id in 0..2 {
                step.observe_tracker_pose(id, at(ms), stride_leg(id == 1, t));
                step.observe_tracker_acceleration(
                    id,
                    AccelerationSample {
                        at: at(ms),
                        acceleration: Vector::Z.scale(a),
                    },
                );
            }
        });
        for (id, bone) in bones.into_iter().enumerate() {
            step.record_applied(id as u64, bone, Some(0.0));
            assert_eq!(step.applied_yaw_deg()[bone.index()], Some(0.0));
        }
        assert!(step.finish_application());
        for bone in bones {
            step.discard_swapped_result(bone);
            assert!(step.result(bone).is_none());
            assert!(step.applied_yaw_deg()[bone.index()].is_none());
            assert!(step.progress().reversed[bone.index()]);
            assert_eq!(
                step.progress().bones[bone.index()],
                Some(StepIssue::Unavailable)
            );
        }
        assert_eq!(step.status(), StepMountingStatus::Partial);
    }

    #[test]
    fn guided_stride_keeps_the_side_warning_during_recovery() {
        use Bone::*;
        let mut step = StepMounting::default();
        step.start_with_trackers(
            at(0),
            StepMountingAlgorithm::Enhanced,
            [(LeftLowerLeg, 0), (RightLowerLeg, 1)],
        );
        for ms in (0..=3000).step_by(20) {
            let t = ms as f32 * 0.001 - 0.8;
            let (z, _) = smooth_step_kinematics(t, 1.0, -0.6);
            step.observe_head_pose(at(ms), Point::new(0.0, 1.6, z), Rotation::IDENTITY);
            step.observe_tracker_pose(0, at(ms), stride_leg(false, t));
            step.observe_tracker_pose(1, at(ms), stride_leg(true, t));
            step.advance(at(ms));
        }
        assert_eq!(step.progress().motion, StepMotion::Bend);
        for bone in [LeftLowerLeg, RightLowerLeg] {
            assert!(step.progress().reversed[bone.index()]);
        }
    }

    #[test]
    fn quick_stride_abstains_on_missing_gapped_or_simultaneous_motion() {
        use Bone::*;
        let bones = [
            LeftUpperLeg,
            RightUpperLeg,
            LeftLowerLeg,
            RightLowerLeg,
            LeftFoot,
            RightFoot,
        ];
        let step = quick_stride(&bones, -0.6, 0.0, |step, ms, t, _| {
            step.observe_tracker_pose(0, at(ms), stride_leg(false, t));
            step.observe_tracker_pose(2, at(ms), stride_leg(false, t));
            if !(960..=1140).contains(&ms) {
                step.observe_tracker_pose(3, at(ms), stride_leg(true, t));
            }
            for id in [4, 5] {
                step.observe_tracker_pose(id, at(ms), stride_leg(true, t));
            }
        });
        assert_eq!(step.progress().reversed, [false; BONE_COUNT]);
    }

    #[test]
    fn quick_stride_estimates_translation_even_if_the_foot_keeps_turning() {
        use Bone::*;
        let step = quick_stride(&[LeftFoot, RightFoot], -0.6, 0.0, |step, ms, t, a| {
            step.observe_tracker_pose(0, at(ms), flexion(0.5, (t - 0.7).max(0.0)));
            step.observe_tracker_pose(1, at(ms), stride_leg(true, t));
            step.observe_tracker_acceleration(
                0,
                AccelerationSample {
                    at: at(ms),
                    acceleration: Vector::Z.scale(a),
                },
            );
        });
        assert_eq!(
            step.progress().bones[LeftFoot.index()],
            Some(StepIssue::ReadyEstimate)
        );
        assert!(step.result(LeftFoot).unwrap().stride.is_some());
    }

    #[test]
    fn quick_stride_fuses_short_flexion_with_natural_twist_and_settled_toe_out() {
        use Bone::{LeftLowerLeg, RightFoot};
        let yaw = 1.3;
        let step = quick_stride(&[LeftLowerLeg, RightFoot], -0.61, 0.16, |step, ms, t, a| {
            let pitch = 0.6 * (std::f32::consts::PI * t.clamp(0.0, 1.0)).sin();
            step.observe_tracker_pose(0, at(ms), flexion(yaw, pitch));
            let phase = ((t - 0.25) / 0.28).clamp(0.0, 1.0);
            let pulse = (std::f32::consts::PI * phase).sin();
            let swing = flexion(yaw, 28_f32.to_radians() * pulse);
            let twist = Rotation::<BoneSpace, BoneSpace>::from_axis_angle(
                Vector::Y,
                (9.0 * pulse + 5.2 * phase).to_radians(),
            );
            step.observe_tracker_pose(1, at(ms), swing * twist);
            for id in [0, 1] {
                step.observe_tracker_acceleration(
                    id,
                    AccelerationSample {
                        at: at(ms),
                        acceleration: crate::yaw_rotation(yaw + 0.1)
                            .rotate_vector(Vector::Z.scale(a)),
                    },
                );
            }
        });
        assert_eq!(step.status(), StepMountingStatus::Done);
        for bone in [LeftLowerLeg, RightFoot] {
            let expected = yaw + 0.02;
            let fit = step.result(bone).unwrap();
            assert!(
                fit.heading_alignment
                    .angle_between(crate::yaw_rotation(expected))
                    < 0.005
            );
            assert!(fit.stride.unwrap().error_metres < 0.015);
        }
    }

    #[test]
    fn quick_stride_improves_on_endpoint_yaw_when_lateral_acceleration_is_biased() {
        let yaw = -2.98;
        let leg = Bone::RightUpperLeg;
        let mut classic = StepMounting::default();
        classic.start_with_trackers(at(0), StepMountingAlgorithm::Classic, [(leg, 0)]);
        let quick = quick_stride(&[leg], -0.55, 0.0, |step, ms, t, a| {
            let (z, _) = smooth_step_kinematics(t, 1.0, -0.55);
            let pitch = 0.55 * (std::f32::consts::PI * t.clamp(0.0, 1.0)).sin();
            let sample = AccelerationSample {
                at: at(ms),
                acceleration: crate::yaw_rotation(yaw).rotate_vector(Vector::new(0.18 * a, 0.0, a)),
            };
            step.observe_tracker_pose(0, at(ms), flexion(yaw, pitch));
            step.observe_tracker_acceleration(0, sample);
            classic.observe_head_pose(at(ms), Point::new(0.0, 1.55, z), Rotation::IDENTITY);
            classic.observe_tracker_acceleration(0, sample);
            classic.advance(at(ms));
        });
        for ms in (3220..=4000).step_by(20) {
            classic.observe_head_pose(at(ms), Point::new(0.0, 1.55, -0.55), Rotation::IDENTITY);
            classic.observe_tracker_acceleration(
                0,
                AccelerationSample {
                    at: at(ms),
                    acceleration: Vector::ZERO,
                },
            );
            classic.advance(at(ms));
        }
        let error = |run: &StepMounting| {
            run.result(leg)
                .unwrap()
                .heading_alignment
                .angle_between(crate::yaw_rotation(yaw))
        };
        assert!(error(&quick) < 3_f32.to_radians());
        assert!(error(&quick) < error(&classic));
    }

    #[test]
    fn quick_stride_applies_weak_and_conflicting_limbs_but_not_missing_data() {
        use Bone::{Hip, LeftFoot, LeftUpperLeg, RightLowerLeg};
        let bones = [Hip, LeftFoot, LeftUpperLeg, RightLowerLeg];
        let mut step = quick_stride(&bones, -0.6, 0.0, |step, ms, t, a| {
            let swing = (std::f32::consts::PI * t.clamp(0.0, 1.0)).sin();
            for (id, peak) in [(0, 0.0), (1, 0.12), (2, 0.6)] {
                step.observe_tracker_pose(id, at(ms), flexion(0.9, peak * swing));
                step.observe_tracker_acceleration(
                    id,
                    AccelerationSample {
                        at: at(ms),
                        acceleration: Vector::Z.scale(a),
                    },
                );
            }
        });
        assert_eq!(step.status(), StepMountingStatus::Partial);
        assert!(step.result(RightLowerLeg).is_none());
        assert_eq!(
            step.progress().bones[RightLowerLeg.index()],
            Some(StepIssue::Missing)
        );
        for (id, bone) in [Hip, LeftFoot, LeftUpperLeg].into_iter().enumerate() {
            assert!(
                step.result(bone)
                    .unwrap()
                    .heading_alignment
                    .angle_between(Rotation::IDENTITY)
                    < 0.01
            );
            step.record_applied(id as u64, bone, Some(0.0));
        }
        assert!(step.finish_application());
        assert_eq!(step.progress().bones[Hip.index()], Some(StepIssue::Applied));
        for bone in [LeftFoot, LeftUpperLeg] {
            assert_eq!(
                step.progress().bones[bone.index()],
                Some(StepIssue::AppliedEstimate)
            );
        }
    }

    #[test]
    fn quick_stride_recovers_a_low_gain_hand_and_an_unsigned_shin_without_acceleration() {
        use Bone::{LeftHand, RightLowerLeg};
        let mut step = quick_stride(&[LeftHand, RightLowerLeg], -0.55, 0.0, |step, ms, t, a| {
            step.observe_tracker_pose(0, at(ms), Rotation::IDENTITY);
            step.observe_tracker_acceleration(
                0,
                AccelerationSample {
                    at: at(ms),
                    acceleration: crate::yaw_rotation(-2.95)
                        .rotate_vector(Vector::Z.scale(0.22 * a))
                        + Vector::new(0.04, 0.0, -0.02),
                },
            );
            let pitch = 0.55 * (std::f32::consts::PI * t.clamp(0.0, 1.0)).sin();
            step.observe_tracker_pose(1, at(ms), flexion(0.75, pitch));
        });
        assert_eq!(step.status(), StepMountingStatus::Done);
        for (bone, yaw) in [(LeftHand, -2.95), (RightLowerLeg, 0.75)] {
            let result = step.result(bone).unwrap();
            assert!(
                result
                    .heading_alignment
                    .angle_between(crate::yaw_rotation(yaw))
                    < 0.01
            );
            assert_eq!(result.stride.is_some(), bone == LeftHand);
        }
        step.record_applied(0, LeftHand, Some(-169.0));
        step.record_applied(99, RightLowerLeg, Some(43.0));
        assert!(step.finish_application());
        assert_eq!(step.status(), StepMountingStatus::Partial);
        assert_eq!(
            step.progress().bones[RightLowerLeg.index()],
            Some(StepIssue::Unavailable)
        );
        assert!(step.result(RightLowerLeg).is_none());
    }

    #[test]
    fn quick_stride_waits_after_a_shuffle_but_rejects_backward_and_invalid_translation() {
        use Bone::LeftFoot;
        for (distance, expected) in [
            (-0.12, StepMountingStatus::WaitingForMovement),
            (0.6, StepMountingStatus::ErrorThresholdExceeded),
        ] {
            let step = quick_stride(&[LeftFoot], distance, 0.0, |step, ms, t, a| {
                let pitch = 0.5 * (std::f32::consts::PI * t.clamp(0.0, 1.0)).sin();
                step.observe_tracker_pose(0, at(ms), flexion(0.0, pitch));
                step.observe_tracker_acceleration(
                    0,
                    AccelerationSample {
                        at: at(ms),
                        acceleration: Vector::Z.scale(a),
                    },
                );
            });
            assert_eq!(step.status(), expected);
            assert!(step.result(LeftFoot).is_none());
        }

        let bones = [
            LeftFoot,
            Bone::RightFoot,
            Bone::LeftLowerLeg,
            Bone::RightLowerLeg,
        ];
        let step = quick_stride(&bones, -0.6, 0.0, |step, ms, t, a| {
            let pulse = (std::f32::consts::PI * t.clamp(0.0, 1.0)).sin();
            for id in 0..4 {
                let pose = match id {
                    2 => Rotation::IDENTITY,
                    3 => {
                        flexion(0.0, 0.3 * pulse)
                            * Rotation::<BoneSpace, BoneSpace>::from_axis_angle(
                                Vector::Y,
                                0.5 * pulse,
                            )
                    }
                    _ => flexion(0.0, 0.5 * pulse),
                };
                if id != 0 || !(1200..=1400).contains(&ms) {
                    step.observe_tracker_pose(id, at(ms), pose);
                }
                let invalid = id == 1 && ms == 1300;
                step.observe_tracker_acceleration(
                    id,
                    AccelerationSample {
                        at: at(ms),
                        acceleration: Vector::Z.scale(if invalid { f32::NAN } else { a }),
                    },
                );
            }
        });
        assert_eq!(step.status(), StepMountingStatus::Partial);
        assert_eq!(
            step.progress().bones[Bone::RightFoot.index()],
            Some(StepIssue::Gap)
        );
        assert!(step.result(Bone::RightFoot).is_none());
        for bone in [LeftFoot, Bone::LeftLowerLeg, Bone::RightLowerLeg] {
            assert_eq!(
                step.progress().bones[bone.index()],
                Some(StepIssue::ReadyEstimate)
            );
            assert!(
                step.result(bone)
                    .unwrap()
                    .heading_alignment
                    .angle_between(Rotation::IDENTITY)
                    < 0.01
            );
        }
    }

    #[test]
    fn six_tracker_step_recovers_both_shins_from_one_shallow_bend() {
        use Bone::*;
        let bones = [
            UpperChest,
            Hip,
            LeftUpperLeg,
            RightUpperLeg,
            LeftLowerLeg,
            RightLowerLeg,
        ];
        let yaws = [0.32, -0.53, 1.3, -1.0, 2.5, -2.3];
        let mut step = StepMounting::default();
        step.start_with_trackers(
            at(0),
            StepMountingAlgorithm::Enhanced,
            bones
                .into_iter()
                .enumerate()
                .map(|(i, bone)| (bone, i as u64)),
        );
        let mut prompt = None;
        for ms in (0..=8200).step_by(20) {
            let t = ms as f32 / 1000.0;
            let (z, accel) = smooth_step_kinematics(t - 0.9, 1.2, -0.58);
            if step.progress().motion == StepMotion::Bend
                && step.progress().prepare_seconds == 0
                && prompt.is_none()
            {
                for bone in bones[..4].iter() {
                    assert_eq!(step.progress().bones[bone.index()], Some(StepIssue::Ready));
                }
                for bone in bones[4..].iter() {
                    assert_eq!(
                        step.progress().bones[bone.index()],
                        Some(StepIssue::Inconsistent)
                    );
                }
                prompt = Some(t);
            }
            let bend = prompt.map_or(0.0, |start| {
                (std::f32::consts::PI * ((t - start) / 1.6).clamp(0.0, 1.0)).sin()
            });
            step.observe_head_pose(
                at(ms),
                Point::new(0.0, 1.56 - 0.13 * bend, z),
                Rotation::IDENTITY,
            );
            for (i, yaw) in yaws.into_iter().enumerate() {
                let shin = i >= 4;
                let gait = (std::f32::consts::PI * ((t - 0.9) / 1.2).clamp(0.0, 1.0)).sin();
                let pitch = match i {
                    0 | 1 => 0.0,
                    2 | 3 => 0.50 * gait + 0.55 * bend,
                    4 => -0.37 * gait - 9_f32.to_radians() * bend,
                    _ => -0.42 * gait - 11_f32.to_radians() * bend,
                };
                step.observe_tracker_pose(i as u64, at(ms), flexion(yaw, pitch));
                let accel_yaw = if shin { yaw + 0.72 } else { yaw };
                step.observe_tracker_acceleration(
                    i as u64,
                    AccelerationSample {
                        at: at(ms),
                        acceleration: crate::yaw_rotation(accel_yaw)
                            .rotate_vector(Vector::Z.scale(accel)),
                    },
                );
            }
            step.advance(at(ms));
        }
        assert!(prompt.is_some());
        assert_eq!(step.status(), StepMountingStatus::Done);
        for (i, bone) in bones.into_iter().enumerate() {
            let fit = step.result(bone).unwrap();
            assert!(
                fit.heading_alignment
                    .angle_between(crate::yaw_rotation(yaws[i]))
                    < 0.01
            );
            assert_eq!(fit.stride.is_some(), i < 4);
            step.record_applied(i as u64, bone, Some(yaws[i].to_degrees()));
        }
        assert!(step.finish_application());
        assert_eq!(step.status(), StepMountingStatus::Done);
    }

    #[test]
    fn eight_trackers_recover_from_a_stride_with_sparse_feet_and_shin_twist() {
        use Bone::*;
        let bones = [
            UpperChest,
            Hip,
            LeftUpperLeg,
            RightUpperLeg,
            LeftLowerLeg,
            RightLowerLeg,
            LeftFoot,
            RightFoot,
        ];
        let yaw = [0.1, -0.3, 2.0, -2.3, 1.36, -1.33, 3.0, -2.95];
        let mut step = StepMounting::default();
        step.start_with_trackers(
            at(0),
            StepMountingAlgorithm::Enhanced,
            bones.into_iter().enumerate().map(|(i, b)| (b, i as u64)),
        );
        let mut bend = None;
        let mut heels = None;
        for ms in (0..=18_000).step_by(10) {
            let t = ms as f32 / 1000.0;
            let progress = step.progress();
            assert_eq!(progress.retry, 0);
            if progress.prepare_seconds == 0 {
                match progress.motion {
                    StepMotion::Bend => {
                        bend.get_or_insert(t);
                    }
                    StepMotion::Heels => {
                        heels.get_or_insert(t);
                    }
                    _ => {}
                }
            }
            let action = |start: Option<f32>| {
                start.map_or(0.0, |s| {
                    let phase = ((t - s - 1.0) / 2.0).clamp(0.0, 1.0);
                    (phase * std::f32::consts::PI).sin().powi(2)
                })
            };
            let (z, a) = smooth_step_kinematics(t - 0.9, 1.2, -0.58);
            let flex = action(bend);
            let raise = action(heels);
            step.observe_head_pose(
                at(ms),
                Point::new(0.0, 1.65 - 0.19 * flex + 0.1 * raise, z),
                Rotation::IDENTITY,
            );
            for (i, angle) in yaw.into_iter().enumerate() {
                let pitch = match i {
                    0 | 1 => 0.0,
                    2 | 3 => 0.65 * flex,
                    4 | 5 => -0.32 * flex,
                    6 => -39.0_f32.to_radians() * raise,
                    _ => -41.0_f32.to_radians() * raise,
                };
                if i >= 6 && ms % 200 != 0 && !heels.is_some_and(|s| (0.85..3.3).contains(&(t - s)))
                {
                    continue;
                }
                let mut q = flexion(angle, pitch);
                if i == 4 || i == 5 {
                    q = q * Rotation::from_euler_yxz(
                        0.0,
                        if i == 4 { 0.14 } else { -0.14 } * flex,
                        0.0,
                    );
                }
                step.observe_tracker_pose(i as u64, at(ms), q);
                if i < 2 {
                    step.observe_tracker_acceleration(
                        i as u64,
                        AccelerationSample {
                            at: at(ms),
                            acceleration: crate::yaw_rotation(angle)
                                .rotate_vector(Vector::Z.scale(a)),
                        },
                    );
                }
            }
            step.advance(at(ms));
            if step.status() == StepMountingStatus::Done {
                break;
            }
        }
        assert!(bend.is_some() && heels.is_some());
        assert_eq!(
            step.status(),
            StepMountingStatus::Done,
            "{:?}",
            step.progress()
        );
        for (i, bone) in bones.into_iter().enumerate() {
            let fit = step.result(bone).unwrap();
            assert!(
                fit.heading_alignment
                    .angle_between(crate::yaw_rotation(yaw[i]))
                    < 0.025,
                "{bone:?}"
            );
        }
    }

    #[test]
    fn guided_vertical_noise_does_not_repeat_a_confirmed_stride() {
        for (bone, peer) in [
            (Bone::LeftUpperLeg, false),
            (Bone::LeftFoot, false),
            (Bone::LeftFoot, true),
        ] {
            let mut step = StepMounting::default();
            step.start_with_trackers(
                at(0),
                StepMountingAlgorithm::Enhanced,
                [(bone, 1)]
                    .into_iter()
                    .chain(peer.then_some((Bone::RightFoot, 2))),
            );
            let yaw = 3.13;
            let mut cue = None;
            for ms in (0..=9000).step_by(20) {
                let t = ms as f32 * 0.001 - 0.8;
                let (z, a) = smooth_step_kinematics(t, 1.0, -0.6);
                step.observe_head_pose(at(ms), Point::new(0.0, 1.6, z), Rotation::IDENTITY);
                let swing = 0.5 * (std::f32::consts::PI * t.clamp(0.0, 1.0)).sin();
                let p = step.progress();
                if p.motion == StepMotion::Heels && p.prepare_seconds == 0 {
                    cue.get_or_insert(t);
                }
                let phase = cue.map_or(0.0, |start| (t - start - 0.4).clamp(0.0, 1.0));
                let lift = -0.65 * (std::f32::consts::PI * phase).sin();
                let wobble = 0.4 * (std::f32::consts::TAU * phase).sin();
                step.observe_tracker_pose(1, at(ms), flexion(yaw + wobble, swing + lift));
                if peer {
                    step.observe_tracker_pose(2, at(ms), flexion(-0.7, lift));
                }
                let noise = if ms < 1800 {
                    0.0
                } else if ms % 40 == 0 {
                    0.6
                } else {
                    -0.6
                };
                step.observe_tracker_acceleration(
                    1,
                    AccelerationSample {
                        at: at(ms),
                        acceleration: crate::yaw_rotation(yaw + 0.04)
                            .rotate_vector(Vector::Z.scale(a) + Vector::Y.scale(noise)),
                    },
                );
                step.advance(at(ms));
                assert_ne!(step.progress().motion, StepMotion::Bend);
                if !step.measuring() {
                    break;
                }
            }
            assert_eq!(cue.is_some(), peer);
            assert_eq!(step.progress().retry, 0);
            assert_eq!(step.status(), StepMountingStatus::Done);
            let fit = step.result(bone).unwrap();
            assert!(
                fit.heading_alignment
                    .angle_between(crate::yaw_rotation(yaw))
                    < 0.01
            );
            assert!(fit.stride.is_none());
        }
    }

    #[test]
    fn guided_curved_stride_uses_travel_to_check_a_clean_bend() {
        let leg = Bone::LeftUpperLeg;
        let yaw = 3.06;
        for moving in [false, true] {
            let mut step = StepMounting::default();
            step.start_with_trackers(at(0), StepMountingAlgorithm::Enhanced, [(leg, 1)]);
            let mut cue = None;
            for ms in (0..=9500).step_by(20) {
                let t = ms as f32 * 0.001 - 0.8;
                let (z, a) = smooth_step_kinematics(t, 1.0, -0.6);
                let phase = std::f32::consts::PI * t.clamp(0.0, 1.0);
                step.observe_head_pose(at(ms), Point::new(0.0, 1.6, z), Rotation::IDENTITY);
                let p = step.progress();
                let pose = if p.motion == StepMotion::Bend && p.prepare_seconds == 0 {
                    let elapsed = ms - *cue.get_or_insert(ms);
                    let u = ((elapsed as f32 - 400.0) / 1200.0).clamp(0.0, 1.0);
                    flexion(yaw, 0.72 * (std::f32::consts::PI * u).sin())
                } else {
                    let noise = if moving && ms >= 1800 {
                        if ms % 40 == 0 { 0.6 } else { -0.6 }
                    } else {
                        0.0
                    };
                    step.observe_tracker_acceleration(
                        1,
                        AccelerationSample {
                            at: at(ms),
                            acceleration: crate::yaw_rotation(yaw + 0.05)
                                .rotate_vector(Vector::Z.scale(a) + Vector::Y.scale(noise)),
                        },
                    );
                    flexion(yaw + 0.35 + 0.44 * phase.cos(), -0.42 * phase.sin())
                };
                step.observe_tracker_pose(1, at(ms), pose);
                step.advance(at(ms));
                if !step.measuring() {
                    break;
                }
            }
            assert!(cue.is_some());
            assert_eq!(step.progress().retry, 0);
            let fit = step.result(leg).unwrap();
            assert!(
                fit.heading_alignment
                    .angle_between(crate::yaw_rotation(yaw))
                    < 0.01
            );
        }
    }

    #[test]
    fn guided_shin_checks_both_stride_arcs_before_accepting_a_bend() {
        let leg = Bone::RightLowerLeg;
        let yaw = 3.06;
        for (reverse_seconds, bias, expected) in [
            (0.4, 0.33, None),
            (0.4, 0.10, Some(0.10)),
            (0.4, -0.05, Some(-0.05)),
            (0.08, -0.05, Some(-0.05)),
            (0.0, 0.02, Some(0.02)),
        ] {
            let mut step = StepMounting::default();
            step.start_with_trackers(at(0), StepMountingAlgorithm::Enhanced, [(leg, 1)]);
            let mut starts = [None; 2];
            let pulse = |t: f32| (std::f32::consts::PI * t.clamp(0.0, 1.0)).sin();
            for ms in (0..=14_000).step_by(20) {
                let t = ms as f32 * 0.001 - 0.8;
                let (z, a) = smooth_step_kinematics(t, 1.0, -0.6);
                step.observe_head_pose(at(ms), Point::new(0.0, 1.6, z), Rotation::IDENTITY);
                let p = step.progress();
                let pose = if p.motion == StepMotion::Bend && p.prepare_seconds == 0 {
                    let start = *starts[usize::from(p.retry)].get_or_insert(t);
                    flexion(yaw + bias, -0.5 * pulse(t - start - 0.4))
                } else {
                    step.observe_tracker_acceleration(
                        1,
                        AccelerationSample {
                            at: at(ms),
                            acceleration: crate::yaw_rotation(yaw + 0.16)
                                .rotate_vector(Vector::Z.scale(a)),
                        },
                    );
                    if reverse_seconds == 0.0 {
                        flexion(yaw - 0.14, 0.56 * pulse(t))
                    } else if t < 0.6 {
                        flexion(yaw + 0.32, 0.56 * pulse(t / 0.6))
                    } else {
                        flexion(yaw - 0.32, -0.32 * pulse((t - 0.6) / reverse_seconds))
                    }
                };
                step.observe_tracker_pose(1, at(ms), pose);
                step.advance(at(ms));
                if !step.measuring() {
                    break;
                }
            }
            if let Some(offset) = expected {
                let fit = step.result(leg).unwrap();
                assert!(
                    fit.heading_alignment
                        .angle_between(crate::yaw_rotation(yaw + offset))
                        < 0.01
                );
            } else {
                assert!(starts[1].is_some());
                assert_eq!(
                    step.progress().bones[leg.index()],
                    Some(StepIssue::Inconsistent)
                );
                assert!(step.result(leg).is_none());
            }
        }
    }

    #[test]
    fn guided_leg_cue_retries_only_the_unstable_or_disputed_side() {
        use Bone::{LeftFoot, LeftUpperLeg, RightFoot, RightUpperLeg};
        for (left, right, stride, twist) in [
            (LeftUpperLeg, RightUpperLeg, true, false),
            (LeftUpperLeg, RightUpperLeg, false, false),
            (LeftFoot, RightFoot, false, false),
            (LeftFoot, RightFoot, false, true),
        ] {
            for recover in [false, true] {
                let mut step = StepMounting::default();
                step.start_with_trackers(
                    at(0),
                    StepMountingAlgorithm::Enhanced,
                    [(left, 1), (right, 2)],
                );
                let mut starts = [None; 2];
                let mut saw_stride = false;
                for ms in (0..=16_000).step_by(20) {
                    let walk = ms as f32 * 0.001 - 0.8;
                    let (z, accel) = smooth_step_kinematics(walk, 1.0, -0.6);
                    step.observe_head_pose(at(ms), Point::new(0.0, 1.6, z), Rotation::IDENTITY);
                    let p = step.progress();
                    let mut phase = 0.0;
                    if matches!(p.motion, StepMotion::Bend | StepMotion::Heels)
                        && p.prepare_seconds == 0
                    {
                        let start = *starts[usize::from(p.retry)].get_or_insert(ms);
                        phase = ((ms - start) as f32 * 0.001 - 0.4).clamp(0.0, 1.0);
                        saw_stride |=
                            p.retry == 0 && p.bones[left.index()] == Some(StepIssue::Ready);
                    }
                    let pulse = (std::f32::consts::PI * phase).sin();
                    let pitch = if left == LeftFoot { -0.54 } else { 0.45 } * pulse;
                    let bad = !recover || p.retry == 0;
                    let mut yaw = 2.76;
                    let mut pivot = 0.0;
                    if bad {
                        if stride {
                            yaw += 0.41;
                        } else if twist {
                            pivot = 0.24 * (std::f32::consts::TAU * phase).sin() * pulse;
                        } else {
                            yaw += 0.36 * (std::f32::consts::TAU * phase).sin();
                        }
                    }
                    let q = if stride && p.motion == StepMotion::Step {
                        step.observe_tracker_acceleration(
                            1,
                            AccelerationSample {
                                at: at(ms),
                                acceleration: crate::yaw_rotation(2.76)
                                    .rotate_vector(Vector::Z.scale(accel)),
                            },
                        );
                        flexion(
                            2.76,
                            0.5 * (std::f32::consts::PI * walk.clamp(0.0, 1.0)).sin(),
                        )
                    } else {
                        flexion(yaw, pitch) * Rotation::from_axis_angle(Vector::Y, pivot)
                    };
                    step.observe_tracker_pose(1, at(ms), q);
                    step.observe_tracker_pose(2, at(ms), flexion(-2.25, pitch));
                    step.advance(at(ms));
                    if !step.measuring() {
                        break;
                    }
                }
                assert_eq!(saw_stride, stride);
                assert!(starts[1].is_some());
                for (bone, yaw) in [(right, -2.25), (left, 2.76)] {
                    if bone == left && !recover {
                        assert_eq!(
                            step.progress().bones[bone.index()],
                            Some(StepIssue::Inconsistent)
                        );
                        assert!(step.result(bone).is_none());
                    } else {
                        let fit = step.result(bone).unwrap();
                        assert!(
                            fit.heading_alignment
                                .angle_between(crate::yaw_rotation(yaw))
                                < 0.01
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn guided_held_heel_requires_independent_travel_and_a_clean_lift() {
        let bone = Bone::RightFoot;
        let yaw = -2.8;
        for (travel, pivot, accept) in [
            (Some(yaw + 0.08), 0.0, true),
            (None, 0.0, false),
            (Some(yaw + 0.4), 0.0, false),
            (Some(yaw), 0.18, false),
        ] {
            let mut step = StepMounting::default();
            step.start_with_trackers(at(0), StepMountingAlgorithm::Enhanced, [(bone, 1)]);
            let mut cue = None;
            for ms in (0..=18_000).step_by(20) {
                let t = ms as f32 * 0.001;
                let (z, a) = smooth_step_kinematics(t - 0.8, 1.0, -0.6);
                step.observe_head_pose(at(ms), Point::new(0.0, 1.6, z), Rotation::IDENTITY);
                if let Some(direction) = travel {
                    step.observe_tracker_acceleration(
                        1,
                        AccelerationSample {
                            at: at(ms),
                            acceleration: crate::yaw_rotation(direction)
                                .rotate_vector(Vector::Z.scale(a)),
                        },
                    );
                }
                let p = step.progress();
                if p.motion == StepMotion::Heels && p.prepare_seconds == 0 {
                    cue.get_or_insert(t);
                }
                let phase = cue.map_or(0.0, |start| ((t - start - 0.4) / 2.0).clamp(0.0, 1.0));
                let lift = (std::f32::consts::PI * phase).sin();
                let landing = ((phase - 0.9) * 10.0).clamp(0.0, 1.0);
                let twist = 0.10 * landing + pivot * (std::f32::consts::TAU * phase).sin();
                let pose = flexion(yaw, -0.96 * lift - 0.10 * landing)
                    * Rotation::from_axis_angle(Vector::Y, twist);
                step.observe_tracker_pose(1, at(ms), pose);
                step.advance(at(ms));
                if !step.measuring() || step.progress().retry > 0 {
                    if accept {
                        assert!((2.4..4.0).contains(&(t - cue.unwrap())));
                    }
                    break;
                }
            }
            assert!(cue.is_some());
            assert_eq!(step.progress().retry, u8::from(!accept));
            if accept {
                let fit = step.result(bone).unwrap();
                assert!(
                    fit.heading_alignment
                        .angle_between(crate::yaw_rotation(yaw))
                        < 0.01
                );
            } else {
                assert!(step.result(bone).is_none());
            }
        }
    }

    #[test]
    fn adjusting_a_foot_does_not_spend_the_heel_raise_retry() {
        let mut step = StepMounting::default();
        step.start_with_trackers(
            at(0),
            StepMountingAlgorithm::Enhanced,
            [(Bone::RightFoot, 1)],
        );
        let mut cue = None;
        for ms in (0..=12_000).step_by(10) {
            let t = ms as f32 * 0.001;
            let (z, _) = smooth_step_kinematics(t - 0.7, 1.0, -0.6);
            let p = step.progress();
            assert_eq!(p.retry, 0);
            if p.motion == StepMotion::Heels && p.prepare_seconds == 0 {
                cue.get_or_insert(t);
            }
            let pitch = cue.map_or(0.0, |start| {
                let dt = t - start;
                let pulse = |d: f32| (std::f32::consts::PI * d.clamp(0.0, 1.0)).sin();
                0.09 * pulse((dt - 0.3) / 0.3)
                    - 0.75 * pulse((dt - 2.0) / 1.8)
                    - 0.095 * (dt - 2.8).clamp(0.0, 1.0)
            });
            step.observe_head_pose(at(ms), Point::new(0.0, 1.65, z), Rotation::IDENTITY);
            step.observe_tracker_pose(1, at(ms), flexion(-1.2, pitch));
            step.advance(at(ms));
            if step.status() == StepMountingStatus::Done {
                break;
            }
        }
        assert_eq!(step.status(), StepMountingStatus::Done);
        let result = step.result(Bone::RightFoot).unwrap();
        assert!(
            result
                .heading_alignment
                .angle_between(crate::yaw_rotation(-1.2))
                < 0.01
        );
    }

    #[test]
    fn guided_waits_out_post_bend_wobble_without_spending_the_retry() {
        let bone = Bone::LeftUpperLeg;
        let mut step = StepMounting::default();
        step.start_with_trackers(at(0), StepMountingAlgorithm::Enhanced, [(bone, 1)]);
        let mut start = None;
        for ms in (0..=7200).step_by(20) {
            let (z, _) = smooth_step_kinematics(ms as f32 * 0.001 - 0.7, 1.0, -0.6);
            step.observe_head_pose(at(ms), Point::new(0.0, 1.6, z), Rotation::IDENTITY);
            let p = step.progress();
            let mut pitch = 0.0;
            if p.motion == StepMotion::Bend && p.prepare_seconds == 0 {
                let elapsed = ms - *start.get_or_insert(ms);
                pitch = match elapsed {
                    200..=1180 => (0.6
                        * (std::f32::consts::PI * (elapsed - 200) as f32 / 1000.0).sin())
                    .max(0.08),
                    1220..=1820 => if elapsed % 40 == 0 { 1.8_f32 } else { -1.8_f32 }.to_radians(),
                    _ => 0.0,
                };
            }
            step.observe_tracker_pose(1, at(ms), flexion(-0.4, pitch));
            step.advance(at(ms));
            assert_eq!(step.progress().retry, 0);
            if step.status() == StepMountingStatus::Done {
                assert!(ms - start.unwrap() > 1820);
                break;
            }
        }
        let result = step
            .result(bone)
            .expect("one bend followed by a quiet hold");
        assert!(
            result
                .heading_alignment
                .angle_between(crate::yaw_rotation(-0.4))
                < 0.01
        );
    }

    #[test]
    fn guided_bend_retry_requires_an_upright_start() {
        use Bone::{LeftLowerLeg, RightUpperLeg};
        for upright_retry in [false, true] {
            let mut step = StepMounting::default();
            step.start_with_trackers(
                at(0),
                StepMountingAlgorithm::Enhanced,
                [(LeftLowerLeg, 1), (RightUpperLeg, 2)],
            );
            let mut starts = [None; 2];
            for ms in (0..=24_000).step_by(20) {
                let (z, _) = smooth_step_kinematics(ms as f32 * 0.001 - 0.7, 1.0, -0.6);
                let p = step.progress();
                let mut squat = 0.0;
                if p.motion == StepMotion::Bend {
                    let elapsed = ms - *starts[usize::from(p.retry)].get_or_insert(ms);
                    let t = elapsed as f32 * 0.001;
                    let pulse = (std::f32::consts::PI * ((t - 2.4) / 1.6).clamp(0.0, 1.0)).sin();
                    squat = if p.retry == 0 {
                        // Stay down through timeout, then stand either before or after the retry cue.
                        ((t - 2.4) / 0.8).clamp(0.0, 1.0)
                    } else if upright_retry {
                        (1.0 - t).max(0.0) + pulse
                    } else {
                        1.0 - pulse
                    };
                }
                step.observe_head_pose(
                    at(ms),
                    Point::new(0.0, 1.637 - 0.17 * squat, z),
                    Rotation::IDENTITY,
                );
                step.observe_tracker_pose(1, at(ms), flexion(0.3, -0.32 * squat));
                step.observe_tracker_pose(2, at(ms), flexion(-0.7, 0.45 * squat));
                step.advance(at(ms));
                if !step.measuring() {
                    break;
                }
            }
            assert!(starts[1].is_some());
            for (bone, yaw) in [(LeftLowerLeg, 0.3), (RightUpperLeg, -0.7)] {
                if upright_retry {
                    assert!(
                        step.result(bone)
                            .unwrap()
                            .heading_alignment
                            .angle_between(crate::yaw_rotation(yaw))
                            < 0.01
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
    }

    #[test]
    fn bend_retries_the_weak_side_once_without_accepting_transition_motion() {
        use Bone::{LeftLowerLeg, RightLowerLeg};
        for recover in [false, true] {
            let mut step = StepMounting::default();
            step.start_with_trackers(
                at(0),
                StepMountingAlgorithm::Enhanced,
                [(LeftLowerLeg, 1), (RightLowerLeg, 2)],
            );
            let mut starts = [None; 2];
            for ms in (0..=15_000).step_by(20) {
                let t = ms as f32 * 0.001;
                let (z, _) = smooth_step_kinematics(t - 0.7, 1.0, -0.6);
                step.observe_head_pose(at(ms), Point::new(0.0, 1.65, z), Rotation::IDENTITY);
                let progress = step.progress();
                let mut left = 0.0;
                let mut right = 0.0;
                if progress.motion == StepMotion::Bend {
                    let retry = usize::from(progress.retry);
                    if retry == 1 {
                        assert_eq!(progress.bones[LeftLowerLeg.index()], Some(StepIssue::Ready));
                        if progress.prepare_seconds > 0 {
                            assert_eq!(
                                progress.bones[RightLowerLeg.index()],
                                Some(StepIssue::Weak)
                            );
                        }
                    }
                    let start = *starts[retry].get_or_insert(t);
                    let pulse = |delay: f32| {
                        (std::f32::consts::PI * ((t - start - delay) / 1.2).clamp(0.0, 1.0)).sin()
                    };
                    // The opposite-direction movement before the cue must never enter the fit.
                    left = -0.3 * pulse(2.4);
                    let amplitude = if recover && retry == 1 { 0.3 } else { 0.10 };
                    right = 0.5 * pulse(0.1) - amplitude * pulse(2.4);
                }
                step.observe_tracker_pose(1, at(ms), flexion(0.3, left));
                step.observe_tracker_pose(2, at(ms), flexion(-0.7, right));
                step.advance(at(ms));
                if matches!(
                    step.status(),
                    StepMountingStatus::Done | StepMountingStatus::Partial
                ) {
                    break;
                }
            }
            assert!(starts[1].is_some());
            assert!(step.result(LeftLowerLeg).is_some());
            assert_eq!(step.status(), StepMountingStatus::Done);
            assert!(
                step.result(RightLowerLeg)
                    .unwrap()
                    .heading_alignment
                    .angle_between(crate::yaw_rotation(-0.7))
                    < 0.01
            );
            assert_eq!(
                step.progress().bones[RightLowerLeg.index()],
                Some(if recover {
                    StepIssue::Ready
                } else {
                    StepIssue::ReadyEstimate
                })
            );
        }
    }

    #[test]
    fn repeating_a_bend_discards_the_false_start_and_keeps_the_other_leg() {
        use Bone::{LeftLowerLeg, RightLowerLeg};
        let mut step = StepMounting::default();
        step.start_with_trackers(
            at(0),
            StepMountingAlgorithm::Enhanced,
            [(LeftLowerLeg, 1), (RightLowerLeg, 2)],
        );
        let mut starts = [None; 3];
        for ms in (0..=18_000).step_by(20) {
            let (z, _) = smooth_step_kinematics(ms as f32 * 0.001 - 0.7, 1.0, -0.6);
            step.observe_head_pose(at(ms), Point::new(0.0, 1.65, z), Rotation::IDENTITY);
            let p = step.progress();
            let mut left = 0.0;
            let mut right = 0.0;
            if p.motion == StepMotion::Bend {
                let elapsed = ms - *starts[usize::from(p.retry)].get_or_insert(ms);
                let pulse = (std::f32::consts::PI
                    * ((elapsed as f32 - 2400.0) / 1200.0).clamp(0.0, 1.0))
                .sin();
                match p.retry {
                    0 => {
                        left = -0.3 * pulse;
                        right = -0.10 * pulse;
                    }
                    1 => {
                        right = 0.5 * pulse;
                        if elapsed == 3000 {
                            assert!(step.repeat_motion(at(ms), StepMotion::Bend, 1));
                            assert!(!step.repeat_motion(at(ms), StepMotion::Bend, 1));
                            assert_eq!(step.progress().prepare_seconds, 2);
                            assert_eq!(
                                step.progress().bones[LeftLowerLeg.index()],
                                Some(StepIssue::Ready)
                            );
                        }
                    }
                    _ => right = -0.3 * pulse,
                }
            }
            step.observe_tracker_pose(1, at(ms), flexion(0.3, left));
            step.observe_tracker_pose(2, at(ms), flexion(-0.7, right));
            step.advance(at(ms));
            if step.status() == StepMountingStatus::Done {
                break;
            }
        }
        assert!(starts[2].is_some());
        for (bone, yaw) in [(LeftLowerLeg, 0.3), (RightLowerLeg, -0.7)] {
            assert!(
                step.result(bone)
                    .unwrap()
                    .heading_alignment
                    .angle_between(crate::yaw_rotation(yaw))
                    < 0.01
            );
        }
    }

    #[test]
    fn step_weak_and_missing_acceleration_recover_without_redoing_the_torso() {
        recover_missing_acceleration(|_| 0);
    }

    #[test]
    fn paused_bend_keeps_the_completed_stride_and_finishes_the_same_cues() {
        recover_missing_acceleration(|step| {
            step.pause_motion();
            step.advance(at(42_800));
            step.resume_motion(at(42_800));
            40_000
        });
    }

    #[test]
    fn turning_during_a_bend_restarts_only_that_cue() {
        recover_missing_acceleration(|step| {
            let position = Point::new(0.0, 1.65, -0.6);
            for ms in (2820..=8200).step_by(20) {
                let turned = (5000..8200).contains(&ms);
                let yaw = if turned { 0.7 } else { 0.0 };
                step.observe_head_pose(at(ms), position, crate::yaw_rotation(yaw).into_space());
                step.observe_tracker_pose(1, at(ms), flexion(1.0, 0.6));
                step.advance(at(ms));
                if ms == 4980 {
                    assert_eq!(step.progress().prepare_seconds, 0);
                }
                if turned {
                    assert_eq!(step.progress().prepare_seconds, 2);
                    assert_eq!(step.phase_started, at(5000));
                }
            }
            5400
        });
    }

    fn recover_missing_acceleration(interrupt: impl Fn(&mut StepMounting) -> u64) {
        let mut step = StepMounting::default();
        let leg = Bone::RightLowerLeg;
        let chest = Bone::UpperChest;
        let hand = Bone::LeftHand;
        step.start_with_trackers(
            at(0),
            StepMountingAlgorithm::Enhanced,
            [(leg, 1), (chest, 2), (hand, 3)],
        );
        let yaw = -2.25;
        let mut offset = 0;
        for ms in (0..=12_500).step_by(20) {
            let t = ms as f32 / 1000.0;
            let (z, a) = smooth_step_kinematics(t - 0.7, 1.0, -0.6);
            let bend = (std::f32::consts::PI * ((t - 5.0) / 1.35).clamp(0.0, 1.0)).sin();
            let lift = (std::f32::consts::PI * ((t - 9.8) / 1.4).clamp(0.0, 1.0)).sin();
            let stamp = at(ms + offset);
            step.observe_head_pose(
                stamp,
                Point::new(0.0, 1.65 - 0.2 * bend, z),
                flexion(0.0, -0.5 * bend),
            );
            step.observe_tracker_pose(1, stamp, flexion(yaw, -0.45 * bend));
            step.observe_tracker_pose(2, stamp, Rotation::IDENTITY);
            step.observe_tracker_pose(3, stamp, flexion(0.84, lift));
            step.observe_tracker_acceleration(
                1,
                AccelerationSample {
                    at: stamp,
                    acceleration: Vector::ZERO,
                },
            );
            step.observe_tracker_acceleration(
                2,
                AccelerationSample {
                    at: stamp,
                    acceleration: Vector::Z.scale(a),
                },
            );
            step.advance(stamp);
            if ms == 2800 {
                assert_eq!(step.progress().motion, StepMotion::Bend);
                assert_eq!(step.progress().bones[chest.index()], Some(StepIssue::Ready));
                assert!(step.result(chest).is_none());
                offset = interrupt(&mut step);
                if offset != 0 {
                    assert_eq!(step.progress().motion, StepMotion::Bend);
                    assert_eq!(step.progress().prepare_seconds, 2);
                    assert_eq!(step.progress().retry, 0);
                    assert_eq!(step.progress().bones[chest.index()], Some(StepIssue::Ready));
                }
            }
            if ms == 7500 {
                assert_eq!(step.progress().motion, StepMotion::Arms);
                assert_eq!(step.progress().prepare_seconds, 2);
                assert_eq!(step.progress().retry, 0);
            }
        }
        assert_eq!(step.status(), StepMountingStatus::Done);
        for (bone, angle) in [(leg, yaw), (hand, 0.84), (chest, 0.0)] {
            assert!(
                step.result(bone)
                    .unwrap()
                    .heading_alignment
                    .angle_between(crate::yaw_rotation(angle))
                    < 0.01
            );
            assert_eq!(step.result(bone).unwrap().stride.is_some(), bone == chest);
        }
        step.record_applied(1, leg, Some(-65.0));
        step.record_applied(2, chest, Some(0.0));
        step.record_applied(99, hand, Some(42.0));
        assert_eq!(step.applied_yaw_deg()[leg.index()], Some(-65.0));
        assert_eq!(step.applied_yaw_deg()[chest.index()], Some(0.0));
        assert_eq!(step.applied_yaw_deg()[hand.index()], None);
        assert!(step.finish_application());
        assert_eq!(step.status(), StepMountingStatus::Partial);
        assert_eq!(
            step.progress().bones[hand.index()],
            Some(StepIssue::Unavailable)
        );
        assert!(step.result(hand).is_none());
    }

    #[test]
    fn step_discards_gaps_constant_signals_and_unsettled_endpoints() {
        let mut step = StepMounting::default();
        let bones = [
            Bone::Hip,
            Bone::UpperChest,
            Bone::LowerChest,
            Bone::UpperWaist,
        ];
        step.start_with_algorithm(at(0), StepMountingAlgorithm::Enhanced);
        feed_warmup(&mut step, &bones, Point::ORIGIN);
        for ms in (1400..=18_000).step_by(20) {
            let (z, a) = smooth_step_kinematics((ms - 1400) as f32 / 1000.0, 1.0, -0.6);
            step.observe_head(at(ms), Point::new(0.0, 0.0, z));
            for (i, bone) in bones.into_iter().enumerate() {
                let az = match i {
                    1 if (1700..2000).contains(&ms) => continue,
                    2 => 0.0,
                    3 if ms >= 2400 => {
                        if ms % 40 == 0 {
                            -2.0
                        } else {
                            2.0
                        }
                    }
                    _ => a,
                };
                step.observe_acceleration(
                    bone,
                    AccelerationSample {
                        at: at(ms),
                        acceleration: Vector::Z.scale(az),
                    },
                );
            }
            step.advance(at(ms));
        }
        assert_eq!(step.status(), StepMountingStatus::Partial);
        for (bone, issue) in bones.into_iter().zip([
            StepIssue::Ready,
            StepIssue::Gap,
            StepIssue::Weak,
            StepIssue::Moving,
        ]) {
            assert_eq!(step.progress().bones[bone.index()], Some(issue));
            assert_eq!(step.result(bone).is_some(), issue == StepIssue::Ready);
        }
        assert!(
            estimate_step_mounting(
                &[0, 1000].map(|ms| AccelerationSample {
                    at: at(ms),
                    acceleration: Vector::ZERO
                }),
                Vector::Z
            )
            .is_none()
        );
    }

    #[test]
    fn step_wait_begins_after_standing_and_ignores_earlier_sway() {
        for algorithm in [
            StepMountingAlgorithm::Quick,
            StepMountingAlgorithm::Enhanced,
        ] {
            for settles in [false, true] {
                let mut step = StepMounting::default();
                step.start_with_trackers(at(0), algorithm, [(Bone::Hip, 5)]);
                let deadline = if settles { 19_660 } else { 10_000 };
                for ms in (0..=deadline).step_by(20) {
                    let x = if settles && ms >= 9400 {
                        0.0
                    } else {
                        0.12 * (ms as f32 % 400.0 / 200.0 - 1.0).abs()
                    };
                    let shift = if ms >= 9680 { -0.025 } else { 0.0 };
                    let z = shift + smooth_step_kinematics(ms as f32 * 0.001 - 16.0, 0.6, -0.12).0;
                    step.observe_head_pose(at(ms), Point::new(x, 1.6, z), Rotation::IDENTITY);
                    step.observe_tracker_pose(5, at(ms), Rotation::IDENTITY);
                    step.advance(at(ms));
                    if ms < deadline && !(16_000..18_000).contains(&ms) {
                        assert_eq!(step.status(), StepMountingStatus::WaitingForMovement);
                    }
                }
                assert_eq!(step.status(), StepMountingStatus::ErrorTimeout);
            }
        }
    }

    #[test]
    fn a_shuffle_immediately_after_the_cue_does_not_include_the_walk_to_the_start() {
        for algorithm in [
            StepMountingAlgorithm::Quick,
            StepMountingAlgorithm::Enhanced,
        ] {
            let mut step = StepMounting::default();
            step.start_with_trackers(at(0), algorithm, [(Bone::Hip, 5)]);
            for ms in (0..=2200).step_by(20) {
                let t = ms as f32 * 0.001;
                let x = smooth_step_kinematics(t, 0.22, 0.24).0;
                let z = smooth_step_kinematics(t - 0.48, 0.18, -0.12).0;
                step.observe_head_pose(at(ms), Point::new(x, 1.6, z), Rotation::IDENTITY);
                step.observe_tracker_pose(5, at(ms), Rotation::IDENTITY);
                step.advance(at(ms));
                if ms == 680 {
                    assert_eq!(step.status(), StepMountingStatus::Recording);
                }
            }
            assert_eq!(step.status(), StepMountingStatus::WaitingForMovement);
            assert_eq!(step.progress().retry, 0);
            assert_eq!(step.progress().motion, StepMotion::Step);
        }
    }

    #[test]
    fn step_discards_shuffles_and_returning_sway_before_a_clean_stride() {
        for algorithm in [
            StepMountingAlgorithm::Quick,
            StepMountingAlgorithm::Enhanced,
        ] {
            let bone = Bone::UpperChest;
            let mut step = StepMounting::default();
            step.start_with_trackers(at(0), algorithm, [(bone, 5)]);
            for ms in (0..=7000).step_by(20) {
                let t = ms as f32 * 0.001;
                let shuffle = smooth_step_kinematics(t - 0.6, 0.6, -0.12).0;
                let sway = smooth_step_kinematics(t - 2.6, 0.5, 0.14).0
                    - smooth_step_kinematics(t - 3.1, 0.5, 0.14).0;
                let (z, a) = smooth_step_kinematics(t - 4.6, 1.0, -0.6);
                step.observe_head_pose(
                    at(ms),
                    Point::new(sway, 1.6, shuffle + z),
                    Rotation::IDENTITY,
                );
                step.observe_tracker_pose(5, at(ms), Rotation::IDENTITY);
                step.observe_tracker_acceleration(
                    5,
                    AccelerationSample {
                        at: at(ms),
                        acceleration: Vector::Z.scale(if ms == 3200 { f32::NAN } else { a }),
                    },
                );
                step.advance(at(ms));
                if matches!(ms, 1200 | 3200) {
                    assert_eq!(step.status(), StepMountingStatus::Recording);
                }
                if matches!(ms, 2400 | 4400) {
                    assert_eq!(step.status(), StepMountingStatus::WaitingForMovement);
                    assert_eq!(
                        (step.progress().retry, step.progress().prepare_seconds),
                        (0, 0)
                    );
                }
            }
            assert_eq!(step.status(), StepMountingStatus::Done);
            let alignment = step.result(bone).unwrap().heading_alignment;
            assert!(alignment.angle_between(Rotation::IDENTITY) < 0.01);
        }
    }

    #[test]
    fn a_gap_during_the_countdown_requires_a_new_neutral_pose() {
        for recover in [false, true] {
            let bone = Bone::LeftLowerLeg;
            let mut step = StepMounting::default();
            step.start_with_trackers(at(0), StepMountingAlgorithm::Enhanced, [(bone, 5)]);
            let mut cue = None;
            for ms in (0..=6000).step_by(20) {
                let z = smooth_step_kinematics(ms as f32 * 0.001 - 0.8, 1.0, -0.6).0;
                step.observe_head_pose(at(ms), Point::new(0.0, 1.6, z), Rotation::IDENTITY);
                if step.progress().motion == StepMotion::Bend {
                    cue.get_or_insert(ms);
                }
                let gap = cue.map(|start| start + if recover { 1400 } else { 1900 });
                if gap == Some(ms) {
                    step.tracker_gap(5);
                } else if recover || gap.is_none_or(|at| ms < at) {
                    step.observe_tracker_pose(5, at(ms), Rotation::IDENTITY);
                }
                step.advance(at(ms));
                if cue.is_some() && step.progress().prepare_seconds == 0 {
                    break;
                }
            }
            assert_eq!(step.progress().motion, StepMotion::Bend);
            assert_eq!(step.progress().prepare_seconds, 0);
            assert_eq!(
                step.accepts_held_pose(bone, at(cue.unwrap() + 2000)),
                recover
            );
        }
    }

    #[test]
    fn guided_repeat_waits_for_a_stride_before_timing_the_recording() {
        let mut step = StepMounting::default();
        step.start_with_trackers(at(0), StepMountingAlgorithm::Enhanced, [(Bone::Hip, 5)]);
        for ms in (0..=24_100).step_by(20) {
            let z = -0.0004 * (ms as f32 - 11_800.0).max(0.0);
            step.observe_head_pose(at(ms), Point::new(0.0, 1.6, z), Rotation::IDENTITY);
            step.observe_tracker_pose(5, at(ms), Rotation::IDENTITY);
            step.advance(at(ms));
            if ms == 400 {
                assert!(step.repeat_motion(at(ms), StepMotion::Step, 0));
            }
            if ms == 23_980 {
                assert_eq!(step.status(), StepMountingStatus::Recording);
            }
        }
        assert_eq!(step.status(), StepMountingStatus::ErrorTimeout);
        assert_eq!(step.progress().retry, 1);
    }

    #[test]
    fn step_rejects_head_recenter_invalid_position_and_stale_reference_even_while_tilted() {
        let tilt = flexion(0.0, 0.5);
        for rotation in [Rotation::IDENTITY, tilt] {
            for z in [Some(0.6), Some(f32::NAN), None] {
                let mut step = StepMounting::default();
                step.start_with_trackers(at(0), StepMountingAlgorithm::Enhanced, [(Bone::Hip, 5)]);
                step.observe_head_pose(at(0), Point::ORIGIN, Rotation::IDENTITY);
                step.observe_head_pose(at(20), Point::ORIGIN, rotation);
                if let Some(z) = z {
                    step.observe_head_pose(at(40), Point::new(0.0, 0.0, z), rotation);
                } else {
                    step.advance(at(230));
                }
                assert_eq!(step.status(), StepMountingStatus::ErrorHeadTracking);
                assert!(step.result(Bone::Hip).is_none());
            }
        }
    }

    #[test]
    fn interrupted_stride_matches_a_clean_fit_after_looking_up() {
        let bone = Bone::UpperChest;
        let fit = |algorithm, interrupted| {
            let mut step = StepMounting::default();
            let start = if interrupted { 0 } else { 12_040 };
            step.start_with_trackers(at(start), algorithm, [(bone, 5)]);
            if interrupted {
                for ms in (0..=12_000).step_by(20) {
                    let x = smooth_step_kinematics(ms as f32 * 0.001 - 0.5, 1.0, 0.6).0;
                    let tilt = ((ms as f32 - 980.0) * 0.005).clamp(0.0, 0.5);
                    let head = if ms < 6000 {
                        flexion(0.0, tilt)
                    } else {
                        flexion(std::f32::consts::FRAC_PI_2, tilt)
                    };
                    step.observe_head_pose(at(ms), Point::new(x.min(0.6 - x), 1.6, 0.0), head);
                    step.observe_tracker_pose(5, at(ms), flexion(0.8, tilt));
                    step.observe_tracker_acceleration(
                        5,
                        AccelerationSample {
                            at: at(ms),
                            acceleration: Vector::X.scale(8.0),
                        },
                    );
                    step.advance(at(ms));
                    if ms == 1000 {
                        assert_eq!(step.status(), StepMountingStatus::Recording);
                    }
                }
                assert_eq!(step.status(), StepMountingStatus::WaitingForMovement);
                assert_eq!(step.progress().motion, StepMotion::Stand);
                assert_eq!(step.phase_started, at(1060));
                assert!(step.head_samples.is_empty() && step.head_preroll.is_empty());
                assert!(step.movement[bone.index()].poses.is_empty());
                assert!(step.tracker_samples[bone.index()].is_empty());
                assert!(step.accel_preroll[bone.index()].is_empty());
                step.observe_head_pose(at(12_020), Point::new(0.0, 1.6, 0.0), Rotation::IDENTITY);
            }
            let basis = crate::yaw_rotation(-0.6);
            for ms in (0..=3200).step_by(20) {
                let stamp = at(12_040 + ms);
                let (z, a) = smooth_step_kinematics(ms as f32 * 0.001 - 0.8, 1.0, -0.6);
                step.observe_head_pose(stamp, Point::new(0.0, 1.6, z), Rotation::IDENTITY);
                step.observe_tracker_pose(5, stamp, Rotation::IDENTITY);
                step.observe_tracker_acceleration(
                    5,
                    AccelerationSample {
                        at: stamp,
                        acceleration: basis.rotate_vector(Vector::Z.scale(a)),
                    },
                );
                step.advance(stamp);
            }
            assert_eq!(step.status(), StepMountingStatus::Done);
            assert_eq!(step.progress().retry, 0);
            step.result(bone).unwrap()
        };
        for algorithm in [
            StepMountingAlgorithm::Quick,
            StepMountingAlgorithm::Enhanced,
        ] {
            assert_eq!(fit(algorithm, true), fit(algorithm, false));
        }
    }

    #[test]
    fn step_reacquires_a_stable_heading_after_turning_away_from_a_menu() {
        for algorithm in [
            StepMountingAlgorithm::Quick,
            StepMountingAlgorithm::Enhanced,
        ] {
            let mut step = StepMounting::default();
            step.start_with_algorithm(at(0), algorithm);
            for ms in (0..=1680).step_by(20) {
                let yaw = ((1400.0 - ms as f32) * 0.001).clamp(0.0, 1.0);
                step.observe_head_pose(
                    at(ms),
                    Point::ORIGIN,
                    crate::yaw_rotation(yaw).into_space(),
                );
                step.advance(at(ms));
                if (800..=1500).contains(&ms) {
                    assert_eq!(step.progress().motion, StepMotion::Stand);
                }
            }
            assert_eq!(step.progress().motion, StepMotion::Step);
            assert!(
                step.reference_yaw
                    .unwrap()
                    .angle_between(Rotation::IDENTITY)
                    < 0.03
            );
            step.observe_head_pose(
                at(1700),
                Point::ORIGIN,
                crate::yaw_rotation(0.3).into_space(),
            );
            assert_eq!(step.progress().motion, StepMotion::Stand);
            for ms in (1720..=11_980).step_by(20) {
                step.observe_head_pose(at(ms), Point::ORIGIN, Rotation::IDENTITY);
                step.advance(at(ms));
            }
            assert_eq!(step.status(), StepMountingStatus::WaitingForMovement);
            step.advance(at(12_000));
            assert_eq!(step.status(), StepMountingStatus::ErrorTimeout);
        }
    }

    #[test]
    fn torso_integrates_weight_transfer_before_the_head_recording_window() {
        let mut step = StepMounting::default();
        let bones = [(Bone::UpperChest, 0.47), (Bone::Hip, -0.68)];
        step.start_with_algorithm(at(0), StepMountingAlgorithm::Enhanced);
        for ms in (0..=5200).step_by(10) {
            let t = ms as f32 / 1000.0 - 1.3;
            let (x1, a1) = smooth_step_kinematics(t, 1.0, 0.075);
            let (x2, a2) = smooth_step_kinematics(t - 1.0, 0.9, -0.075);
            let (z, az) = smooth_step_kinematics(t - 0.7, 1.4, -0.52);
            step.observe_head(at(ms), Point::new(x1 + x2, 1.6, z));
            for (bone, yaw) in bones {
                step.observe_acceleration(
                    bone,
                    AccelerationSample {
                        at: at(ms),
                        acceleration: crate::yaw_rotation(yaw).rotate_vector(Vector::new(
                            a1 + a2,
                            0.0,
                            az,
                        )) + Vector::new(0.07, 0.0, -0.03),
                    },
                );
            }
            step.advance(at(ms));
        }
        for (bone, yaw) in bones {
            let result = step.result(bone).expect("complete torso stride");
            assert!(
                result
                    .heading_alignment
                    .angle_between(crate::yaw_rotation(yaw))
                    < 2_f32.to_radians(),
                "{bone:?}: {result:?}"
            );
        }
    }

    #[test]
    fn guided_squat_replaces_lean_only_with_matching_torso_travel() {
        use Bone::{Hip, LeftLowerLeg, UpperChest};
        for (offset, gap, skip) in [(0.0, false, true), (1.5, false, false), (0.0, true, false)] {
            let mut step = StepMounting::default();
            step.start_with_trackers(
                at(0),
                StepMountingAlgorithm::Enhanced,
                [(Hip, 1), (UpperChest, 2), (LeftLowerLeg, 3)],
            );
            let mut cue = None;
            let torso = [(Hip, 3.04), (UpperChest, -0.76)];
            for ms in (0..=9000).step_by(20) {
                let t = ms as f32 * 0.001;
                let (z, a) = smooth_step_kinematics(t - 0.8, 1.0, -0.6);
                let p = step.progress();
                if p.motion == StepMotion::Bend && p.prepare_seconds == 0 {
                    cue.get_or_insert(t);
                }
                let bend = cue.map_or(0.0, |start| {
                    (std::f32::consts::PI * ((t - start - 0.4) / 1.6).clamp(0.0, 1.0)).sin()
                });
                step.observe_head_pose(
                    at(ms),
                    Point::new(0.0, 1.6 - 0.2 * bend, z),
                    Rotation::IDENTITY,
                );
                for (id, (_, yaw)) in torso.into_iter().enumerate() {
                    let id = id as u64 + 1;
                    let noise = if ms < 1800 {
                        0.0
                    } else if ms % 40 == 0 {
                        0.6
                    } else {
                        -0.6
                    };
                    step.observe_tracker_acceleration(
                        id,
                        AccelerationSample {
                            at: at(ms),
                            acceleration: crate::yaw_rotation(yaw + 0.1)
                                .rotate_vector(Vector::Z.scale(a) + Vector::Y.scale(noise)),
                        },
                    );
                    step.observe_tracker_pose(id, at(ms), flexion(yaw + offset, -0.5 * bend));
                    if gap && id == 1 && bend > 0.8 {
                        step.tracker_gap(id);
                    }
                }
                step.observe_tracker_pose(3, at(ms), flexion(1.1, -0.4 * bend));
                step.advance(at(ms));
                if !step.measuring() || step.progress().motion == StepMotion::Lean {
                    break;
                }
            }
            assert!(cue.is_some());
            assert_eq!(step.progress().retry, 0);
            if skip {
                assert_eq!(step.status(), StepMountingStatus::Done);
                assert_eq!(step.progress().motion, StepMotion::Bend);
                for (bone, yaw) in torso {
                    let fit = step.result(bone).unwrap();
                    assert!(
                        fit.heading_alignment
                            .angle_between(crate::yaw_rotation(yaw))
                            < 0.01
                    );
                }
            } else {
                assert_eq!(step.progress().motion, StepMotion::Lean);
            }
        }
    }

    #[test]
    fn bend_refines_only_clear_torso_hinges_near_the_stride_estimate() {
        use Bone::{Hip, LeftLowerLeg, UpperChest};
        for (amplitude, offset, gap, refine) in [
            (0.48, 0.0, false, true),
            (0.15, 0.0, false, false),
            (0.48, 1.1, false, false),
            (-0.48, 0.0, false, false),
            (0.48, 0.0, true, false),
        ] {
            let mut step = StepMounting::default();
            step.start_with_trackers(
                at(0),
                StepMountingAlgorithm::Enhanced,
                [(UpperChest, 0), (Hip, 1), (LeftLowerLeg, 2)],
            );
            let mut cue = None;
            let torsos = [(UpperChest, 3.04), (Hip, -0.76)];
            for ms in (0..=9000).step_by(10) {
                let t = ms as f32 * 0.001;
                let (z, a) = smooth_step_kinematics(t - 1.0, 1.2, -0.56);
                let progress = step.progress();
                if progress.motion == StepMotion::Bend && progress.prepare_seconds == 0 {
                    cue.get_or_insert(t);
                }
                let bend = cue.map_or(0.0, |s| {
                    (std::f32::consts::PI * ((t - s - 0.5) / 2.0).clamp(0.0, 1.0))
                        .sin()
                        .powi(2)
                });
                step.observe_head_pose(
                    at(ms),
                    Point::new(0.0, 1.6 - 0.2 * bend, z),
                    Rotation::IDENTITY,
                );
                for (id, (_, yaw)) in torsos.into_iter().enumerate() {
                    let id = id as u64;
                    step.observe_tracker_acceleration(
                        id,
                        AccelerationSample {
                            at: at(ms),
                            acceleration: crate::yaw_rotation(yaw + 0.2)
                                .rotate_vector(Vector::Z.scale(a)),
                        },
                    );
                    step.observe_tracker_pose(id, at(ms), flexion(yaw + offset, -amplitude * bend));
                    if gap && bend > 0.8 {
                        step.tracker_gap(id);
                    }
                }
                step.observe_tracker_pose(2, at(ms), flexion(1.45, -0.35 * bend));
                step.advance(at(ms));
                if step.status() == StepMountingStatus::Done {
                    break;
                }
            }
            assert_eq!(step.status(), StepMountingStatus::Done);
            assert_eq!(step.progress().motion, StepMotion::Bend);
            for (bone, yaw) in torsos {
                let result = step.result(bone).unwrap();
                let expected = if refine { yaw } else { yaw + 0.2 };
                assert!(
                    result
                        .heading_alignment
                        .angle_between(crate::yaw_rotation(expected))
                        < 0.01,
                    "{bone:?} {result:?}"
                );
            }
        }
    }

    #[test]
    fn step_mounting_handles_lateral_sway_before_forward_step() {
        let bone = Bone::UpperChest;
        let true_yaw = 35.0_f32.to_radians();
        let mount_rot: Rotation<WorldSpace, WorldSpace> =
            Rotation::from_euler_yxz(0.0, true_yaw, 0.0);
        let mut step = StepMounting::default();
        step.start_with_algorithm(at(0), StepMountingAlgorithm::Enhanced);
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
        step.start_with_algorithm(at(0), StepMountingAlgorithm::Enhanced);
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

        assert_eq!(step.progress().retry, 1);
        assert_eq!(step.progress().prepare_seconds, 2);
        let pause_end = t_ms + 2600;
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
        step.start_with_algorithm(at(0), StepMountingAlgorithm::Enhanced);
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
        cal.start(at(0), None);
        cal.observe_controller(at(0), 0, 0.02, 0.0);
        cal.observe_controller(at(5), 0, 0.5, 0.0);
        for ms in (16..=320).step_by(16) {
            cal.observe_controller(at(ms), 0, 0.02, 0.0);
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
        step.start_with_algorithm(at(0), StepMountingAlgorithm::Enhanced);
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
        step.start_with_algorithm(at(0), StepMountingAlgorithm::Enhanced);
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
        let seg2_start = t_ms + 2400;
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
    fn step_mounting_keeps_good_torso_on_timeout_when_arm_never_correlates() {
        let chest = Bone::UpperChest;
        let hand = Bone::RightHand;
        let mut step = StepMounting::default();
        step.start_with_algorithm(at(0), StepMountingAlgorithm::Enhanced);
        feed_warmup(&mut step, &[chest, hand], Point::ORIGIN);

        let mut t_ms = 1400_u64;
        while t_ms <= 18_000 {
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
            if step.status() == StepMountingStatus::Partial {
                break;
            }
            t_ms += 20;
        }
        assert_eq!(step.status(), StepMountingStatus::Partial);
        assert!(step.result(chest).is_some());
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
        step.start_with_algorithm(at(0), StepMountingAlgorithm::Enhanced);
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
        drop_step.start_with_algorithm(at(0), StepMountingAlgorithm::Enhanced);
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
        use dangofbt_domain::{ActiveStatus, RawRotation, ResetKind, SensorSpace, TrackerStatus};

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
            manager.step_mounting.observe_head_pose(
                t,
                Point::new(0.0, 1.65, 0.0),
                Rotation::IDENTITY,
            );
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
            manager.step_mounting.observe_head_pose(
                at(ms),
                Point::new(0.0, 1.65, sz),
                Rotation::IDENTITY,
            );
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
        let expected: Rotation<dangofbt_domain::BoneSpace, WorldSpace> = t_pose_rot.into_space();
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
        step.start_with_algorithm(at(0), StepMountingAlgorithm::Enhanced);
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
        step.start_with_algorithm(at(0), StepMountingAlgorithm::Enhanced);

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
        step.start_with_algorithm(at(0), StepMountingAlgorithm::Enhanced);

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
                            // Opposite arm swing cancels part of the gain error on this side.
                            Vector::new(lat_wobble, 0.0, az * 1.42 + yaw_osc)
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
            "multi-step cautious T-pose walk must succeed: {:?}, path {}",
            bones_and_yaws.map(|(b, _)| (b, step.progress().bones[b.index()])),
            step.total_head_path_metres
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
                res.stride.unwrap().error_metres > min_exercised_err,
                "{bone:?}: test must exercise error > {min_exercised_err:.2} m cap, got {:.3} m",
                res.stride.unwrap().error_metres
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
        paused.start_with_algorithm(at(0), StepMountingAlgorithm::Enhanced);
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
        cont.start_with_algorithm(at(0), StepMountingAlgorithm::Enhanced);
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
            step.start_with_algorithm(at(0), StepMountingAlgorithm::Enhanced);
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
            let step2_start_ms = t_ms + 2300;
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
        step.start_with_algorithm(at(0), StepMountingAlgorithm::Enhanced);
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
        let step2_start = t_ms + 2300;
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
