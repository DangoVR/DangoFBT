use std::time::Duration;

use slimevr_domain::{
    BONE_COUNT, Bone, BoneSpace, Metres, MonoTime, Point, Rotation, Vector, WorldSpace,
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
        let y = sample.position.0[1];
        if y > 0.10 {
            self.stability = Stability::default();
            return;
        }
        let forward = sample.rotation.rotate_vector(Vector::Z.scale(-1.0));
        if -forward.0[1] < 0.5 {
            self.status = WaitingForControllerPitch;
            self.stability = Stability::default();
            return;
        }
        self.floor = Some(self.floor.map_or(y, |floor| floor.min(y)));
        if self.stability.update(at, sample.position, 0.005) >= Duration::from_millis(300) {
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
}

/// Step Mounting state as shown to the user.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum StepMountingStatus {
    #[default]
    None,
    WaitingForMovement,
    Recording,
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

/// Sans-I/O Step Mounting session with fixed per-bone storage.
#[derive(Debug)]
pub struct StepMounting {
    status: StepMountingStatus,
    phase_started: MonoTime,
    movement: [Option<Movement>; BONE_COUNT],
    strides: [Option<Stride>; BONE_COUNT],
    first_head: Option<Point<WorldSpace>>,
    last_head: Option<Point<WorldSpace>>,
    results: [Option<StepMountingResult>; BONE_COUNT],
}

impl Default for StepMounting {
    fn default() -> Self {
        Self {
            status: StepMountingStatus::None,
            phase_started: MonoTime::ZERO,
            movement: std::array::from_fn(|_| None),
            strides: std::array::from_fn(|_| None),
            first_head: None,
            last_head: None,
            results: [None; BONE_COUNT],
        }
    }
}

impl StepMounting {
    /// Starts a new session and waits for movement of an IMU-only tracker.
    pub fn start(&mut self, at: MonoTime) {
        *self = Self {
            status: StepMountingStatus::WaitingForMovement,
            phase_started: at,
            ..Self::default()
        };
    }

    /// Discards the session and any results.
    pub fn cancel(&mut self) {
        *self = Self::default();
    }

    /// Records headset displacement once movement has started.
    pub fn observe_head(&mut self, position: Point<WorldSpace>) {
        if self.status == StepMountingStatus::Recording {
            self.first_head.get_or_insert(position);
            self.last_head = Some(position);
        }
    }

    /// Accepts an assigned, active, non-positional tracker's acceleration.
    pub fn observe_acceleration(&mut self, bone: Bone, sample: AccelerationSample) {
        let index = bone.index();
        if matches!(
            self.status,
            StepMountingStatus::WaitingForMovement | StepMountingStatus::Recording
        ) {
            self.movement[index]
                .get_or_insert_with(|| Movement::new(sample.at))
                .observe(sample);
            // Include the event bringing the recording to rest, not any event after processing.
            if self.status == StepMountingStatus::Recording {
                self.strides[index]
                    .get_or_insert_with(|| Stride::new(sample.at))
                    .record(sample);
            }
            self.advance(sample.at);
            if self.status == StepMountingStatus::Recording && self.strides[index].is_none() {
                self.strides[index] = Some(Stride::new(sample.at));
            }
        }
    }

    /// Advances the current phase and evaluates the fit once recording ends.
    pub fn advance(&mut self, at: MonoTime) {
        use StepMountingStatus::*;
        let elapsed = at.checked_since(self.phase_started).unwrap_or_default();
        match self.status {
            WaitingForMovement => {
                if elapsed >= Duration::from_secs(10) {
                    self.status = ErrorTimeout;
                } else if self.motion() >= 0.4 {
                    self.status = Recording;
                    self.phase_started = at;
                }
            }
            Recording => {
                if elapsed >= Duration::from_secs(8) {
                    self.status = ErrorTimeout;
                } else if elapsed >= Duration::from_secs(3) && self.motion() < 0.3 {
                    self.status = Processing;
                }
            }
            Processing => self.finish(),
            _ => {}
        }
    }

    fn motion(&self) -> f32 {
        self.movement
            .iter()
            .flatten()
            .map(|m| m.motion)
            .fold(0.0, f32::max)
    }

    fn finish(&mut self) {
        use StepMountingStatus::*;
        let (Some(first), Some(last)) = (self.first_head, self.last_head) else {
            self.status = ErrorNoData;
            return;
        };
        for (output, stride) in self.results.iter_mut().zip(&self.strides) {
            *output = stride
                .as_ref()
                .and_then(|stride| stride.estimate(last - first));
        }
        self.status = if self
            .results
            .iter()
            .flatten()
            .any(|it| it.error_metres >= 0.4)
        {
            ErrorThresholdExceeded
        } else if self.results.iter().all(Option::is_none) {
            ErrorNoData
        } else {
            Done
        };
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
            step.observe_head(Point::ORIGIN);
            for ms in (1340..=4340).step_by(20) {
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
                    step.observe_head(Point::new(0.0, 0.0, head_distance));
                }
                step.advance(at(ms));
            }
            assert_eq!(step.status(), expected);
            assert_eq!(
                step.result(bone).is_some(),
                expected == StepMountingStatus::Done
            );
        }
    }
}
