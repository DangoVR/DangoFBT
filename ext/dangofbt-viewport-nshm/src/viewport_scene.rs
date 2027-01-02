use std::cell::RefCell;
use std::collections::VecDeque;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{LazyLock, Mutex};
use std::time::{Duration, Instant};

use dangofbt_domain::{
    ActiveStatus, AnkleOffsetMode, ArmReachError, BONE_COUNT, BindingOffset, Bone, BoneRegion,
    BoneSide, BoneSpace, BoneState, ChestOutputAnchor, FootOutputAnchor, GAME_OFFSET_BONES,
    GameOffsets, GamePose, GameProportions, GameSupport, HipOutputAnchor, Metres, Point, Rotation,
    SensorSpace, SkeletonProportions, TrackerKey, TrackerStatus, Vector, WorldSpace, game_pose,
};
use dangofbt_host::{
    EngineHandle, OverviewCadence, OverviewSubscription, TelemetrySample, TelemetryTopic,
};
use dangofbt_state::TrackerSummary;
use dangofbt_viewport::camera::OrbitCamera;
use dangofbt_viewport::frame::{RgbaFrame, ViewportTargetSpec, render_skeleton_preview_rgba_into};
use dangofbt_viewport::imu_scene::{
    ACCEL_DIRECTIONS, ImuCalibrationOverlay, ImuTelemetryView, MAG_DIRECTIONS, MAX_MAG_TRAIL,
    build_imu_grid_into, build_imu_lines_into, imu_view_projection_matrix,
};
use dangofbt_viewport::skeleton_scene::{
    GameMarker, GameOverlay, LineSegmentVertex, RigidPartInstance, build_skeleton_instances_into,
    draw_tracker_case,
};
use dangofbt_viewport::{CameraPreset, ImuModelKind, SkeletonStyle, StagedSkeletonPose};
use serde::Deserialize;

use dangofbt_native_core::replay_mailbox::{refresh_replay, share_replay};
use dangofbt_native_core::runtime_singleton::try_shared_engine_handle;
use dangofbt_native_core::viewport_presenter::{
    GameInputs, Generation, ImuSample, ViewportPresenter, preview_target_spec,
};
use dangofbt_native_core::wire_core::{
    WireBone, ankle_mode, chest_anchor, game_points_cm, hip_anchor,
};

mod picking;

const FRAME_INTERVAL: Duration = Duration::from_millis(25);
const CALIBRATION_INTERVAL: Duration = Duration::from_nanos(1_000_000_000 / 60);
const COVERAGE_INTERVAL: Duration = Duration::from_millis(100);
const THROTTLED_INTERVAL: Duration = Duration::from_millis(66);
const STANDING_HEIGHT: f32 = SkeletonProportions::DEFAULT_HEIGHT.0 / 0.936;

type Matrix = [[f32; 4]; 4];

#[derive(Default, Deserialize)]
#[serde(default, rename_all = "camelCase", bound(deserialize = "'de: 'a"))]
struct Config<'a> {
    scene: Option<&'a str>,
    game_point: Option<GamePoint>,
    pick: Option<picking::Pick>,
    replay: bool,
    replay_side: Option<ReplaySide>,
    guide_motion: Option<&'a str>,
    guide_view: Option<&'a str>,
    guide_run: Option<f64>,
    guide_loop: bool,
    guide_playing: bool,
    style_mode: Option<&'a str>,
    camera_preset: Option<&'a str>,
    tracker_key: Option<&'a str>,
    imu_model: Option<&'a str>,
    calibration_guide: Option<CalibrationGuideConfig<'a>>,
    paused: bool,
    throttled: bool,
    width: f32,
    height: f32,
    reset_camera: u64,
    camera: CameraInput,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct CalibrationGuideConfig<'a> {
    #[serde(default)]
    pub session_key: Option<String>,
    mode: &'a str,
    axis: Option<&'a str>,
    target_turns: Option<f32>,
    firmware_completed_count: Option<u32>,
    #[serde(default = "default_guide_active")]
    active: bool,
    #[serde(default)]
    reset_token: u64,
}

fn default_guide_active() -> bool {
    false
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
enum CalibrationMode {
    Accel18,
    MagSphere,
    GyroAxis,
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct CalibrationRun {
    mode: CalibrationMode,
    axis: u8,
    reset_token: u64,
}

impl CalibrationGuideConfig<'_> {
    fn run(&self) -> Option<CalibrationRun> {
        Some(CalibrationRun {
            mode: match self.mode {
                "accel18" => CalibrationMode::Accel18,
                "magSphere" => CalibrationMode::MagSphere,
                "gyroAxis" => CalibrationMode::GyroAxis,
                _ => return None,
            },
            axis: match self.axis {
                None | Some("x") => 0,
                Some("y") => 1,
                Some("z") => 2,
                _ => return None,
            },
            reset_token: self.reset_token,
        })
    }
}

#[derive(Clone, Copy, serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct CalibrationCoverage {
    mode: CalibrationMode,
    covered: u32,
    total: u32,
    turns: f32,
    target_turns: f32,
    rate_dps: f32,
}

#[derive(Clone, Copy, PartialEq)]
struct Dwell {
    direction: Vector<SensorSpace>,
    start_ms: f64,
    progress: f32,
    duplicate: bool,
}

#[derive(Clone, Default)]
struct CalibrationCoverageTracker {
    covered_mask: u32,
    firmware_completed_count: Option<u32>,
    captured_poses: Vec<[f32; 3]>,
    mag_trail: VecDeque<[f32; 3]>,
    live_dir: Option<[f32; 3]>,
    observed_accel: bool,
    dwell: Option<Dwell>,
    previous_rotation: Option<Rotation<SensorSpace, WorldSpace>>,
    spin_axis: Option<[f32; 3]>,
    last_sample_ms: Option<f64>,
    primed: bool,
    accumulated_rad: f64,
    rate_dps: f32,
    target_turns: f32,
    last_event: Option<(Instant, CalibrationCoverage)>,
    reset_event: bool,
}

struct SavedCalibrationGuide {
    session_key: String,
    owner: u64,
    run: CalibrationRun,
    reported_poses: Option<u32>,
    coverage: CalibrationCoverageTracker,
}

const MAX_SAVED_GUIDES: usize = 16;
static NEXT_SCENE_ID: AtomicU64 = AtomicU64::new(1);
static SAVED_GUIDES: Mutex<Vec<SavedCalibrationGuide>> = Mutex::new(Vec::new());

impl SavedCalibrationGuide {
    fn matches(&self, key: &str, run: CalibrationRun) -> bool {
        self.session_key == key && self.run.mode == run.mode && self.run.axis == run.axis
    }

    fn restore(
        key: &str,
        owner: u64,
        run: CalibrationRun,
        reported: Option<u32>,
    ) -> (CalibrationCoverageTracker, Option<u32>) {
        let mut guides = SAVED_GUIDES
            .lock()
            .expect("calibration guide lock poisoned");
        let index = guides.iter().position(|g| g.matches(key, run));
        if let Some(i) = index {
            // A retiring renderer may still receive config updates after its replacement mounts.
            let saved = &guides[i];
            if saved.owner > owner {
                return if saved.run == run {
                    (saved.coverage.clone(), saved.reported_poses)
                } else {
                    (CalibrationCoverageTracker::default(), reported)
                };
            }
            let mut saved = guides.remove(i);
            saved.owner = owner;
            if saved.run.reset_token == run.reset_token {
                let restored = (saved.coverage.clone(), saved.reported_poses);
                guides.push(saved);
                return restored;
            }
        }
        if guides.len() == MAX_SAVED_GUIDES {
            guides.remove(0);
        }
        let reported_poses = if index.is_some() { reported } else { None };
        guides.push(Self {
            session_key: key.to_owned(),
            owner,
            run,
            reported_poses,
            coverage: CalibrationCoverageTracker::default(),
        });
        (
            CalibrationCoverageTracker {
                reset_event: true,
                ..Default::default()
            },
            reported_poses,
        )
    }
}

fn sensor_vector([x, y, z]: [f32; 3]) -> Vector<SensorSpace> {
    Vector::new(x, y, z)
}

fn gravity_dir(accel: [f32; 3]) -> Option<Vector<SensorSpace>> {
    let a = sensor_vector(accel);
    let magnitude = a.length();
    (7.0..=12.5)
        .contains(&magnitude)
        .then(|| a.scale(magnitude.recip()))
}

fn rotation_gravity(xyzw: [f32; 4]) -> Option<Vector<SensorSpace>> {
    let rotation = Rotation::try_from_xyzw(xyzw).ok()?;
    Some(rotation.inverse().rotate_vector(Vector::<WorldSpace>::Y))
}

fn nearest_patch(dir: Vector<SensorSpace>, patches: &[[f32; 3]], min_dot: f32) -> Option<u8> {
    let mut nearest = None;
    let mut best = min_dot;
    for (i, &patch) in patches.iter().enumerate() {
        let dot = dir.dot(sensor_vector(patch));
        if dot >= best {
            nearest = Some(i as u8);
            best = dot;
        }
    }
    nearest
}

impl CalibrationCoverageTracker {
    const DWELL_MS: f64 = 600.0;
    const MIN_POSE_DOT: f32 = 0.90;
    const SAMPLE_GAP_MS: f64 = 250.0;
    const ACCEL_GAP_MS: f64 = 2500.0;

    fn stop_motion(&mut self) {
        self.observed_accel = false;
        self.dwell = None;
        self.previous_rotation = None;
        self.rate_dps = 0.0;
    }

    fn interrupt(&mut self) {
        self.stop_motion();
        self.live_dir = None;
        self.last_sample_ms = None;
    }

    fn duplicate_pose(&self, dir: Vector<SensorSpace>) -> bool {
        self.captured_poses
            .iter()
            .any(|&pose| sensor_vector(pose).dot(dir) > Self::MIN_POSE_DOT)
    }

    fn capture(&mut self, dir: Vector<SensorSpace>) {
        if let Some(index) = nearest_patch(dir, &ACCEL_DIRECTIONS, 26_f32.to_radians().cos()) {
            self.covered_mask |= 1 << index;
        }
        if self.captured_poses.len() < ACCEL_DIRECTIONS.len() && !self.duplicate_pose(dir) {
            self.captured_poses.push(dir.0);
        }
        self.dwell = None;
    }

    fn accel(&mut self, active: bool, t_ms: f64, dir: Vector<SensorSpace>) {
        self.live_dir = Some(dir.0);
        if !active {
            return;
        }
        let duplicate = self.duplicate_pose(dir);
        // Compare against the start of the hold, so a slow sweep cannot earn a pose.
        if let Some(hold) = &mut self.dwell
            && hold.duplicate == duplicate
            && hold.direction.dot(dir) >= 4_f32.to_radians().cos()
        {
            hold.progress = ((t_ms - hold.start_ms) / Self::DWELL_MS).clamp(0.0, 1.0) as f32;
            if hold.progress >= 1.0 && !duplicate && self.firmware_completed_count.is_none() {
                self.capture(dir);
            }
        } else {
            self.dwell = Some(Dwell {
                direction: dir,
                start_ms: t_ms,
                progress: 0.0,
                duplicate,
            });
        }
    }

    fn mag(
        &mut self,
        active: bool,
        field: Option<[f32; 3]>,
        accel: Option<[f32; 3]>,
        rotation_xyzw: Option<[f32; 4]>,
    ) -> bool {
        let dir = field
            .map(sensor_vector)
            .filter(|mag| {
                let squared = mag.length_sq();
                squared.is_finite() && squared > 4.0
            })
            .map(Vector::normalize_or_zero)
            .or_else(|| accel.and_then(gravity_dir))
            .or_else(|| rotation_xyzw.and_then(rotation_gravity));
        let live = dir.map(|v| v.0);
        let mut changed = self.live_dir != live;
        self.live_dir = live;
        if active && let Some(dir) = dir {
            if let Some(index) = nearest_patch(dir, &*MAG_DIRECTIONS, 26_f32.to_radians().cos()) {
                changed |= self.covered_mask & (1 << index) == 0;
                self.covered_mask |= 1 << index;
            }
            if self
                .mag_trail
                .back()
                .is_none_or(|&last| sensor_vector(last).dot(dir) <= 5_f32.to_radians().cos())
            {
                if self.mag_trail.len() == MAX_MAG_TRAIL {
                    self.mag_trail.pop_front();
                }
                self.mag_trail.push_back(dir.0);
                changed = true;
            }
        }
        changed
    }

    fn gyro(&mut self, axis: u8, dt_ms: f64, rotation_xyzw: [f32; 4]) {
        let Ok(rotation) = Rotation::try_from_xyzw(rotation_xyzw) else {
            self.interrupt();
            return;
        };
        let Some(previous) = self.previous_rotation.replace(rotation) else {
            return;
        };
        let [x, y, z, w] = (previous.inverse() * rotation).xyzw();
        let v = Vector::<SensorSpace>::new(x, y, z).scale(w.signum());
        let len = v.length();
        if len == 0.0 {
            self.rate_dps = 0.0;
            return;
        }
        let step_angle = 2.0 * len.atan2(w.abs());
        let step_dir = v.scale(len.recip());
        let per_second = 1000.0 / dt_ms as f32;
        if step_angle.to_degrees() * per_second >= 15.0 {
            // Keep the first spin's hemisphere so reversing the board unwinds turns.
            if let Some(locked) = &mut self.spin_axis {
                let current = sensor_vector(*locked);
                let alignment = current.dot(step_dir);
                if alignment.abs() > 0.5 {
                    *locked = (current.scale(0.92) + step_dir.scale(0.08 * alignment.signum()))
                        .normalize_or_zero()
                        .0;
                }
            } else {
                self.spin_axis = Some(step_dir.0);
            }
        }
        let effective_axis = self
            .spin_axis
            .map(sensor_vector)
            .unwrap_or_else(|| [Vector::X, Vector::Y, Vector::Z][usize::from(axis)]);
        let signed_angle = step_dir.scale(step_angle).dot(effective_axis);
        self.accumulated_rad += f64::from(signed_angle);
        let inst_dps = signed_angle.to_degrees() * per_second;
        self.rate_dps = if inst_dps.abs() < 1.0 {
            0.0
        } else {
            0.35 * inst_dps + 0.65 * self.rate_dps
        };
    }

    fn observe_motion(
        &mut self,
        run: CalibrationRun,
        active: bool,
        now_ms: f64,
        samples: &[TelemetrySample],
        overview: Option<ImuSample>,
    ) -> bool {
        let visible = |state: &Self| {
            (
                state.live_dir,
                state.dwell,
                state.captured_poses.len(),
                state.spin_axis,
                state.accumulated_rad,
                state.rate_dps,
            )
        };
        let before = visible(self);
        let accel = run.mode == CalibrationMode::Accel18;
        let gap = if accel {
            Self::ACCEL_GAP_MS
        } else {
            Self::SAMPLE_GAP_MS
        };
        // A new run must not inherit motion or dwell time from the retained ring.
        let first = !self.primed;
        let start = if first {
            samples.len().saturating_sub(1)
        } else {
            0
        };
        self.primed = true;
        for sample in &samples[start..] {
            let TelemetrySample::Imu {
                t_ms,
                raw_accel,
                raw_rotation_deg,
                ..
            } = *sample
            else {
                continue;
            };
            let dt_ms = self.last_sample_ms.map_or(0.0, |last| t_ms - last);
            if now_ms - t_ms > gap
                || (!accel && dt_ms < 0.0)
                || (first && self.dwell.is_some() && dt_ms <= 0.0)
            {
                continue;
            }
            if dt_ms > gap {
                self.interrupt();
            }
            if accel {
                // SlimeNRF reports linear acceleration, even at rest.
                let dir = raw_accel
                    .and_then(gravity_dir)
                    .or_else(|| rotation_gravity(xyzw(raw_rotation_deg?)));
                let Some(dir) = dir else { continue };
                self.observed_accel = active;
                self.accel(active, if first { now_ms } else { t_ms }, dir);
            } else if active {
                let Some(raw) = raw_rotation_deg else {
                    continue;
                };
                if dt_ms == 0.0 && self.previous_rotation.is_some() {
                    continue;
                }
                self.gyro(run.axis, dt_ms, xyzw(raw));
            }
            self.last_sample_ms = Some(t_ms);
        }
        if accel && let Some(dir) = overview.and_then(|s| rotation_gravity(s.rotation_xyzw)) {
            self.last_sample_ms = Some(now_ms);
            self.observed_accel = active;
            self.accel(active, now_ms, dir);
        } else if self.last_sample_ms.is_some_and(|t| now_ms - t > gap) {
            self.interrupt();
        } else if active
            && accel
            && self.last_sample_ms != Some(now_ms)
            && let Some(dir) = self.live_dir
        {
            self.accel(active, now_ms, sensor_vector(dir));
        }
        before != visible(self)
    }

    fn turns(&self) -> f32 {
        (self.accumulated_rad.abs() / std::f64::consts::TAU) as f32
    }

    fn overlay(&self, run: CalibrationRun) -> ImuCalibrationOverlay<'_> {
        match run.mode {
            CalibrationMode::Accel18 => ImuCalibrationOverlay::Accel18Poses {
                captured_dirs: &self.captured_poses,
                matched_mask: self.covered_mask,
                duplicate_pose: self
                    .dwell
                    .is_some_and(|hold| hold.duplicate && hold.progress > 0.0),
                dwell_progress: self
                    .dwell
                    .filter(|hold| !hold.duplicate)
                    .map_or(0.0, |hold| hold.progress),
                live_gravity_dir: self.live_dir,
            },
            CalibrationMode::MagSphere => ImuCalibrationOverlay::MagSphereTrail {
                covered_mask: self.covered_mask,
                live_mag_dir: self.live_dir,
                trail: &self.mag_trail,
            },
            CalibrationMode::GyroAxis => ImuCalibrationOverlay::GyroAxisSpin {
                axis: run.axis,
                progress_turns: self.turns(),
                target_turns: self.target_turns,
                angular_rate_dps: self.rate_dps,
                spin_axis_dir: self.spin_axis,
            },
        }
    }

    fn coverage(&self, mode: CalibrationMode) -> CalibrationCoverage {
        let turns = self.turns();
        let (covered, total) = match mode {
            CalibrationMode::Accel18 => (
                self.firmware_completed_count
                    .unwrap_or(self.captured_poses.len() as u32),
                ACCEL_DIRECTIONS.len() as u32,
            ),
            CalibrationMode::MagSphere => {
                (self.covered_mask.count_ones(), MAG_DIRECTIONS.len() as u32)
            }
            CalibrationMode::GyroAxis => {
                let total = self.target_turns.ceil() as u32;
                (
                    if turns >= self.target_turns {
                        total
                    } else {
                        turns as u32
                    },
                    total,
                )
            }
        };
        CalibrationCoverage {
            mode,
            covered: covered.min(total),
            total,
            turns,
            target_turns: self.target_turns,
            rate_dps: self.rate_dps,
        }
    }

    fn event_due(&self, mode: CalibrationMode, now: Instant) -> bool {
        let Some((last, prev)) = self.last_event else {
            return true;
        };
        if now.saturating_duration_since(last) < COVERAGE_INTERVAL {
            return false;
        }
        let next = self.coverage(mode);
        next.covered != prev.covered
            || next.target_turns != prev.target_turns
            || (next.turns - prev.turns).abs() >= 0.001
            || (next.rate_dps - prev.rate_dps).abs() >= 1.0
            || (next.rate_dps == 0.0 && prev.rate_dps != 0.0)
    }
}

#[derive(Clone, Copy, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
enum ReplaySide {
    A,
    B,
}

#[derive(Clone, Copy, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
enum GameView {
    Live,
    Front,
    Side,
    Lift,
    Bend,
    Reach,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "lowercase")]
enum ArmStatus {
    Neutral,
    Adjusted,
    Missing,
    Ambiguous,
    #[serde(untagged)]
    Unreachable {
        #[serde(rename = "gapCm")]
        gap_cm: u32,
    },
}

fn deserialize_foot_anchor<'de, D>(deserializer: D) -> Result<FootOutputAnchor, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let raw = Option::<String>::deserialize(deserializer)?;
    match raw.as_deref() {
        None => Ok(FootOutputAnchor::default()),
        Some(value) => FootOutputAnchor::parse(value)
            .ok_or_else(|| serde::de::Error::custom("invalid foot anchor")),
    }
}

fn deserialize_chest_rotation<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<u8, D::Error> {
    match u8::deserialize(deserializer)? {
        percent @ 0..=100 => Ok(percent),
        _ => Err(serde::de::Error::custom("invalid chest rotation percent")),
    }
}

fn default_game_percent() -> u8 {
    100
}

fn default_chest_rotation_percent() -> u8 {
    GameOffsets::DEFAULT_CHEST_ROTATION_PERCENT
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct GamePoint {
    bone: WireBone,
    #[serde(deserialize_with = "game_points_cm")]
    points: [BindingOffset; GAME_OFFSET_BONES.len()],
    view: GameView,
    detail: bool,
    arm_percent: u8,
    elbow_shift_cm: f32,
    knee_shift_cm: f32,
    #[serde(default)]
    ankle_height_cm: f32,
    #[serde(default)]
    ankle_shift_cm: f32,
    #[serde(default, deserialize_with = "ankle_mode")]
    ankle_mode: AnkleOffsetMode,
    #[serde(default, deserialize_with = "hip_anchor")]
    hip_anchor: HipOutputAnchor,
    #[serde(default, deserialize_with = "chest_anchor")]
    chest_anchor: ChestOutputAnchor,
    #[serde(
        default = "default_chest_rotation_percent",
        deserialize_with = "deserialize_chest_rotation"
    )]
    chest_rotation_percent: u8,
    leg_percent: u8,
    #[serde(default = "default_game_percent")]
    torso_percent: u8,
    chest_shift_cm: f32,
    shoulder_percent: u8,
    hip_percent: u8,
    proportions_enabled: bool,
    points_enabled: bool,
    #[serde(default, deserialize_with = "deserialize_foot_anchor")]
    foot_anchor: FootOutputAnchor,
}

impl GamePoint {
    fn anchor_position(&self, bone: Bone, state: &BoneState) -> Point<WorldSpace> {
        if matches!(bone, Bone::LeftFoot | Bone::RightFoot) {
            self.foot_anchor.position(state)
        } else {
            state.tail
        }
    }

    fn position(&self, index: usize, state: &BoneState) -> [f32; 3] {
        let base = self.anchor_position(GAME_OFFSET_BONES[index], state);
        if self.points_enabled {
            (base + self.points[index].displacement(state)).0
        } else {
            base.0
        }
    }

    fn draft(&self, pose: &StagedSkeletonPose, mut inputs: GameInputs) -> GamePose {
        if self.view != GameView::Live {
            inputs.wrists = [Bone::LeftLowerArm, Bone::RightLowerArm]
                .map(|bone| Some(pose.bones[bone.index()].tail));
            inputs.support = [GameSupport {
                foot: 1.0,
                knee: 0.0,
            }; 2];
            if self.view == GameView::Lift {
                let raised = usize::from(self.bone.0.side() == BoneSide::Right);
                inputs.support[raised].foot = 0.0;
            }
        }
        game_pose(
            &pose.bones,
            inputs.wrists,
            inputs.support,
            self.proportions(),
        )
    }

    fn proportions(&self) -> GameProportions {
        if self.proportions_enabled {
            GameProportions {
                hip_anchor: self.hip_anchor,
                chest_anchor: self.chest_anchor,
                chest_rotation_percent: self.chest_rotation_percent,
                ankle_mode: self.ankle_mode,
                arm_percent: self.arm_percent,
                elbow_shift: Metres(self.elbow_shift_cm / 100.0),
                knee_shift: Metres(self.knee_shift_cm / 100.0),
                ankle_height: Metres(self.ankle_height_cm / 100.0),
                ankle_shift: Metres(self.ankle_shift_cm / 100.0),
                leg_percent: self.leg_percent,
                torso_percent: self.torso_percent,
                chest_shift: Metres(self.chest_shift_cm / 100.0),
                shoulder_percent: self.shoulder_percent,
                hip_percent: self.hip_percent,
            }
        } else {
            GameProportions::PHYSICAL_IDENTITY
        }
    }

    fn camera(&self, pose: &StagedSkeletonPose, height: f32, aspect: f32) -> OrbitCamera {
        let bone = self.bone.0;
        let side = if self.detail && bone.side() == BoneSide::Left {
            -1.0
        } else {
            1.0
        };
        let direction = match self.view {
            GameView::Live => [side, 0.35, -1.0],
            GameView::Front => [0.0, 0.0, -1.0],
            GameView::Bend | GameView::Reach => [side * 0.65, 0.25, -1.0],
            GameView::Side | GameView::Lift => [side, 0.0, 0.0],
        };
        let (center, span) = if self.detail {
            (
                self.anchor_position(bone, &pose.bones[bone.index()]).0,
                0.42 / aspect.min(1.0),
            )
        } else {
            let mut center = pose.bones[Bone::Hip.index()].tail.0;
            if self.view == GameView::Lift {
                center[2] -= 0.2;
            }
            let width = match self.view {
                GameView::Live => height * 1.3,
                GameView::Bend | GameView::Reach => 1.65,
                _ => 1.1,
            };
            (center, (height * 1.3).max(width / aspect))
        };
        OrbitCamera::focused(center, direction, span)
    }
}

#[derive(Clone, Copy, Default, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
struct CameraInput {
    orbit_x: f32,
    orbit_y: f32,
    pan_x: f32,
    pan_y: f32,
    zoom: f32,
}

impl CameraInput {
    fn apply(self, prev: Self, camera: &mut OrbitCamera, height: f32) {
        if self.orbit_x != prev.orbit_x || self.orbit_y != prev.orbit_y {
            camera.on_orbit(
                self.orbit_x - prev.orbit_x,
                self.orbit_y - prev.orbit_y,
                height,
            );
        }
        if self.zoom != prev.zoom {
            camera.on_pinch((self.zoom - prev.zoom).exp());
        }
        camera.on_pan(self.pan_x - prev.pan_x, self.pan_y - prev.pan_y, height);
    }
}

pub(crate) struct Scene {
    scene_id: u64,
    presenter: ViewportPresenter,
    generation: Option<Generation>,
    size: [f32; 2],
    camera: OrbitCamera,
    reset_camera: u64,
    input: CameraInput,
    applied: CameraInput,
    standing_height: f32,
    last_tick: Option<Instant>,
    dirty: bool,
    paused: bool,
    throttled: bool,
    is_imu: bool,
    game_point: Option<GamePoint>,
    interaction: picking::Interaction,
    game_inputs: GameInputs,
    draft: Option<GamePose>,
    replay: bool,
    replay_side: Option<ReplaySide>,
    tracker: Option<TrackerKey>,
    imu_model_override: Option<ImuModelKind>,
    detected_imu_model: ImuModelKind,
    imu_cursor: u64,
    imu_batch: Vec<TelemetrySample>,
    imu_sample: Option<ImuSample>,
    calibration_run: Option<CalibrationRun>,
    calibration_session: Option<String>,
    active: bool,
    reported_poses: Option<u32>,
    coverage: CalibrationCoverageTracker,
    mag_subscription: Option<OverviewSubscription>,
    scratch: RefCell<FrameScratch>,
}

impl Default for Scene {
    fn default() -> Self {
        Self {
            scene_id: NEXT_SCENE_ID.fetch_add(1, Ordering::Relaxed),
            presenter: ViewportPresenter::default(),
            generation: None,
            size: [0.0; 2],
            camera: OrbitCamera::new(CameraPreset::DesktopSidebar, STANDING_HEIGHT),
            reset_camera: 0,
            input: CameraInput::default(),
            applied: CameraInput::default(),
            standing_height: STANDING_HEIGHT,
            last_tick: None,
            dirty: true,
            paused: false,
            throttled: false,
            is_imu: false,
            game_point: None,
            interaction: Default::default(),
            game_inputs: GameInputs::default(),
            draft: None,
            replay: false,
            replay_side: None,
            tracker: None,
            imu_model_override: None,
            detected_imu_model: ImuModelKind::Generic,
            imu_cursor: 0,
            imu_batch: Vec::new(),
            imu_sample: None,
            calibration_run: None,
            calibration_session: None,
            active: false,
            reported_poses: None,
            coverage: CalibrationCoverageTracker::default(),
            mag_subscription: None,
            scratch: RefCell::default(),
        }
    }
}

impl Scene {
    fn save_guide(&self) {
        let (Some(key), Some(run)) = (&self.calibration_session, self.calibration_run) else {
            return;
        };
        let mut guides = SAVED_GUIDES
            .lock()
            .expect("calibration guide lock poisoned");
        let Some(saved) = guides
            .iter_mut()
            .find(|g| g.owner == self.scene_id && g.session_key == *key && g.run == run)
        else {
            return;
        };
        saved.reported_poses = self.reported_poses;
        let dest = &mut saved.coverage;
        let src = &self.coverage;
        // The new viewport has its own event clock and must prime gyro from the newest ring sample.
        dest.covered_mask = src.covered_mask;
        dest.live_dir = src.live_dir;
        match run.mode {
            CalibrationMode::Accel18 => {
                dest.firmware_completed_count = src.firmware_completed_count;
                dest.dwell = src.dwell;
                dest.last_sample_ms = src.last_sample_ms;
                if dest.captured_poses.len() != src.captured_poses.len() {
                    dest.captured_poses.clone_from(&src.captured_poses);
                }
            }
            CalibrationMode::MagSphere => {
                if dest.mag_trail.len() != src.mag_trail.len()
                    || dest.mag_trail.back() != src.mag_trail.back()
                {
                    dest.mag_trail.clone_from(&src.mag_trail);
                }
            }
            CalibrationMode::GyroAxis => {
                dest.spin_axis = src.spin_axis;
                dest.accumulated_rad = src.accumulated_rad;
                dest.target_turns = src.target_turns;
            }
        }
    }

    pub(crate) fn configure(&mut self, config: &str) {
        let Ok(next) = serde_json::from_str::<Config<'_>>(config) else {
            return;
        };
        self.interaction.request(next.pick);
        let is_imu = next.scene == Some("imu");
        let replay = next.replay && !is_imu;
        let game_point = next
            .game_point
            .filter(|p| !is_imu && (!replay || p.view == GameView::Live));
        let replay_side = next.replay_side.filter(|_| replay);
        self.dirty |= self.replay_side != replay_side;
        self.replay_side = replay_side;
        let source_changed = replay != self.replay
            || (!replay
                && self.game_point.as_ref().map(|p| p.view) != game_point.as_ref().map(|p| p.view));
        self.dirty |= game_point.is_some() || self.game_point.is_some();
        if game_point.is_none() {
            self.draft = None;
        }
        self.game_point = game_point;
        if source_changed {
            self.game_inputs = GameInputs::default();
            self.draft = None;
            self.presenter = ViewportPresenter::default();
            self.generation = None;
            self.last_tick = None;
            self.standing_height = STANDING_HEIGHT;
            self.replay = replay;
        }
        let tracker = next.tracker_key.and_then(parse_tracker_key);
        let model = match next.imu_model {
            Some("Wifi") => Some(ImuModelKind::Wifi),
            Some("Generic") => Some(ImuModelKind::Generic),
            Some("Hid") => Some(ImuModelKind::Hid),
            _ => None,
        };
        let mut guide = next.calibration_guide.filter(|_| is_imu);
        let run = guide.as_ref().and_then(CalibrationGuideConfig::run);
        let session = guide
            .as_mut()
            .and_then(|g| g.session_key.take())
            .filter(|s| run.is_some() && !s.is_empty());
        let guide = guide.as_ref();
        let guide_toggled = self.calibration_run.is_some() != run.is_some();
        let active = run.is_some() && guide.is_some_and(|g| g.active);
        let reported = guide.and_then(|g| g.firmware_completed_count);
        let guide_changed = tracker != self.tracker
            || self.calibration_run != run
            || self.calibration_session != session;
        if guide_changed {
            let reset_event = self.calibration_run.is_some() && run.is_some();
            self.calibration_run = run;
            self.calibration_session = session;
            if let (Some(key), Some(run)) = (&self.calibration_session, run) {
                (self.coverage, self.reported_poses) =
                    SavedCalibrationGuide::restore(key, self.scene_id, run, reported);
            } else {
                self.coverage = CalibrationCoverageTracker {
                    reset_event,
                    ..Default::default()
                };
                // A camera update can resend the same firmware step after a manual reset.
                self.reported_poses = if reset_event { reported } else { None };
            }
            self.mag_subscription = None;
            self.dirty = true;
        }
        let was_active = self.active;
        let observed_accel = self.coverage.observed_accel;
        if self.active != active || (guide_changed && self.calibration_session.is_some()) {
            self.active = active;
            if !active || !guide_changed {
                self.coverage.stop_motion();
            }
            self.coverage.primed = false;
            if active {
                self.coverage.last_event = None;
            }
            self.dirty = true;
        }
        if let (Some(run), Some(guide)) = (run, guide) {
            if self.paused != next.paused {
                self.coverage.interrupt();
                self.coverage.primed = false;
                self.mag_subscription = None;
            }
            if run.mode == CalibrationMode::GyroAxis {
                let target = guide
                    .target_turns
                    .or_else(|| {
                        (self.calibration_session.is_some() && self.coverage.target_turns > 0.0)
                            .then_some(self.coverage.target_turns)
                    })
                    .unwrap_or(10.0)
                    .max(1.0);
                self.dirty |= self.coverage.target_turns != target;
                self.coverage.target_turns = target;
            }
            let keyed = self.calibration_session.is_some();
            let completed_final = was_active && reported == Some(ACCEL_DIRECTIONS.len() as u32);
            if run.mode == CalibrationMode::Accel18 && (active || completed_final || keyed) {
                let previous = self.coverage.firmware_completed_count;
                let completed = match reported {
                    None if keyed => previous,
                    None | Some(0) => reported,
                    Some(_) if reported > self.reported_poses => reported.max(previous),
                    Some(_) => previous.or(Some(0)),
                };
                if completed != previous {
                    self.coverage.firmware_completed_count = completed;
                    self.coverage.dwell = None;
                    match completed {
                        None => {}
                        Some(0) => {
                            self.coverage.captured_poses.clear();
                            self.coverage.covered_mask = 0;
                        }
                        Some(_) => {
                            // A batched firmware count only locates the pose we can see now.
                            if (!keyed || observed_accel)
                                && (active || completed_final)
                                && let Some(dir) = self.coverage.live_dir
                            {
                                self.coverage.capture(sensor_vector(dir));
                            }
                        }
                    }
                    if !active {
                        self.coverage.last_event = None;
                    }
                    self.dirty = true;
                }
                if !keyed || reported.is_some() {
                    self.reported_poses = reported;
                }
            }
            self.save_guide();
        }
        if tracker != self.tracker {
            self.tracker = tracker;
            self.detected_imu_model = ImuModelKind::Generic;
            self.imu_cursor = 0;
            self.imu_sample = None;
            self.last_tick = None;
            self.dirty = true;
        }
        let mut prefs = self.presenter.preferences();
        prefs.camera_preset = match next.camera_preset {
            Some("vr-mode") => CameraPreset::NarrowVrMode,
            Some("manual") => CameraPreset::ManualProportions,
            Some("scaled") => CameraPreset::ScaledProportions,
            Some("default") => CameraPreset::CompletionDefault,
            _ => CameraPreset::DesktopSidebar,
        };
        prefs.skeleton_style = match next.style_mode {
            Some("lines") => SkeletonStyle::LineSegments,
            _ => SkeletonStyle::RigidMesh,
        };
        let mut reset = source_changed
            || guide_toggled
            || self.reset_camera != next.reset_camera
            || prefs.camera_preset != self.presenter.preferences().camera_preset;
        let motion = if is_imu || replay || self.game_point.is_some() {
            None
        } else {
            next.guide_motion
        };
        if self.presenter.set_guide_motion(motion) || self.is_imu != is_imu {
            self.last_tick = None;
            reset = true;
        }
        reset |= self.presenter.set_guide_view(next.guide_view);
        self.dirty |= self.presenter.set_guide_run(next.guide_run);
        self.dirty |= self.presenter.set_guide_loop(next.guide_loop);
        self.dirty |= self.presenter.set_guide_playing(next.guide_playing);
        self.dirty |= reset
            || self.size != [next.width, next.height]
            || prefs != self.presenter.preferences()
            || self.imu_model_override != model
            || self.input != next.camera
            || self.paused != next.paused
            || self.throttled != next.throttled;
        self.presenter.set_preferences(prefs);
        self.is_imu = is_imu;
        self.imu_model_override = model;
        self.size = [next.width, next.height];
        self.input = next.camera;
        self.reset_camera = next.reset_camera;
        self.paused = next.paused;
        self.throttled = next.throttled;
        if reset {
            self.applied = CameraInput::default();
            self.camera = if is_imu {
                let mut camera = OrbitCamera::new_imu();
                if run.is_some() {
                    // The normal eye is seven units from the origin, inside the guide sphere.
                    camera.on_pinch(7.0 / 20.0);
                    camera.on_orbit(-0.085, 0.055, 1.0);
                }
                camera
            } else if self.presenter.guide_playing().is_some() {
                self.presenter.guide_camera()
            } else {
                let mut camera = OrbitCamera::new(prefs.camera_preset, self.standing_height);
                if let Some(pose) = self.presenter.latest_staged_pose() {
                    camera.follow_pose(pose, Duration::ZERO);
                }
                camera
            };
        }
    }

    fn example(&self) -> bool {
        self.game_point
            .as_ref()
            .is_some_and(|p| p.view != GameView::Live)
    }

    pub(crate) fn cadence(&self) -> Option<Duration> {
        if self.paused || self.example() || self.presenter.guide_playing() == Some(false) {
            None
        } else if self.throttled {
            Some(THROTTLED_INTERVAL)
        } else {
            Some(self.frame_interval())
        }
    }

    fn frame_interval(&self) -> Duration {
        if self.calibration_run.is_some() {
            CALIBRATION_INTERVAL
        } else {
            FRAME_INTERVAL
        }
    }

    pub(super) fn frame_delay(&self) -> Option<Duration> {
        let period = self.cadence()?;
        if self.calibration_run.is_some()
            && let Some(last) = self.last_tick
        {
            return Some(period.saturating_sub(last.elapsed()));
        }
        Some(period)
    }

    pub(super) fn prepare_draw(&mut self, now: Instant, target: ViewportTargetSpec) {
        // A hidden surface can deliver the watcher's wake long after its sample.
        if !self.dirty
            && let Some(last) = self.last_tick
            && now.duration_since(last) < self.frame_interval()
            && let Some(id) = self.generation
            && self.presenter.target(id) == Some(&target)
        {
            return;
        }
        self.refresh(now, target);
    }

    pub(crate) fn refresh(&mut self, now: Instant, target: ViewportTargetSpec) -> bool {
        let id = match self.generation {
            Some(id) if self.presenter.target(id) == Some(&target) => id,
            _ => {
                let id = self.presenter.attach_surface(target);
                self.generation = Some(id);
                self.dirty = true;
                id
            }
        };
        let mut changed = std::mem::take(&mut self.dirty);
        let follower = self.replay_side == Some(ReplaySide::B);
        if !self.example() && (!self.paused || self.last_tick.is_none()) {
            let last = self.last_tick.replace(now);
            if self.presenter.guide_playing().is_some() {
                changed |= self.presenter.refresh_guide(now);
            } else {
                if self.replay {
                    changed |= refresh_replay(
                        &mut self.presenter,
                        &mut self.game_inputs,
                        follower.then_some(&mut self.camera),
                    );
                } else if let Some(engine) = try_shared_engine_handle() {
                    if self.is_imu {
                        changed |= self.refresh_imu(&engine);
                    } else {
                        let height = (engine.user_eye_height() / 0.936).clamp(0.5, 2.5);
                        if (height - self.standing_height).abs() > 1e-3 {
                            self.standing_height = height;
                            changed = true;
                        }
                        changed |= if let Some(point) = &self.game_point {
                            self.presenter.refresh_game_from_engine(
                                id,
                                now,
                                &engine,
                                &mut self.game_inputs,
                                point.proportions_enabled
                                    && (point.knee_shift_cm != 0.0
                                        || (point.ankle_mode == AnkleOffsetMode::Skeleton
                                            && (point.ankle_height_cm != 0.0
                                                || point.ankle_shift_cm != 0.0))
                                        || point.leg_percent != 100
                                        || point.torso_percent != 100
                                        || point.hip_percent != 100
                                        || point.chest_shift_cm != 0.0),
                            )
                        } else {
                            self.presenter.refresh_from_engine(id, now, &engine)
                        };
                    }
                }
                if !self.is_imu && !follower && (self.replay || self.game_point.is_none()) {
                    let before = self.camera.clone();
                    if let Some(pose) = self.presenter.latest_staged_pose() {
                        let elapsed =
                            last.map_or(Duration::ZERO, |t| now.saturating_duration_since(t));
                        self.camera.follow_pose(pose, elapsed);
                    } else {
                        self.camera.set_framing_height(self.standing_height);
                    }
                    changed |= self.camera != before;
                }
            }
        }
        if let Some(run) = self.calibration_run {
            changed |= self.coverage.event_due(run.mode, now);
        }
        if changed && let Some(point) = &self.game_point {
            if self.replay {
                self.draft = self
                    .presenter
                    .latest_staged_pose()
                    .map(|pose| point.draft(pose, self.game_inputs));
            } else {
                self.draft = Some(point.draft(self.pose(), self.game_inputs));
                let aspect = target.width as f32 / target.height as f32;
                self.camera = point.camera(self.pose(), self.height(), aspect);
                self.applied = CameraInput::default();
            }
        }
        if !follower && self.input != self.applied && self.size[1] > 0.0 {
            self.input
                .apply(self.applied, &mut self.camera, self.size[1]);
            self.applied = self.input;
            changed = true;
        }
        if changed && self.replay_side == Some(ReplaySide::A) {
            share_replay(
                self.presenter.latest_staged_pose(),
                self.game_inputs,
                &self.camera,
            );
        }
        changed
    }

    pub(crate) fn software_target(&self) -> Option<ViewportTargetSpec> {
        preview_target_spec(self.size[0], self.size[1], 1.0)
    }

    pub(crate) fn pose(&self) -> &StagedSkeletonPose {
        static REST: LazyLock<StagedSkeletonPose> = LazyLock::new(t_pose);
        if let Some(point) = &self.game_point {
            static STAND: LazyLock<StagedSkeletonPose> = LazyLock::new(|| example_pose(None));
            static LEFT: LazyLock<StagedSkeletonPose> =
                LazyLock::new(|| example_pose(Some(Bone::LeftUpperLeg)));
            static RIGHT: LazyLock<StagedSkeletonPose> =
                LazyLock::new(|| example_pose(Some(Bone::RightUpperLeg)));
            static BEND: LazyLock<StagedSkeletonPose> = LazyLock::new(|| arm_example(0.15, 1.72));
            static REACH: LazyLock<StagedSkeletonPose> = LazyLock::new(|| arm_example(1.12, 1.37));
            match point.view {
                GameView::Live => {}
                GameView::Bend => return &BEND,
                GameView::Reach => return &REACH,
                GameView::Front | GameView::Side => return &STAND,
                GameView::Lift if point.bone.0.side() == BoneSide::Right => return &RIGHT,
                GameView::Lift => return &LEFT,
            }
        }
        match self.presenter.latest_staged_pose() {
            Some(pose) => pose,
            None => &REST,
        }
    }

    pub(crate) fn game_overlay(&self) -> impl Iterator<Item = GameOverlay> + '_ {
        let detail = self
            .game_point
            .as_ref()
            .filter(|p| p.detail)
            .map(|p| p.bone.0);
        let skeleton = self.draft.iter().flat_map(move |draft| {
            let bones = &self.pose().bones;
            let spine = draft
                .spine
                .or_else(|| {
                    self.replay.then(|| {
                        [
                            bones[Bone::UpperChest.index()].head,
                            bones[Bone::UpperChest.index()].tail,
                            bones[Bone::LowerChest.index()].tail,
                            bones[Bone::UpperWaist.index()].tail,
                            bones[Bone::LowerWaist.index()].tail,
                            bones[Bone::Hip.index()].tail,
                        ]
                    })
                })
                .into_iter()
                .filter(move |_| matches!(detail, None | Some(Bone::Hip | Bone::UpperChest)))
                .flat_map(|points| {
                    (0..5).map(move |i| GameOverlay::Segment([points[i].0, points[i + 1].0]))
                });
            let limbs = [
                (Bone::LeftUpperArm, None),
                (Bone::RightUpperArm, None),
                (Bone::LeftUpperLeg, Some(1_usize)),
                (Bone::RightUpperLeg, Some(2)),
            ]
            .into_iter()
            .zip(&draft.limbs)
            .filter_map(move |((bone, foot), result)| {
                let (root, joint, end) = match result {
                    Ok(Some([a, b, c])) => (*a, *b, Some(*c)),
                    _ if self.replay => {
                        let upper = &bones[bone.index()];
                        let end = match foot {
                            Some(i) => Some(draft.points[i].head),
                            None => {
                                self.game_inputs.wrists[usize::from(bone == Bone::RightUpperArm)]
                            }
                        };
                        (upper.head, upper.tail, end)
                    }
                    _ => return None,
                };
                let (anchor, center) = if foot.is_some() {
                    (Bone::Hip, draft.points[0].tail)
                } else {
                    (Bone::UpperChest, bones[Bone::UpperChest.index()].head)
                };
                if detail.is_some_and(|selected| {
                    selected != bone
                        && selected != anchor
                        && foot.map(|i| GAME_OFFSET_BONES[i]) != Some(selected)
                }) {
                    return None;
                }
                let link =
                    (self.replay || draft.spine.is_some() || root != bones[bone.index()].head)
                        .then_some(GameOverlay::Segment([center.0, root.0]));
                let sole = foot
                    .zip(end)
                    .map(|(i, ankle)| GameOverlay::Segment([ankle.0, draft.points[i].tail.0]));
                let limb = match end {
                    Some(end) => GameOverlay::Limb([root.0, joint.0, end.0]),
                    None => GameOverlay::Segment([root.0, joint.0]),
                };
                Some([Some(limb), link, sole])
            })
            .flatten()
            .flatten();
            spine.chain(limbs)
        });
        skeleton.chain(self.game_markers().map(GameOverlay::Marker))
    }

    fn game_markers(&self) -> impl Iterator<Item = GameMarker> + '_ {
        self.indexed_game_markers().map(|(_, marker)| marker)
    }

    fn arm_status(&self) -> [ArmStatus; 4] {
        let Some(draft) = &self.draft else {
            return [ArmStatus::Neutral; 4];
        };
        std::array::from_fn(|i| match draft.limbs[i] {
            Ok(None) => ArmStatus::Neutral,
            Ok(Some(_)) => match draft.wrist_gaps.get(i) {
                Some(gap) if gap.0 >= 0.005 => ArmStatus::Unreachable {
                    gap_cm: (gap.0 * 100.0).round() as u32,
                },
                _ => ArmStatus::Adjusted,
            },
            Err(ArmReachError::MissingWrist) => ArmStatus::Missing,
            Err(ArmReachError::Ambiguous | ArmReachError::Unreachable { .. }) => {
                ArmStatus::Ambiguous
            }
        })
    }

    fn indexed_game_markers(&self) -> impl Iterator<Item = (usize, GameMarker)> + '_ {
        self.game_point.iter().flat_map(move |point| {
            let pose = self.pose();
            let proportions = point.proportions();
            let selected = GAME_OFFSET_BONES
                .iter()
                .position(|&bone| !self.replay && bone == point.bone.0);
            (0..GAME_OFFSET_BONES.len())
                .filter(move |&i| !point.detail && Some(i) != selected && self.draft.is_some())
                .chain(selected)
                .map(move |i| {
                    let bone = GAME_OFFSET_BONES[i];
                    let state = &pose.bones[bone.index()];
                    let game_state = self.draft.as_ref().map_or(*state, |draft| {
                        draft.output_reference(&pose.bones, i, proportions)
                    });
                    let marker = GameMarker {
                        original: point.anchor_position(bone, state).0,
                        draft: point.position(i, &game_state),
                        selected: Some(i) == selected,
                    };
                    (i, marker)
                })
        })
    }

    pub(crate) fn camera(&self) -> &OrbitCamera {
        &self.camera
    }

    pub(crate) fn style(&self) -> SkeletonStyle {
        self.presenter.preferences().skeleton_style
    }

    pub(crate) fn height(&self) -> f32 {
        if self.presenter.guide_playing().is_some() {
            dangofbt_viewport::guide::HEIGHT_M
        } else {
            self.standing_height
        }
    }

    pub(crate) fn guide_frame(&self) -> Option<dangofbt_viewport::guide::GuideFrame> {
        self.presenter.guide_frame()
    }

    pub(super) fn frame_event(&mut self, target: ViewportTargetSpec) -> Option<serde_json::Value> {
        let Some(run) = self.calibration_run else {
            return self.interaction_event(target);
        };
        let now = self.last_tick?.max(Instant::now());
        if !self.coverage.event_due(run.mode, now) {
            return None;
        }
        let mut coverage = self.coverage.coverage(run.mode);
        // A live magnetic sample may already have arrived on the reset frame.
        if std::mem::take(&mut self.coverage.reset_event) {
            coverage.covered = 0;
            coverage.turns = 0.0;
            coverage.rate_dps = 0.0;
        }
        self.coverage.last_event = Some((now, coverage));
        Some(serde_json::json!({"pick": null, "status": null, "calibrationCoverage": coverage}))
    }

    pub(crate) fn imu(&self) -> Option<ImuTelemetryView<'_>> {
        if !self.is_imu {
            return None;
        }
        let sample = self.imu_sample;
        Some(ImuTelemetryView {
            rotation_xyzw: sample.map_or([0.0, 0.0, 0.0, 1.0], |s| s.rotation_xyzw),
            accel_mps2: sample.map_or([0.0; 3], |s| s.accel_mps2),
            mag_ut: sample.and_then(|s| s.mag_ut).unwrap_or([0.0; 3]),
            model_kind: self.imu_model_override.unwrap_or(self.detected_imu_model),
            show_accel: self.calibration_run.is_none() && sample.is_some(),
            show_mag: self.calibration_run.is_none() && sample.and_then(|s| s.mag_ut).is_some(),
            calibration_overlay: self.calibration_run.map(|run| self.coverage.overlay(run)),
        })
    }

    pub(crate) fn draw_software(&self, target: ViewportTargetSpec) -> RgbaFrame {
        let mut frame = RgbaFrame::default();
        if let Some(imu) = self.imu() {
            self.scratch
                .borrow_mut()
                .imu(&imu, &self.camera, target, &mut frame);
        } else if self.style() == SkeletonStyle::LineSegments {
            render_skeleton_preview_rgba_into(self.pose(), &self.camera, target, &mut frame);
        } else {
            self.scratch.borrow_mut().skeleton(
                self.pose(),
                self.height(),
                &self.camera,
                target,
                &mut frame,
            );
        }
        for overlay in self.game_overlay() {
            dangofbt_viewport::frame::draw_game_overlay(overlay, &self.camera, target, &mut frame);
        }
        if let Some(guide) = self.guide_frame() {
            dangofbt_viewport::frame::draw_guide_cues(
                guide,
                self.pose(),
                &self.camera,
                target,
                &mut frame,
            );
        }
        frame
    }

    fn refresh_imu(&mut self, engine: &EngineHandle) -> bool {
        let Some(key) = self.tracker else {
            return false;
        };
        let overview = engine.overview_snapshot();
        let row = overview.trackers.iter().find(|row| row.key == key);
        let detected = row.map_or(ImuModelKind::Generic, TrackerSummary::model_kind);
        let mut changed = self.imu_model_override.is_none() && self.detected_imu_model != detected;
        self.detected_imu_model = detected;
        if let Some(run) = self.calibration_run {
            if self.paused {
                return changed;
            }
            if run.mode == CalibrationMode::MagSphere {
                // Only the overview carries the field. The subscription keeps its projection fast.
                self.mag_subscription
                    .get_or_insert_with(|| engine.subscribe_overview(OverviewCadence::Fast));
                changed |= self.stage_mag(row);
                return changed;
            }
        } else if let Some(sample) = row.and_then(overview_imu) {
            changed |= self.stage_imu(sample);
            return changed;
        }
        self.imu_batch.clear();
        engine.read_telemetry_ring(
            &TelemetryTopic::TrackerImu(key),
            &mut self.imu_cursor,
            &mut self.imu_batch,
        );
        changed |= self.stage_motion(engine.now_ms(), row);
        changed
    }

    fn stage_mag(&mut self, row: Option<&TrackerSummary>) -> bool {
        let Some(row) = row.filter(|row| tracker_live(row)) else {
            let changed = self.coverage.live_dir.take().is_some();
            if changed {
                self.save_guide();
            }
            return changed;
        };
        let sample = overview_imu(row);
        let mut changed = self.coverage.mag(
            self.active,
            row.mag_ut,
            row.accel_mps2,
            sample.map(|s| s.rotation_xyzw),
        );
        if changed {
            self.save_guide();
        }
        if let Some(sample) = sample {
            changed |= self.stage_imu(sample);
        }
        changed
    }

    fn stage_motion(&mut self, now_ms: f64, row: Option<&TrackerSummary>) -> bool {
        let mut changed = false;
        let mut sample = self.imu_batch.iter().rev().find_map(ring_imu);
        if let Some(run) = self.calibration_run {
            let fallback = if self.imu_batch.is_empty() {
                if row.is_some_and(|row| !tracker_live(row)) {
                    let changed = self.coverage.live_dir.is_some() || self.coverage.rate_dps != 0.0;
                    self.coverage.interrupt();
                    self.save_guide();
                    return changed;
                }
                row.and_then(overview_imu)
            } else {
                None
            };
            changed =
                self.coverage
                    .observe_motion(run, self.active, now_ms, &self.imu_batch, fallback);
            if changed {
                self.save_guide();
            }
            sample = sample.or(fallback);
        }
        if let Some(sample) = sample {
            changed |= self.stage_imu(sample);
        }
        changed
    }

    fn stage_imu(&mut self, next: ImuSample) -> bool {
        if self
            .imu_sample
            .is_some_and(|prev| prev.visually_matches(next))
        {
            return false;
        }
        self.imu_sample = Some(next);
        true
    }
}

fn tracker_live(row: &TrackerSummary) -> bool {
    matches!(
        row.status,
        TrackerStatus::Active(ActiveStatus::Ok) | TrackerStatus::Busy
    )
}

fn overview_imu(row: &TrackerSummary) -> Option<ImuSample> {
    // A full reset can turn body heading by 180° without moving the sensor.
    let rotation_xyzw = if row.mounting.is_some() {
        xyzw(row.raw_rotation_deg?)
    } else {
        row.rotation_xyzw
            .or_else(|| row.rotation_deg.or(row.raw_rotation_deg).map(xyzw))?
    };
    Some(ImuSample {
        rotation_xyzw,
        accel_mps2: row.accel_mps2.unwrap_or([0.0; 3]),
        mag_ut: row.mag_ut,
    })
}

fn ring_imu(sample: &TelemetrySample) -> Option<ImuSample> {
    let TelemetrySample::Imu {
        accel,
        raw_rotation_deg: Some(raw),
        ..
    } = sample
    else {
        return None;
    };
    Some(ImuSample {
        rotation_xyzw: xyzw(*raw),
        accel_mps2: *accel,
        mag_ut: None,
    })
}

fn xyzw(euler_deg: [f32; 3]) -> [f32; 4] {
    let [x, y, z] = euler_deg.map(f32::to_radians);
    Rotation::<SensorSpace, WorldSpace>::from_euler_yxz(x, y, z).xyzw()
}

fn parse_tracker_key(value: &str) -> Option<TrackerKey> {
    let (slot, generation) = value.split_once(':')?;
    Some(TrackerKey {
        slot: slot.parse().ok()?,
        generation: generation.parse().ok()?,
    })
}

fn example_pose(raised: Option<Bone>) -> StagedSkeletonPose {
    let mut pose = dangofbt_viewport::guide::GuideMotion::Stand.sample(0.0);
    if let Some(thigh) = raised {
        let state = &mut pose.bones[thigh.index()];
        let turn = Rotation::from_axis_angle(Vector::X, std::f32::consts::FRAC_PI_2);
        let tail = state.head + turn.rotate_vector(SkeletonProportions::DEFAULT.tail_offset(thigh));
        let shift = tail - state.tail;
        *state = BoneState::new(state.head, tail, turn);
        for bone in Bone::ALL {
            if bone != thigh
                && bone.side() == thigh.side()
                && matches!(
                    bone.region(),
                    BoneRegion::LeftLeg
                        | BoneRegion::RightLeg
                        | BoneRegion::Feet
                        | BoneRegion::Toes
                )
            {
                let state = &mut pose.bones[bone.index()];
                state.head = state.head + shift;
                state.tail = state.tail + shift;
            }
        }
    }
    pose
}

fn arm_example(upper_pitch: f32, lower_pitch: f32) -> StagedSkeletonPose {
    let mut pose = example_pose(None);
    let rig = SkeletonProportions::DEFAULT;
    for bone in Bone::ALL {
        let spread = match bone.region() {
            BoneRegion::LeftArm | BoneRegion::LeftHand if bone != Bone::LeftShoulder => -0.52,
            BoneRegion::RightArm | BoneRegion::RightHand if bone != Bone::RightShoulder => 0.52,
            _ => continue,
        };
        let pitch = match bone {
            Bone::LeftUpperArm | Bone::RightUpperArm => upper_pitch,
            _ => lower_pitch,
        };
        let rotation = Rotation::<BoneSpace, WorldSpace>::from_axis_angle(Vector::Z, spread)
            * Rotation::<BoneSpace, BoneSpace>::from_axis_angle(Vector::X, pitch);
        let parent = &pose.bones[bone.parent().unwrap().index()];
        let head = parent.tail
            + parent
                .rotation
                .rotate_vector(rig.head_offset(bone).into_space());
        let span = rig.tail_offset(bone);
        let tail = head + rotation.rotate_vector(span);
        let orientation = rotation * Rotation::from_two_vectors(Vector::Y.scale(-1.0), span);
        pose.bones[bone.index()] = BoneState::new(head, tail, orientation).with_rotation(rotation);
    }
    pose
}

fn t_pose() -> StagedSkeletonPose {
    let proportions = SkeletonProportions::DEFAULT;
    let mut bones = [BoneState::DEFAULT; BONE_COUNT];
    let left = Rotation::<WorldSpace, WorldSpace>::from_axis_angle(
        Vector::new(0.0, 0.0, 1.0),
        -std::f32::consts::FRAC_PI_2,
    );
    let right = left.inverse();
    let arm_turn = |bone: Bone| match bone.region() {
        BoneRegion::LeftArm | BoneRegion::LeftHand if bone != Bone::LeftShoulder => left,
        BoneRegion::RightArm | BoneRegion::RightHand if bone != Bone::RightShoulder => right,
        _ => Rotation::IDENTITY,
    };
    for bone in Bone::ALL {
        let head =
            bone.parent()
                .map_or(Point::new(0.0, proportions.eye_height().0, 0.0), |parent| {
                    bones[parent.index()].tail
                        + arm_turn(parent).rotate_vector(proportions.head_offset(bone).into_space())
                });
        let direction = arm_turn(bone).rotate_vector(proportions.tail_offset(bone).into_space());
        let orientation = Rotation::from_two_vectors(Vector::new(0.0, -1.0, 0.0), direction);
        let mut state = BoneState::new(head, head + direction, orientation)
            .with_rotation(arm_turn(bone).into_space());
        if matches!(bone, Bone::LeftFoot | Bone::RightFoot) {
            state.output_orientation = Rotation::from_two_vectors(
                Vector::new(0.0, -1.0, 0.0),
                Vector::new(0.0, 0.0, -1.0),
            );
        }
        bones[bone.index()] = state;
    }
    StagedSkeletonPose {
        sequence: 0,
        bones,
        mounts: [None; BONE_COUNT],
    }
}

#[derive(Default)]
struct FrameScratch {
    depth: Vec<f32>,
    parts: Vec<RigidPartInstance>,
    imu_lines: Vec<LineSegmentVertex>,
    imu_grid: Vec<LineSegmentVertex>,
}

impl FrameScratch {
    fn skeleton(
        &mut self,
        pose: &StagedSkeletonPose,
        height: f32,
        camera: &OrbitCamera,
        target: ViewportTargetSpec,
        frame: &mut RgbaFrame,
    ) {
        let projection = camera.view_projection_matrix(target.width as f32 / target.height as f32);
        build_skeleton_instances_into(pose, height, &mut self.parts);
        let mut raster = Raster::clear(target, frame, &mut self.depth);
        for part in &self.parts {
            let [low, high] =
                part_bounds(part.bone).map(|corner| corner.map(|mm| f32::from(mm) * 0.001));
            let [x, _, z] = low;
            let [u, _, v] = high;
            let contour = bevel(x, u, z, v);
            let model_to_clip = compose(&projection, &part.model_matrix);
            let [r, g, b, _] = part.base_rgba;
            let color = [r, g, b].map(|value| srgb(value).round() as u8);
            raster.prism(&model_to_clip, &contour, [low[1], high[1]], color);
        }
        dangofbt_viewport::frame::overlay_tracker_mounts(pose, camera, target, frame);
    }

    fn imu(
        &mut self,
        telemetry: &ImuTelemetryView,
        camera: &OrbitCamera,
        target: ViewportTargetSpec,
        frame: &mut RgbaFrame,
    ) {
        let aspect = target.width as f32 / target.height as f32;
        let mut lens = camera.projection_matrix(aspect);
        let fixed = imu_view_projection_matrix(aspect);
        lens[0][0] = fixed[0][0];
        lens[1][1] = fixed[1][1];
        let projection = compose(&lens, &camera.view_matrix());
        build_imu_lines_into(telemetry, &mut self.imu_lines);
        let mut raster = Raster::clear(target, frame, &mut self.depth);
        if telemetry.calibration_overlay.is_none() {
            if self.imu_grid.is_empty() {
                build_imu_grid_into(&mut self.imu_grid);
            }
            raster.lines(&projection, &self.imu_grid);
        }
        draw_tracker_case(
            telemetry.model_kind,
            telemetry.model_instance().model_matrix,
            camera.position(),
            |vertices, color| {
                let clip = vertices.map(|[x, y, z]| transform(&projection, [x, y, z, 1.0]));
                raster.triangle(clip, color);
            },
        );
        raster.lines(&projection, &self.imu_lines);
    }
}

// Asset-local bounds in millimetres. The projected preview uses bevelled silhouettes
// in the same rigid transforms as the painted body model.
fn part_bounds(bone: Bone) -> [[i16; 3]; 2] {
    use Bone::*;
    match bone {
        Head => [[-80, -96, -135], [80, 139, 92]],
        Neck => [[-42, -98, -50], [42, 55, 47]],
        UpperChest => [[-163, -157, -150], [163, 70, 122]],
        LowerChest => [[-157, -147, -158], [157, 54, 98]],
        UpperWaist => [[-134, -103, -149], [134, 92, 79]],
        LowerWaist => [[-120, -104, -124], [120, 136, 74]],
        Hip => [[-183, -40, -152], [183, 157, 105]],
        LeftShoulder | RightShoulder => [[-90, -178, -97], [33, -64, 66]],
        LeftUpperArm | RightUpperArm => [[-60, -256, -53], [61, 52, 53]],
        LeftLowerArm | RightLowerArm => [[-44, -256, -55], [37, 15, 50]],
        LeftHand | RightHand => [[-24, -71, -40], [29, 22, 40]],
        LeftUpperLeg | RightUpperLeg => [[-95, -413, -115], [95, 77, 108]],
        LeftLowerLeg | RightLowerLeg => [[-70, -404, -68], [71, 52, 73]],
        LeftFoot | RightFoot => [[-53, -145, -19], [50, 46, 100]],
        LeftBigToe | RightBigToe => [[-13, -39, -22], [12, 11, 9]],
        LeftIndexToe | RightIndexToe => [[-11, -27, -20], [11, 15, 9]],
        LeftMiddleToe | RightMiddleToe => [[-11, -24, -16], [10, 11, 10]],
        LeftRingToe | RightRingToe => [[-10, -21, -11], [10, 8, 9]],
        LeftLittleToe | RightLittleToe => [[-9, -13, -11], [9, 8, 8]],
        LeftThumbMetacarpal | RightThumbMetacarpal => [[-14, -29, -15], [16, 22, 16]],
        LeftThumbProximal | RightThumbProximal => [[-10, -16, -11], [11, 6, 10]],
        LeftThumbDistal | RightThumbDistal => [[-9, -18, -10], [10, 13, 10]],
        LeftIndexProximal | RightIndexProximal | LeftRingProximal | RightRingProximal => {
            [[-9, -32, -9], [10, 5, 9]]
        }
        LeftMiddleProximal | RightMiddleProximal => [[-9, -36, -10], [10, 8, 8]],
        LeftLittleProximal | RightLittleProximal => [[-9, -27, -9], [10, 4, 9]],
        LeftMiddleIntermediate | RightMiddleIntermediate => [[-9, -21, -9], [9, 5, 9]],
        LeftLittleIntermediate | RightLittleIntermediate => [[-9, -15, -9], [9, 6, 9]],
        _ => [[-9, -18, -9], [9, 6, 9]],
    }
}

fn bevel(x0: f32, x1: f32, z0: f32, z1: f32) -> [[f32; 2]; 8] {
    let b = (x1 - x0).min(z1 - z0) * 0.24;
    [
        [x0 + b, z0],
        [x1 - b, z0],
        [x1, z0 + b],
        [x1, z1 - b],
        [x1 - b, z1],
        [x0 + b, z1],
        [x0, z1 - b],
        [x0, z0 + b],
    ]
}

struct Raster<'a> {
    pixels: &'a mut [[u8; 4]],
    depth: &'a mut [f32],
    width: usize,
    height: usize,
}

impl<'a> Raster<'a> {
    fn clear(
        target: ViewportTargetSpec,
        frame: &'a mut RgbaFrame,
        depth: &'a mut Vec<f32>,
    ) -> Self {
        frame.width = target.width;
        frame.height = target.height;
        let (width, height) = (target.width as usize, target.height as usize);
        let count = width * height;
        frame.pixels.resize(count * 4, 0);
        depth.clear();
        depth.resize(count, f32::INFINITY);
        Self {
            pixels: frame.pixels.as_chunks_mut().0,
            depth,
            width,
            height,
        }
    }

    fn prism(
        &mut self,
        model_to_clip: &Matrix,
        contour: &[[f32; 2]; 8],
        [bottom, top]: [f32; 2],
        color: [u8; 3],
    ) {
        let [lower, upper] =
            [bottom, top].map(|y| contour.map(|[x, z]| transform(model_to_clip, [x, y, z, 1.0])));
        let underside = shade(color, 0.82);
        for i in 1..7 {
            self.triangle([lower[0], lower[i], lower[i + 1]], underside);
            self.triangle([upper[0], upper[i], upper[i + 1]], color);
        }
        const SIDE_SHADE: [f32; 8] = [0.93, 0.82, 0.73, 0.68, 0.71, 0.76, 0.82, 0.97];
        for (i, light) in SIDE_SHADE.into_iter().enumerate() {
            let j = (i + 1) % 8;
            let shaded = shade(color, light);
            self.triangle([lower[i], upper[j], lower[j]], shaded);
            self.triangle([lower[i], upper[i], upper[j]], shaded);
        }
    }

    fn triangle(&mut self, vertices: [[f32; 4]; 3], color: [u8; 3]) {
        // Clip only against the near plane here. Bounding boxes and the depth
        // test handle the four viewport sides and the far plane.
        let mut clipped = [[0.0; 4]; 4];
        let mut count = 0;
        for (a, b) in vertices
            .into_iter()
            .zip(vertices.into_iter().cycle().skip(1))
        {
            if a[2] >= 0.0 {
                clipped[count] = a;
                count += 1;
            }
            if (a[2] >= 0.0) != (b[2] >= 0.0) {
                clipped[count] = mix(a, b, a[2] / (a[2] - b[2]));
                count += 1;
            }
        }
        if count >= 3 {
            let [a, b, c, d] = clipped;
            let [a, b, c] = [a, b, c].map(|p| self.project(p));
            self.fill_triangle([a, b, c], color);
            if count == 4 {
                self.fill_triangle([a, c, self.project(d)], color);
            }
        }
    }

    fn project(&self, [x, y, z, w]: [f32; 4]) -> [f32; 3] {
        let inv = w.recip();
        [
            (1.0 + x * inv) * self.width as f32 * 0.5,
            (1.0 - y * inv) * self.height as f32 * 0.5,
            z * inv,
        ]
    }

    fn fill_triangle(&mut self, [a, b, c]: [[f32; 3]; 3], [r, g, b_color]: [u8; 3]) {
        let area = edge(a, b, c[0], c[1]);
        if !area.is_finite() || area.abs() < 0.25 {
            return;
        }
        let left = a[0].min(b[0]).min(c[0]).floor().max(0.0) as usize;
        let right = (a[0].max(b[0]).max(c[0]).ceil() as usize).min(self.width);
        let top = a[1].min(b[1]).min(c[1]).floor().max(0.0) as usize;
        let bottom = (a[1].max(b[1]).max(c[1]).ceil() as usize).min(self.height);
        let inv_area = area.recip();
        let dw = [
            (b[1] - c[1]) * inv_area,
            (c[1] - a[1]) * inv_area,
            (a[1] - b[1]) * inv_area,
        ];
        let x = left as f32 + 0.5;
        for y in top..bottom {
            let py = y as f32 + 0.5;
            let [mut u, mut v, mut w] =
                [edge(b, c, x, py), edge(c, a, x, py), edge(a, b, x, py)].map(|e| e * inv_area);
            for px in left..right {
                if u >= 0.0 && v >= 0.0 && w >= 0.0 {
                    let z = u * a[2] + v * b[2] + w * c[2];
                    let index = y * self.width + px;
                    if z <= 1.0 && z < self.depth[index] {
                        self.depth[index] = z;
                        self.pixels[index] = [r, g, b_color, 255];
                    }
                }
                u += dw[0];
                v += dw[1];
                w += dw[2];
            }
        }
    }

    fn lines(&mut self, matrix: &Matrix, lines: &[LineSegmentVertex]) {
        for [start, end] in lines.as_chunks::<2>().0 {
            let [a, b] = [start, end].map(|vertex| {
                let [x, y, z] = vertex.position;
                transform(matrix, [x, y, z, 1.0])
            });
            let Some([lo, hi]) = visible_segment(a, b) else {
                continue;
            };
            let [start_px, end_px] = [lo, hi].map(|t| self.project(mix(a, b, t)));
            let [dx, dy, dz] = std::array::from_fn(|i| end_px[i] - start_px[i]);
            let steps = dx.abs().max(dy.abs()).ceil().max(1.0) as usize;
            let dt = 1.0 / steps as f32;
            let convert = |[r, g, b, a]: [f32; 4]| [srgb(r), srgb(g), srgb(b), a * 255.0];
            let [first, last] = [lo, hi].map(|t| convert(mix(start.color, end.color, t)));
            for step in 0..=steps {
                let t = step as f32 * dt;
                let x = (start_px[0] + t * dx) as usize;
                let y = (start_px[1] + t * dy) as usize;
                if x < self.width && y < self.height {
                    let z = start_px[2] + t * dz;
                    let index = y * self.width + x;
                    if z <= self.depth[index] {
                        self.pixels[index] =
                            mix(first, last, t).map(|channel| channel.round() as u8);
                    }
                }
            }
        }
    }
}

fn visible_segment(a: [f32; 4], b: [f32; 4]) -> Option<[f32; 2]> {
    let planes = |[x, y, z, w]: [f32; 4]| [w + x, w - x, w + y, w - y, z, w - z];
    let (mut lo, mut hi) = (0.0_f32, 1.0_f32);
    for (a, b) in planes(a).into_iter().zip(planes(b)) {
        if a < 0.0 && b < 0.0 {
            return None;
        }
        if a < 0.0 {
            lo = lo.max(a / (a - b));
        }
        if b < 0.0 {
            hi = hi.min(a / (a - b));
        }
    }
    (lo <= hi).then_some([lo, hi])
}

fn edge(a: [f32; 3], b: [f32; 3], x: f32, y: f32) -> f32 {
    (b[0] - a[0]) * (y - a[1]) - (b[1] - a[1]) * (x - a[0])
}

fn transform(matrix: &Matrix, [x, y, z, w]: [f32; 4]) -> [f32; 4] {
    std::array::from_fn(|i| {
        matrix[0][i] * x + matrix[1][i] * y + matrix[2][i] * z + matrix[3][i] * w
    })
}

fn compose(a: &Matrix, b: &Matrix) -> Matrix {
    b.map(|column| transform(a, column))
}

fn mix(a: [f32; 4], b: [f32; 4], t: f32) -> [f32; 4] {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
}

fn srgb(linear: f32) -> f32 {
    let srgb = if linear <= 0.003_130_8 {
        12.92 * linear
    } else {
        1.055 * linear.powf(1.0 / 2.4) - 0.055
    };
    srgb * 255.0
}

fn shade(color: [u8; 3], light: f32) -> [u8; 3] {
    color.map(|value| (f32::from(value) * light).round() as u8)
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use serde_json::json;

    pub(crate) fn game_config(bone: &str, view: &str, detail: bool) -> serde_json::Value {
        let points = GAME_OFFSET_BONES.map(|_| json!({"up": 0, "forward": 0}));
        json!({
            "width": 320, "height": 320, "paused": view == "live",
            "gamePoint": {
                "bone": bone, "view": view, "detail": detail, "points": points, "armPercent": 100,
                "legPercent": 100, "chestShiftCm": 0, "shoulderPercent": 100, "hipPercent": 100,
                "chestAnchor": "upper", "chestRotationPercent": 0,
                "elbowShiftCm": 0, "kneeShiftCm": 0, "proportionsEnabled": true, "pointsEnabled": true
            }
        })
    }

    pub(crate) fn assert_front_overview(scene: &Scene, pixel: impl Fn(usize) -> [u8; 3]) {
        let matrix = scene.camera().view_projection_matrix(1.0);
        let project = |[x, y, z]: [f32; 3]| {
            let [x, y, _, w] = transform(&matrix, [x, y, z, 1.0]);
            let col = ((1.0 + x / w) * 160.0) as usize;
            let row = ((1.0 - y / w) * 160.0) as usize;
            assert!(col < 310 && row < 320);
            row * 320 + col
        };
        for bone in GAME_OFFSET_BONES {
            let state = &scene.pose().bones[bone.index()];
            let base = if matches!(bone, Bone::LeftFoot | Bone::RightFoot) {
                FootOutputAnchor::Ankle.position(state)
            } else {
                state.tail
            };
            let up = match bone {
                Bone::LeftUpperLeg => 0.09,
                Bone::RightUpperLeg => -0.08,
                _ => 0.0,
            };
            let draft = base + state.rotation.rotate_vector(Vector::Y.scale(up));
            let center = project(base.0);
            let radius = if bone == Bone::Hip { 8 } else { 5 };
            assert!(
                (radius..=radius + 1).any(|dx| {
                    let [r, g, b] = pixel(center + dx);
                    r < 110 && g > 190 && b > 220
                }),
                "{bone:?} missing original ring"
            );
            let [r, g, b] = pixel(project(draft.0));
            assert!(r > 220 && g > 175 && b < 110, "{bone:?} missing draft");
        }
    }

    pub(crate) fn knee_edits() -> serde_json::Value {
        let mut config = game_config("LeftUpperLeg", "front", false);
        config["gamePoint"]["points"][3]["up"] = json!(9);
        config["gamePoint"]["points"][4]["up"] = json!(-8);
        config
    }

    #[test]
    fn game_front_overview_keeps_both_knee_edits_when_selecting_hip() {
        let mut scene = Scene::default();
        let mut config = knee_edits();
        scene.configure(&config.to_string());
        let target = scene.software_target().unwrap();
        scene.refresh(Instant::now(), target);
        let camera = scene.camera().clone();
        config["gamePoint"]["bone"] = json!("Hip");
        scene.configure(&config.to_string());
        scene.refresh(Instant::now(), target);
        assert_eq!(scene.camera(), &camera);
        let frame = scene.draw_software(target);
        assert_front_overview(&scene, |i| frame.pixels[i * 4..][..3].try_into().unwrap());
        scene.configure("{}");
        assert!(scene.game_markers().next().is_none());
    }

    #[test]
    fn game_overview_keeps_the_orbit_across_selection_changes() {
        for view in ["live", "side", "lift", "bend", "reach"] {
            let mut scene = Scene::default();
            let mut config = game_config("LeftUpperLeg", view, false);
            config["camera"] = json!({"orbitX": 32, "orbitY": 15});
            scene.configure(&config.to_string());
            let target = scene.software_target().unwrap();
            scene.refresh(Instant::now(), target);
            let camera = scene.camera().clone();
            config["gamePoint"]["bone"] = json!("RightUpperLeg");
            scene.configure(&config.to_string());
            scene.refresh(Instant::now(), target);
            assert_eq!(scene.camera(), &camera, "{view}");
            assert_eq!(scene.game_markers().count(), 8);
        }
    }

    #[test]
    fn t_pose_has_both_arms_extended_and_feet_on_the_floor() {
        let pose = t_pose();
        let left = pose.bones[Bone::LeftHand.index()];
        let right = pose.bones[Bone::RightHand.index()];
        assert!(left.tail.0[0] < -0.75 && right.tail.0[0] > 0.75);
        assert!((left.tail.0[1] - right.tail.0[1]).abs() < 1e-5);
        assert!(pose.bones[Bone::LeftFoot.index()].tail.0[1].abs() < 1e-5);
        assert!(
            (pose.bones[Bone::LeftFoot.index()].head.0[1]
                - SkeletonProportions::DEFAULT.foot_distance)
                .abs()
                < 1e-5
        );
    }

    #[test]
    fn game_preview_follows_the_raised_thigh_without_moving_the_pose_or_camera() {
        let mut scene = Scene::default();
        let now = Instant::now();
        let set = |scene: &mut Scene, up: i32, forward: i32| {
            let mut config = game_config("RightUpperLeg", "lift", true);
            config["gamePoint"]["points"][4] = json!({"up": up, "forward": forward});
            scene.configure(&config.to_string());
            assert!(scene.refresh(now, scene.software_target().unwrap()));
        };
        set(&mut scene, 0, 0);
        assert_eq!(scene.cadence(), None);
        let pose = *scene.pose();
        let camera = scene.camera().clone();
        let knee = pose.bones[Bone::RightUpperLeg.index()].tail;
        assert_eq!(camera.target(), knee.0);
        assert_eq!(scene.game_markers().count(), 1);
        assert_eq!(scene.game_markers().next().unwrap().draft, knee.0);
        assert!(knee.0[1] > pose.bones[Bone::LeftUpperLeg.index()].tail.0[1] + 0.25);
        assert!(knee.distance(pose.bones[Bone::RightLowerLeg.index()].head) < 1e-5);

        set(&mut scene, 8, 3);
        let marker = scene.game_markers().next().unwrap();
        assert_eq!(scene.pose().bones, pose.bones);
        assert_eq!(scene.camera(), &camera);
        assert_eq!(marker.original, knee.0);
        assert!((marker.draft[1] - knee.0[1] - 0.03).abs() < 1e-5);
        assert!((marker.draft[2] - knee.0[2] - 0.08).abs() < 1e-5);
    }

    #[test]
    fn game_lift_draws_both_segments_before_offsets_and_switches_layers_independently() {
        for style in ["mesh", "lines"] {
            let mut scene = Scene::default();
            let mut config = game_config("RightUpperLeg", "lift", true);
            config["styleMode"] = json!(style);
            config["gamePoint"]["kneeShiftCm"] = json!(5);
            config["gamePoint"]["points"][4]["up"] = json!(3);
            scene.configure(&config.to_string());
            let target = scene.software_target().unwrap();
            scene.refresh(Instant::now(), target);
            let camera = scene.camera().clone();
            let thigh = scene.pose().bones[Bone::RightUpperLeg.index()];
            let shin = scene.pose().bones[Bone::RightLowerLeg.index()];
            assert_eq!(scene.arm_status()[3], ArmStatus::Adjusted);
            let Some(GameOverlay::Limb([root, joint, end])) = scene.game_overlay().next() else {
                panic!("missing adjusted leg");
            };
            assert_eq!(root, thigh.head.0);
            let knee = Point::new(joint[0], joint[1], joint[2]);
            let ankle = Point::new(end[0], end[1], end[2]);
            assert!(ankle.distance(shin.tail) > 0.04);
            let expected_shin =
                (shin.tail - shin.head) - shin.rotation.rotate_vector(Vector::Y).scale(0.05);
            assert!((thigh.head.distance(knee) - thigh.length.0 + 0.05).abs() < 1e-5);
            assert!((ankle.distance(knee) - expected_shin.length()).abs() < 1e-5);
            let marker = scene.game_markers().next().unwrap();
            assert_eq!(marker.original, thigh.tail.0);
            let [x, y, z] = marker.draft;
            assert!(
                (thigh.head.distance(Point::new(x, y, z)) - thigh.length.0 + 0.08).abs() < 1e-5
            );

            let frame = scene.draw_software(target);
            for anchor in [thigh.head, ankle] {
                let [x, y, z] = (knee + (anchor - knee).scale(0.25)).0;
                let [x, y, _, w] = transform(&camera.view_projection_matrix(1.0), [x, y, z, 1.0]);
                let col = ((1.0 + x / w) * 160.0) as usize;
                let row = ((1.0 - y / w) * 160.0) as usize;
                let i = (row * 320 + col) * 4;
                assert_eq!(frame.pixels[i..i + 3], [255, 112, 188], "{style}");
            }

            config["gamePoint"]["pointsEnabled"] = json!(false);
            scene.configure(&config.to_string());
            scene.refresh(Instant::now(), target);
            assert_eq!(scene.game_markers().next().unwrap().draft, joint);
            config["gamePoint"]["proportionsEnabled"] = json!(false);
            config["gamePoint"]["pointsEnabled"] = json!(true);
            scene.configure(&config.to_string());
            scene.refresh(Instant::now(), target);
            assert_eq!(scene.arm_status(), [ArmStatus::Neutral; 4]);
            let Some(GameOverlay::Marker(marker)) = scene.game_overlay().next() else {
                panic!("disabled leg should leave only the marker");
            };
            assert!((marker.draft[2] - thigh.tail.0[2] - 0.03).abs() < 1e-5);
            assert_eq!(scene.camera(), &camera);
        }
    }

    #[test]
    fn game_torso_connects_the_adjusted_chest_hip_and_shoulders() {
        let mut scene = Scene::default();
        let mut config = game_config("UpperChest", "bend", false);
        scene.configure(&config.to_string());
        let target = scene.software_target().unwrap();
        scene.refresh(Instant::now(), target);
        let bones = scene.pose().bones;
        let camera = scene.camera().clone();
        config["gamePoint"]["chestShiftCm"] = json!(4);
        config["gamePoint"]["shoulderPercent"] = json!(110);
        scene.configure(&config.to_string());
        scene.refresh(Instant::now(), target);

        let chest = scene.game_markers().find(|m| m.selected).unwrap();
        assert_ne!(chest.draft, chest.original);
        let neck = bones[Bone::UpperChest.index()].head.0;
        let connected = |a, b| {
            scene
                .game_overlay()
                .any(|o| o == GameOverlay::Segment([a, b]))
        };
        assert!(connected(neck, chest.draft));
        let hip = scene
            .indexed_game_markers()
            .find(|(i, _)| *i == 0)
            .unwrap()
            .1;
        assert!(
            scene
                .game_overlay()
                .any(|o| matches!(o, GameOverlay::Segment([_, end]) if end == hip.draft))
        );
        for arm in [Bone::LeftUpperArm, Bone::RightUpperArm] {
            let shoulder = bones[arm.index()].head.0;
            assert!(scene.game_overlay().any(|o| {
                matches!(o, GameOverlay::Limb([root, _, _])
                    if root[0] * shoulder[0] > 0.0
                        && root[0].abs() > shoulder[0].abs()
                        && connected(neck, root))
            }));
        }
        assert_eq!(scene.pose().bones, bones);
        assert_eq!(scene.camera(), &camera);
        config["gamePoint"]["proportionsEnabled"] = json!(false);
        scene.configure(&config.to_string());
        scene.refresh(Instant::now(), target);
        assert!(
            scene
                .game_overlay()
                .all(|o| matches!(o, GameOverlay::Marker(m) if m.original == m.draft))
        );
    }

    #[test]
    fn paused_replay_switches_game_profiles_on_the_same_pose_and_camera() {
        let mut scene = Scene::default();
        let mut config = game_config("Hip", "live", false);
        config["replay"] = json!(true);
        config["gamePoint"]["points"][0]["up"] = json!(3);
        scene.configure(&config.to_string());
        let now = Instant::now();
        let target = scene.software_target().unwrap();
        scene.last_tick = Some(now);
        let pose = arm_example(0.15, 1.72);
        scene.presenter.stage_replay(Some(&pose));
        let wrist = pose.bones[Bone::LeftLowerArm.index()].tail + Vector::Y.scale(0.02);
        scene.game_inputs.wrists[0] = Some(wrist);
        scene.game_inputs.support[0].foot = 1.0;
        assert!(scene.refresh(now, target));
        let camera = scene.camera.clone();
        let hip = scene.game_markers().next().unwrap();
        assert!(!hip.selected);
        let [x, y, z] = hip.draft;
        let displacement = pose.bones[Bone::Hip.index()]
            .tail
            .distance(Point::new(x, y, z));
        assert!((displacement - 0.03).abs() < 1e-5);
        assert!(!scene.refresh(now, target));

        config["gamePoint"]["hipAnchor"] = json!("pelvis");
        config["gamePoint"]["pointsEnabled"] = json!(false);
        scene.configure(&config.to_string());
        assert!(scene.refresh(now, target));
        let hip = scene.game_markers().next().unwrap();
        assert_eq!(hip.draft, pose.bones[Bone::Hip.index()].head.0);
        assert_eq!(scene.camera, camera);

        config["gamePoint"]["elbowShiftCm"] = json!(3);
        config["gamePoint"]["hipPercent"] = json!(110);
        scene.configure(&config.to_string());
        assert!(scene.refresh(now, target));
        let game = scene.draft.as_ref().unwrap();
        assert_eq!(game.limbs[0].unwrap().unwrap()[2], wrist);
        assert_eq!(game.limbs[1], Err(ArmReachError::MissingWrist));
        assert_eq!(
            game,
            &game_pose(
                &pose.bones,
                [Some(wrist), None],
                [
                    GameSupport {
                        foot: 1.0,
                        knee: 0.0
                    },
                    GameSupport::default()
                ],
                GameProportions {
                    elbow_shift: Metres(0.03),
                    hip_percent: 110,
                    ..Default::default()
                },
            )
        );
        assert!(scene.game_overlay().any(|overlay| {
            matches!(overlay, GameOverlay::Limb([_, _, end]) if end == wrist.0)
        }));
        assert_eq!(scene.pose().bones, pose.bones);
        assert_eq!(scene.camera, camera);
        config["gamePoint"] = json!(null);
        scene.configure(&config.to_string());
        assert!(scene.refresh(now, target));
        assert!(scene.game_overlay().next().is_none());
        assert_eq!(scene.pose().bones, pose.bones);
        assert_eq!(scene.camera, camera);
    }

    #[test]
    fn game_live_free_legs_follow_hip_width_without_moving_the_mesh() {
        let mut scene = Scene::default();
        let mut config = game_config("Hip", "live", false);
        config["gamePoint"]["hipPercent"] = json!(110);
        scene.configure(&config.to_string());
        let now = Instant::now();
        scene.last_tick = Some(now);
        let pose = example_pose(None);
        scene.presenter.stage_replay(Some(&pose));
        scene.refresh(now, scene.software_target().unwrap());
        let hip = scene.game_markers().find(|m| m.selected).unwrap();
        for (i, thigh) in [(1_usize, Bone::LeftUpperLeg), (2, Bone::RightUpperLeg)] {
            let original = pose.bones[thigh.index()].head;
            let shift = (original.0[0] - hip.original[0]) * 0.1;
            let (_, foot) = scene.indexed_game_markers().find(|(j, _)| *j == i).unwrap();
            assert!((foot.draft[0] - foot.original[0] - shift).abs() < 1e-5);
            assert!(scene.game_overlay().any(|o| {
                matches!(o, GameOverlay::Segment([start, root])
                    if start == hip.draft && (root[0] - original.0[0] - shift).abs() < 1e-5)
            }));
        }
        assert_eq!(scene.pose().bones, pose.bones);
    }

    #[test]
    fn game_leg_scale_moves_only_the_raised_foot_and_joins_both_legs_to_the_hip() {
        for (selected, raised, planted) in [("LeftFoot", 1, 2), ("RightFoot", 2, 1)] {
            let mut scene = Scene::default();
            let mut config = game_config(selected, "lift", false);
            config["gamePoint"]["legPercent"] = json!(95);
            scene.configure(&config.to_string());
            let target = scene.software_target().unwrap();
            scene.refresh(Instant::now(), target);
            let marker = |index: usize| {
                scene
                    .indexed_game_markers()
                    .find(|(i, _)| *i == index)
                    .unwrap()
                    .1
            };
            let hip = marker(0);
            let foot = marker(raised);
            assert_ne!(hip.draft, hip.original);
            assert_ne!(foot.draft, foot.original);
            let fixed = marker(planted);
            for (a, b) in fixed.draft.into_iter().zip(fixed.original) {
                assert!((a - b).abs() < 1e-5);
            }
            for index in [raised, planted] {
                let knee = marker(index + 2).draft;
                let sole = scene.draft.as_ref().unwrap().points[index].tail.0;
                let segment = |a, b| {
                    scene
                        .game_overlay()
                        .any(|o| o == GameOverlay::Segment([a, b]))
                };
                assert!(scene.game_overlay().any(|o| {
                    matches!(o, GameOverlay::Limb([root, joint, end])
                        if joint == knee && segment(hip.draft, root) && segment(end, sole))
                }));
            }
            config["gamePoint"]["points"][raised]["up"] = json!(3);
            scene.configure(&config.to_string());
            scene.refresh(Instant::now(), target);
            let offset = scene.game_markers().find(|m| m.selected).unwrap();
            let [x, y, z] = offset.draft;
            let [u, v, w] = foot.draft;
            assert!(((x - u).hypot(y - v).hypot(z - w) - 0.03).abs() < 1e-5);
            config["gamePoint"]["pointsEnabled"] = json!(false);
            scene.configure(&config.to_string());
            scene.refresh(Instant::now(), target);
            assert_eq!(scene.game_markers().find(|m| m.selected), Some(foot));
        }
    }

    #[test]
    fn game_bend_scales_both_elbows_before_offsets_without_moving_the_example() {
        let mut scene = Scene::default();
        let mut config = game_config("LeftUpperArm", "bend", false);
        config["gamePoint"]["points"][6]["up"] = json!(4);
        scene.configure(&config.to_string());
        let target = scene.software_target().unwrap();
        scene.refresh(Instant::now(), target);
        assert_eq!(scene.arm_status(), [ArmStatus::Neutral; 4]);
        let bones = scene.pose().bones;
        let camera = scene.camera().clone();

        config["gamePoint"]["armPercent"] = json!(80);
        scene.configure(&config.to_string());
        scene.refresh(Instant::now(), target);
        assert_eq!(scene.pose().bones, bones);
        assert_eq!(scene.camera(), &camera);
        assert_eq!(
            json!(scene.arm_status()),
            json!(["adjusted", "adjusted", "neutral", "neutral"])
        );
        for (index, up) in [(6, 0.04), (7, 0.0)] {
            let arm = &bones[GAME_OFFSET_BONES[index].index()];
            let (_, marker) = scene
                .indexed_game_markers()
                .find(|&(i, _)| i == index)
                .unwrap();
            assert_eq!(marker.original, arm.tail.0);
            let [x, y, z] = marker.draft;
            let distance = arm.head.distance(Point::new(x, y, z));
            assert!((distance - (arm.length.0 * 0.8 - up)).abs() < 1e-5);
        }
    }

    #[test]
    fn game_reach_reports_the_shortfall_and_binds_to_the_extended_arm() {
        let mut scene = Scene::default();
        let mut config = game_config("RightUpperArm", "reach", true);
        config["gamePoint"]["points"][7]["forward"] = json!(5);
        scene.configure(&config.to_string());
        let target = scene.software_target().unwrap();
        scene.refresh(Instant::now(), target);
        let physical = scene.game_markers().next().unwrap();
        assert_ne!(physical.draft, physical.original);

        config["gamePoint"]["armPercent"] = json!(90);
        scene.configure(&config.to_string());
        scene.refresh(Instant::now(), target);
        let bones = &scene.pose().bones;
        let upper = &bones[Bone::RightUpperArm.index()];
        let lower = &bones[Bone::RightLowerArm.index()];
        let gap = upper.head.distance(lower.tail) - (upper.length.0 + lower.length.0) * 0.9;
        let cm = (gap * 100.0).round() as u32;
        assert!(cm > 0);
        assert_eq!(
            json!(scene.arm_status()),
            json!([{"gapCm": cm}, {"gapCm": cm}, "neutral", "neutral"])
        );
        let marker = scene.game_markers().next().unwrap();
        assert_eq!(marker.original, physical.original);
        let Some(GameOverlay::Limb([root, joint, end])) = scene.game_overlay().next() else {
            panic!("missing extended arm");
        };
        assert_eq!(root, upper.head.0);
        assert_eq!(end, lower.tail.0);
        let direction = (lower.tail - upper.head).normalize_or_zero();
        let elbow = upper.head + direction.scale(upper.length.0 * 0.9);
        let point = |[x, y, z]: [f32; 3]| Point::new(x, y, z);
        assert!(elbow.distance(point(joint)) < 1e-5);
        assert!((elbow.distance(point(marker.draft)) - 0.05).abs() < 1e-5);
    }

    #[test]
    fn game_live_reports_each_wrist_gap_without_reverting_the_elbows() {
        let mut scene = Scene::default();
        let mut config = game_config("LeftUpperArm", "live", false);
        config["gamePoint"]["armPercent"] = json!(105);
        config["gamePoint"]["elbowShiftCm"] = json!(3.1);
        scene.configure(&config.to_string());
        let now = Instant::now();
        scene.last_tick = Some(now);
        let pose = arm_example(0.15, 1.72);
        scene.presenter.stage_replay(Some(&pose));
        let arms = [Bone::LeftUpperArm, Bone::RightUpperArm];
        for (i, lower) in [Bone::LeftLowerArm, Bone::RightLowerArm]
            .into_iter()
            .enumerate()
        {
            let upper = pose.bones[arms[i].index()];
            let reach = (upper.length.0 + pose.bones[lower.index()].length.0) * 1.05;
            scene.game_inputs.wrists[i] = Some(
                upper.head + Vector::X.scale(if i == 0 { -reach - 0.04 } else { reach + 0.05 }),
            );
        }
        scene.refresh(now, scene.software_target().unwrap());
        assert_eq!(
            json!(scene.arm_status()),
            json!([{"gapCm": 4}, {"gapCm": 5}, "neutral", "neutral"])
        );
        for (i, bone) in arms.into_iter().enumerate() {
            let arm = pose.bones[bone.index()];
            let marker = scene
                .indexed_game_markers()
                .find(|(slot, _)| *slot == 6 + i)
                .unwrap()
                .1;
            let [x, y, z] = marker.draft;
            let length = arm.length.0 * 1.05 - 0.031;
            let expected = arm.head + Vector::X.scale(if i == 0 { -length } else { length });
            assert!(expected.distance(Point::new(x, y, z)) < 1e-5);
        }
    }

    #[test]
    fn game_live_elbow_shift_uses_the_tracked_wrist_until_lost() {
        let mut scene = Scene::default();
        let mut config = game_config("LeftUpperArm", "live", true);
        config["gamePoint"]["elbowShiftCm"] = json!(3);
        scene.configure(&config.to_string());
        let target = scene.software_target().unwrap();
        let now = Instant::now();
        scene.last_tick = Some(now);
        let pose = arm_example(0.15, 1.72);
        scene.presenter.stage_replay(Some(&pose));
        let arm = pose.bones[Bone::LeftUpperArm.index()];
        let wrist = pose.bones[Bone::LeftLowerArm.index()].tail + Vector::Y.scale(0.02);
        scene.game_inputs.wrists[0] = Some(wrist);
        scene.refresh(now, target);
        let Some(GameOverlay::Limb([root, joint, end])) = scene.game_overlay().next() else {
            panic!("missing live arm");
        };
        assert_eq!(root, arm.head.0);
        assert_eq!(end, wrist.0);
        assert_eq!(scene.game_markers().next().unwrap().draft, joint);
        let [x, y, z] = joint;
        assert!((arm.head.distance(Point::new(x, y, z)) - arm.length.0 + 0.03).abs() < 1e-5);

        scene.game_inputs.wrists[0] = None;
        scene.configure(&config.to_string());
        scene.refresh(now, target);
        assert_eq!(scene.arm_status()[0], ArmStatus::Missing);
        let Some(GameOverlay::Marker(marker)) = scene.game_overlay().next() else {
            panic!("lost wrist must remove the arm overlay");
        };
        assert_eq!(marker.draft, arm.tail.0);
    }

    #[test]
    fn game_live_never_substitutes_a_forearm_tail_for_a_missing_wrist() {
        let mut scene = Scene::default();
        let mut config = game_config("LeftUpperArm", "live", false);
        config["gamePoint"]["armPercent"] = json!(110);
        scene.configure(&config.to_string());
        let now = Instant::now();
        scene.last_tick = Some(now);
        let pose = arm_example(0.15, 1.72);
        scene.presenter.stage_replay(Some(&pose));
        scene.game_inputs.wrists = [None, Some(pose.bones[Bone::RightUpperArm.index()].head)];
        scene.refresh(now, scene.software_target().unwrap());
        assert_eq!(
            json!(scene.arm_status()),
            json!(["missing", "ambiguous", "neutral", "neutral"])
        );
        for marker in scene.game_markers() {
            assert_eq!(marker.draft, marker.original);
        }
    }

    #[test]
    fn game_live_closeup_tracks_the_staged_elbow_after_a_view_change() {
        let mut scene = Scene::default();
        let now = Instant::now();
        let mut config = game_config("LeftUpperArm", "front", false);
        config["gamePoint"]["points"][6]["up"] = json!(6);
        scene.configure(&config.to_string());
        let target = scene.software_target().unwrap();
        scene.refresh(now, target);
        let overview = scene.camera().position();
        let center = scene.camera().target();
        assert!(overview[2] < center[2] && overview[0] == center[0]);

        config["gamePoint"]["view"] = json!("live");
        config["paused"] = json!(true);
        config["gamePoint"]["points"][7]["up"] = json!(6);
        scene.configure(&config.to_string());
        scene.refresh(now, target);
        let mut pose = t_pose();
        for state in &mut pose.bones {
            state.head.0[0] -= 0.2;
            state.tail.0[0] -= 0.2;
        }
        let point = pose.bones[Bone::LeftUpperArm.index()].tail.0;
        scene.presenter.stage_replay(Some(&pose));
        config["gamePoint"]["bone"] = json!("Hip");
        scene.configure(&config.to_string());
        scene.refresh(now, target);
        for (bone, shift) in [(Bone::LeftUpperArm, 0.06), (Bone::RightUpperArm, -0.06)] {
            let elbow = pose.bones[bone.index()].tail.0;
            let marker = scene.game_markers().find(|m| m.original == elbow).unwrap();
            assert!(!marker.selected);
            assert!((marker.draft[0] - elbow[0] - shift).abs() < 1e-5);
        }

        config["gamePoint"]["bone"] = json!("LeftUpperArm");
        config["gamePoint"]["detail"] = json!(true);
        scene.configure(&config.to_string());
        scene.refresh(now, target);
        assert_eq!(scene.camera().target(), point);
        let marker = scene.game_markers().next().unwrap();
        assert_eq!(marker.original, point);
        assert!((marker.draft[0] - point[0] - 0.06).abs() < 1e-5);
        assert!((marker.draft[1] - point[1]).abs() < 1e-5);
    }

    #[test]
    fn game_foot_preview_uses_the_physical_axes_and_overlays_both_styles() {
        for style in ["mesh", "lines"] {
            let mut scene = Scene::default();
            let mut config = game_config("LeftFoot", "side", true);
            config["width"] = json!(252);
            config["height"] = json!(252);
            config["styleMode"] = json!(style);
            config["gamePoint"]["points"][1]["up"] = json!(8);
            scene.configure(&config.to_string());
            let target = scene.software_target().unwrap();
            scene.refresh(Instant::now(), target);
            let frame = scene.draw_software(target);
            let pixel = |x: usize, y: usize| &frame.pixels[(y * 252 + x) * 4..][..3];
            assert_eq!(pixel(133, 126), [74, 231, 255], "original ring");
            assert_eq!(pixel(126, 102), [255, 209, 71], "connector");
            assert_eq!(pixel(126, 78), [255, 209, 71], "draft above toe");
            assert_ne!(pixel(126, 126), [255, 209, 71], "open center");
        }
    }

    #[test]
    fn live_torso_markers_use_output_axes_and_remain_pickable() {
        let mut scene = Scene::default();
        let mut config = game_config("UpperChest", "live", false);
        config["gamePoint"]["hipAnchor"] = json!(25);
        config["gamePoint"]["chestAnchor"] = json!("center");
        config["gamePoint"]["chestRotationPercent"] = json!(100);
        config["gamePoint"]["points"][5]["forward"] = json!(14);
        scene.configure(&config.to_string());
        let now = Instant::now();
        scene.last_tick = Some(now);
        let mut pose = example_pose(None);
        let lower = &mut pose.bones[Bone::LowerChest.index()];
        lower.rotation = Rotation::from_axis_angle(Vector::Y, std::f32::consts::FRAC_PI_2);
        scene.presenter.stage_replay(Some(&pose));
        let target = scene.software_target().unwrap();
        scene.refresh(now, target);

        let hip = pose.bones[Bone::Hip.index()];
        let chest = pose.bones[Bone::UpperChest.index()];
        let center = chest
            .tail
            .lerp(pose.bones[Bone::LowerChest.index()].tail, 0.5);
        let matrix = scene.camera().view_projection_matrix(1.0);
        for (slot, expected) in [
            (0, hip.tail.lerp(hip.head, 0.5)),
            (5, center + Vector::new(-0.14, 0.0, 0.0)),
        ] {
            let (_, marker) = scene
                .indexed_game_markers()
                .find(|(i, _)| *i == slot)
                .unwrap();
            assert_eq!(
                marker.original,
                pose.bones[GAME_OFFSET_BONES[slot].index()].tail.0
            );
            let [x, y, z] = marker.draft;
            assert!(Point::new(x, y, z).distance(expected) < 1e-5);
            let [x, y, z] = expected.0;
            let [x, y, _, w] = transform(&matrix, [x, y, z, 1.0]);
            config["pick"] =
                json!({"id": slot, "x": (1.0 + x / w) * 0.5, "y": (1.0 - y / w) * 0.5});
            scene.configure(&config.to_string());
            scene.refresh(now, target);
            assert_eq!(scene.interaction_event(target).unwrap()["pick"], slot);
        }
        assert_eq!(scene.pose().bones, pose.bones);
        assert!(
            scene
                .game_overlay()
                .all(|o| matches!(o, GameOverlay::Marker(_)))
        );
    }

    #[test]
    fn invalid_torso_settings_do_not_replace_the_preview() {
        let mut scene = Scene::default();
        let mut config = game_config("Hip", "front", true);
        config["gamePoint"]["hipAnchor"] = json!("pelvis");
        scene.configure(&config.to_string());
        let target = scene.software_target().unwrap();
        for (key, value) in [
            ("hipAnchor", json!(101)),
            ("chestAnchor", json!("unknown")),
            ("chestRotationPercent", json!(101)),
            ("chestRotationPercent", json!(33.5)),
        ] {
            let mut invalid = game_config("Hip", "front", true);
            invalid["gamePoint"][key] = value;
            scene.configure(&invalid.to_string());
            scene.refresh(Instant::now(), target);
            assert_eq!(
                scene.game_markers().next().unwrap().draft,
                scene.pose().bones[Bone::Hip.index()].head.0
            );
        }
    }

    #[test]
    fn output_only_adjustments_move_markers_without_redrawing_the_skeleton() {
        let mut scene = Scene::default();
        let mut config = game_config("Hip", "front", false);
        config["gamePoint"]["hipAnchor"] = json!("pelvis");
        config["gamePoint"]["ankleMode"] = json!("tracker");
        config["gamePoint"]["ankleHeightCm"] = json!(5);
        config["gamePoint"]["ankleShiftCm"] = json!(3);
        config["gamePoint"]["pointsEnabled"] = json!(false);
        scene.configure(&config.to_string());
        let target = scene.software_target().unwrap();
        let now = Instant::now();
        scene.refresh(now, target);
        let bones = &scene.pose().bones;
        let hip = &bones[Bone::Hip.index()];
        let foot = &bones[Bone::LeftFoot.index()];
        let expected = foot.head + foot.rotation.rotate_vector(Vector::new(0.0, 0.05, -0.03));
        let marker = |slot| {
            scene
                .indexed_game_markers()
                .find(|(i, _)| *i == slot)
                .unwrap()
                .1
        };
        assert_eq!(marker(0).original, hip.tail.0);
        assert_eq!(marker(0).draft, hip.head.0);
        assert_eq!(marker(1).original, foot.head.0);
        let [x, y, z] = marker(1).draft;
        assert!(Point::new(x, y, z).distance(expected) < 1e-5);
        assert!(
            scene
                .game_overlay()
                .all(|o| matches!(o, GameOverlay::Marker(_)))
        );

        config["gamePoint"]["proportionsEnabled"] = json!(false);
        scene.configure(&config.to_string());
        scene.refresh(now, target);
        assert!(scene.game_markers().all(|m| m.draft == m.original));
    }

    #[test]
    fn game_foot_anchor_moves_original_and_draft_for_instep_ankle_and_classic() {
        let target = preview_target_spec(320.0, 320.0, 1.0).unwrap();
        let now = Instant::now();
        for (label, expected_anchor) in [
            (None, FootOutputAnchor::Ankle),
            (Some("instep"), FootOutputAnchor::Instep),
            (Some("ankle"), FootOutputAnchor::Ankle),
            (Some("classic"), FootOutputAnchor::Classic),
        ] {
            let mut scene = Scene::default();
            let mut config = game_config("LeftFoot", "side", false);
            if let Some(label) = label {
                config["gamePoint"]["footAnchor"] = json!(label);
            }
            config["gamePoint"]["points"][1] = json!({"up": 4, "forward": -2});
            scene.configure(&config.to_string());
            scene.refresh(now, target);
            let foot = &scene.pose().bones[Bone::LeftFoot.index()];
            let base = expected_anchor.position(foot);
            let expected_draft = base
                + BindingOffset {
                    up: Metres(0.04),
                    forward: Metres(-0.02),
                }
                .displacement(foot);
            let marker = scene
                .indexed_game_markers()
                .find(|(slot, _)| *slot == 1)
                .unwrap()
                .1;
            assert_eq!(marker.original, base.0, "{label:?}");
            let [x, y, z] = marker.draft;
            assert!(
                Point::new(x, y, z).distance(expected_draft) < 1e-5,
                "{label:?}: {:?} != {expected_draft:?}",
                marker.draft
            );
            config["gamePoint"]["pointsEnabled"] = json!(false);
            scene.configure(&config.to_string());
            scene.refresh(now, target);
            let disabled = scene
                .indexed_game_markers()
                .find(|(slot, _)| *slot == 1)
                .unwrap()
                .1;
            assert_eq!(disabled.original, base.0);
            assert_eq!(disabled.draft, base.0);
        }
    }

    #[test]
    fn guide_repaints_on_configuration_and_replay_but_not_while_idle() {
        let mut scene = Scene::default();
        let now = Instant::now();
        let still = r#"{"guideMotion":"Step","guideView":"side","width":240,"height":160}"#;
        scene.configure(still);
        let target = scene.software_target().unwrap();
        assert_eq!((target.width, target.height), (240, 160));
        assert_eq!(scene.cadence(), None);
        assert!(scene.refresh(now, target));
        let peak = *scene.pose();
        assert!(!scene.refresh(now, target));
        assert!(scene.pose().visually_matches(&peak));
        scene.configure(still);
        assert!(!scene.refresh(now + FRAME_INTERVAL, target));
        scene.configure(r#"{"guideMotion":"Step","guideView":"side","guidePlaying":true}"#);
        assert_eq!(scene.cadence(), Some(FRAME_INTERVAL));
        assert!(scene.refresh(now + 2 * FRAME_INTERVAL, target));
        assert!(!peak.visually_matches(scene.pose()));
        scene.configure(r#"{"guideMotion":"Step","guidePlaying":true,"paused":true}"#);
        assert_eq!(scene.cadence(), None);
        scene.refresh(now + 3 * FRAME_INTERVAL, target);
        assert!(!scene.refresh(now + Duration::from_secs(2), target));
    }

    #[test]
    fn draw_reuses_only_a_fresh_unchanged_watcher_sample() {
        let mut scene = Scene::default();
        scene.configure(r#"{"guideMotion":"Step","guideLoop":true,"guidePlaying":true}"#);
        let target = preview_target_spec(300.0, 180.0, 1.0).unwrap();
        let now = Instant::now();
        assert!(scene.refresh(now, target));
        let start = *scene.pose();
        scene.prepare_draw(now + Duration::from_millis(1), target);
        assert!(scene.pose().visually_matches(&start));

        let next = now + Duration::from_millis(550);
        assert!(scene.refresh(next, target));
        let lead = *scene.pose();
        scene.prepare_draw(next + Duration::from_millis(550), target);
        assert!(!scene.pose().visually_matches(&lead));

        let next = now + Duration::from_millis(1650);
        assert!(scene.refresh(next, target));
        let before = scene.camera().clone();
        scene.configure(
            r#"{"guideMotion":"Step","guideLoop":true,"guidePlaying":true,"height":180,"camera":{"orbitX":20}}"#,
        );
        scene.prepare_draw(next + Duration::from_millis(1), target);
        assert_ne!(scene.camera(), &before);
    }

    #[test]
    fn chooser_step_advances_over_planted_feet_and_holds_before_repeating() {
        let mut scene = Scene::default();
        scene.configure(r#"{"guideMotion":"Step","guideLoop":true,"guidePlaying":true}"#);
        let target = preview_target_spec(300.0, 180.0, 1.0).unwrap();
        let now = Instant::now();
        let mut sample = |ms| {
            scene.refresh(now + Duration::from_millis(ms), target);
            *scene.pose()
        };
        let start = sample(0);
        let lead = sample(644);
        let split = sample(1204);
        let follow = sample(1764);
        let end = sample(2240);
        let head = Bone::Head.index();
        let left = Bone::LeftFoot.index();
        let right = Bone::RightFoot.index();
        assert!(lead.bones[head].head.0[0] > 0.05);
        assert!(follow.bones[head].head.0[0] < -0.05);
        assert!(lead.bones[left].head.0[1] > lead.bones[right].head.0[1]);
        assert!(follow.bones[right].head.0[1] > follow.bones[left].head.0[1]);
        for pose in [&lead, &split] {
            assert!(pose.bones[right].head.distance(start.bones[right].head) < 0.001);
        }
        for pose in [&split, &follow] {
            assert!(pose.bones[left].head.distance(end.bones[left].head) < 0.001);
        }
        for bone in [head, left, right] {
            let travel = start.bones[bone].head.0[2] - end.bones[bone].head.0[2];
            assert!((travel - 0.54).abs() < 0.001);
        }
        assert!(sample(2750).visually_matches(&end));
        assert!(sample(2800).visually_matches(&start));
        assert!(sample(3444).visually_matches(&lead));
    }

    #[test]
    fn chooser_pose_starts_still_then_loops_and_resumes_the_displayed_sample() {
        use dangofbt_viewport::guide::GuideMotion;

        let mut scene = Scene::default();
        let still = r#"{"guideMotion":"PoseSideTiptoe","guideLoop":true}"#;
        let play = r#"{"guideMotion":"PoseSideTiptoe","guideLoop":true,"guidePlaying":true}"#;
        let target = preview_target_spec(300.0, 180.0, 1.0).unwrap();
        let now = Instant::now();
        let at = |ms| now + Duration::from_millis(ms);
        let motion = GuideMotion::PoseSideTiptoe;
        let peak = motion.sample(motion.key_phase());
        scene.configure(still);
        assert_eq!(scene.cadence(), None);
        scene.refresh(now, target);
        assert!(scene.pose().visually_matches(&peak));
        scene.configure(play);
        assert_eq!(scene.cadence(), Some(FRAME_INTERVAL));
        scene.refresh(at(1000), target);
        assert!(scene.pose().visually_matches(&motion.sample(0.08)));
        // Halfway through the descent (0.17 * 3.2 s = 544 ms) matches phase 0.25.
        scene.refresh(at(1544), target);
        let midway = *scene.pose();
        assert!(midway.visually_matches(&motion.sample(0.25)));
        scene.refresh(at(2200), target);
        assert!(scene.pose().visually_matches(&peak));
        scene.refresh(at(3100), target);
        assert!(scene.pose().visually_matches(&peak));
        // Pause during the return phase and verify resume continues from the paused sample.
        scene.refresh(at(3624), target);
        let returning = *scene.pose();
        assert!(returning.visually_matches(&midway));
        scene.configure(still);
        assert_eq!(scene.cadence(), None);
        scene.refresh(at(3900), target);
        assert!(scene.pose().visually_matches(&returning));
        assert!(!scene.refresh(at(50_000), target));
        scene.configure(play);
        scene.refresh(at(60_000), target);
        assert!(scene.pose().visually_matches(&returning));
        // 576 ms later completes the 3.2 s cycle (2624 + 576 = 3200 ms) back to neutral.
        scene.refresh(at(60_576), target);
        assert!(scene.pose().visually_matches(&motion.sample(0.08)));
        scene.refresh(at(61_120), target);
        assert!(scene.pose().visually_matches(&midway));
        scene.configure(r#"{"guideMotion":"PoseBack","guideLoop":true,"guidePlaying":true}"#);
        scene.refresh(at(62_000), target);
        assert!(
            scene
                .pose()
                .visually_matches(&GuideMotion::PoseBack.sample(0.0))
        );
    }

    #[test]
    fn cumulative_input_survives_remount_and_resets_without_inverse_drag() {
        let mut scene = Scene::default();
        let now = Instant::now();
        let input = r#"{"scene":"imu","width":300,"height":200,"camera":{"orbitX":20,"panY":8,"zoom":0.25}}"#;
        scene.configure(input);
        let target = scene.software_target().unwrap();
        assert!(scene.refresh(now, target));
        let mut expected = OrbitCamera::new_imu();
        expected.on_orbit(20.0, 0.0, 200.0);
        expected.on_pinch(0.25_f32.exp());
        expected.on_pan(0.0, 8.0, 200.0);
        assert_eq!(scene.camera(), &expected);
        scene.configure(input);
        assert!(!scene.refresh(now, target));
        scene.configure(
            r#"{"scene":"imu","height":200,"camera":{"orbitX":25,"panY":8,"zoom":0.25}}"#,
        );
        assert!(scene.refresh(now, target));
        expected.on_orbit(5.0, 0.0, 200.0);
        assert_eq!(scene.camera(), &expected);
        scene.configure(r#"{"scene":"imu","height":200,"resetCamera":1}"#);
        assert!(scene.refresh(now, target));
        assert_eq!(scene.camera(), &OrbitCamera::new_imu());
    }

    fn assert_case_axes(sample: ImuSample, top: [f32; 3], face: [f32; 3]) {
        let mut scene = Scene::default();
        scene.configure(r#"{"scene":"imu"}"#);
        scene.stage_imu(sample);
        let matrix = scene.imu().unwrap().model_instance().model_matrix;
        for (axis, expected) in [(matrix[1], top), (matrix[2], face)] {
            let length = axis[0].hypot(axis[1]).hypot(axis[2]);
            for (value, target) in axis.into_iter().zip(expected) {
                assert!(
                    (value / length - target).abs() < 1e-5,
                    "{axis:?} != {expected:?}"
                );
            }
        }
    }

    #[test]
    fn full_reset_does_not_turn_a_stationary_case_in_tracker_details() {
        use dangofbt_domain::{
            ActiveStatus, HardwareTrackerId, MonoTime, RawRotation, ResetKind, Revision,
            TrackerIdentity, TrackerStatus,
        };
        use dangofbt_solver::{ResetTracker, ResetsManager, TrackerCalibration};
        use dangofbt_state::{MountingProjection, TrackerRegistry};

        let mut registry = TrackerRegistry::default();
        let key = registry.register(
            TrackerIdentity::Persistent(HardwareTrackerId::HidRadioV3 {
                hardware_id: [1; 8],
            }),
            Revision(1),
        );
        let mut row = registry.remove(key).unwrap();
        for (angles, top, face) in [
            ([0., 0., 180.], [0., -1., 0.], [0., 0., 1.]),
            ([0., 180., 0.], [0., 1., 0.], [0., 0., -1.]),
            ([-90., 0., 0.], [0., 0., -1.], [0., 1., 0.]),
            ([90., 0., 0.], [0., 0., 1.], [0., -1., 0.]),
        ] {
            row.assigned_bone = None;
            row.mounting = None;
            row.raw_rotation_deg = Some(angles);
            row.rotation_xyzw = Some(xyzw(angles));
            assert_case_axes(overview_imu(&row).unwrap(), top, face);

            row.assigned_bone = Some(Bone::Hip);
            row.mounting = Some(MountingProjection {
                yaw_deg: None,
                yaw_offset_deg: 0.,
                sensor_to_bone: None,
                position: None,
            });
            assert_case_axes(overview_imu(&row).unwrap(), top, face);
            let mut tracker = ResetTracker {
                tracker_id: Some(1),
                bone: row.assigned_bone,
                raw: RawRotation::from_wire_xyzw(xyzw(angles)),
                position: None,
                status: TrackerStatus::Active(ActiveStatus::Ok),
                calibration: TrackerCalibration::default(),
                manual_mounting: Rotation::IDENTITY,
                is_hmd: false,
                yaw_smoothing: None,
                mounting_applied: false,
            };
            ResetsManager::default().apply(
                MonoTime::from_elapsed(Duration::ZERO),
                &ResetKind::Full,
                std::slice::from_mut(&mut tracker),
            );
            let cal = tracker.calibration;
            let body = cal.calibrated(tracker.raw, 0.);
            assert!(body.angle_between(Rotation::IDENTITY) < 1e-5);
            row.rotation_xyzw = Some(body.xyzw());
            row.mounting.as_mut().unwrap().sensor_to_bone =
                Some(cal.bone_to_sensor_basis().inverse().into_space());
            assert_case_axes(overview_imu(&row).unwrap(), top, face);
        }
    }

    #[test]
    fn detail_telemetry_uses_raw_attitude_and_skips_acceleration_only_packets() {
        let ring = |raw_rotation_deg| TelemetrySample::Imu {
            t_ms: 0.0,
            accel: [0.; 3],
            euler_deg: [0.; 3],
            raw_accel: None,
            linear_accel: None,
            raw_rotation_deg,
            adjusted_rotation_deg: raw_rotation_deg.map(|_| [0.; 3]),
        };
        let sample = ring_imu(&ring(Some([0., 0., 180.]))).unwrap();
        assert_case_axes(sample, [0., -1., 0.], [0., 0., 1.]);
        assert!(ring_imu(&ring(None)).is_none());
    }

    fn imu_packet(
        t_ms: f64,
        raw_accel: Option<[f32; 3]>,
        raw_rotation_deg: Option<[f32; 3]>,
    ) -> TelemetrySample {
        TelemetrySample::Imu {
            t_ms,
            accel: raw_accel.unwrap_or_default(),
            euler_deg: raw_rotation_deg.unwrap_or_default(),
            raw_accel,
            raw_rotation_deg,
            adjusted_rotation_deg: None,
            linear_accel: None,
        }
    }

    fn motion(scene: &mut Scene, ms: f64, packets: impl IntoIterator<Item = TelemetrySample>) {
        scene.imu_batch.clear();
        scene.imu_batch.extend(packets);
        scene.stage_motion(ms, None);
    }

    fn calibration_row() -> TrackerSummary {
        use dangofbt_domain::{HardwareTrackerId, Revision, TrackerIdentity};
        let mut registry = dangofbt_state::TrackerRegistry::default();
        let key = registry.register(
            TrackerIdentity::Persistent(HardwareTrackerId::HidRadioV3 {
                hardware_id: [1; 8],
            }),
            Revision(1),
        );
        let mut row = registry.remove(key).unwrap();
        row.status = TrackerStatus::Active(ActiveStatus::Ok);
        row
    }

    #[test]
    fn accel_guide_requires_a_steady_hold_for_each_face_and_edge() {
        let mut scene = Scene::default();
        scene.configure(r#"{"scene":"imu","calibrationGuide":{"mode":"accel18","active":true}}"#);
        let mut ms = 0.;
        let mut sample = |scene: &mut Scene, a| {
            motion(scene, ms, [imu_packet(ms, Some(a), None)]);
            ms += 100.;
        };
        for _ in 0..8 {
            sample(&mut scene, [15., 0., 0.]);
        }
        for i in 0..12 {
            sample(&mut scene, [9.8, if i % 2 == 0 { 0. } else { 1. }, 0.]);
        }
        assert!(scene.coverage.captured_poses.is_empty());
        for (i, &dir) in ACCEL_DIRECTIONS.iter().enumerate() {
            let a = dir.map(|v| v * 9.81);
            for _ in 0..4 {
                sample(&mut scene, a);
            }
            let Some(ImuCalibrationOverlay::Accel18Poses {
                captured_dirs,
                dwell_progress,
                live_gravity_dir: Some(live),
                ..
            }) = scene.imu().unwrap().calibration_overlay
            else {
                panic!("missing pose guide")
            };
            assert!(sensor_vector(live).dot(sensor_vector(dir)) > 0.9999);
            assert!((dwell_progress - 0.5).abs() < 1e-5);
            assert_eq!(captured_dirs.len(), i);
            for _ in 0..3 {
                sample(&mut scene, a);
            }
            assert_eq!(scene.coverage.covered_mask, (1 << (i + 1)) - 1);
        }
        assert_eq!(scene.coverage.captured_poses.len(), 18);
        motion(&mut scene, ms + 500., []);
        assert!(scene.coverage.live_dir.is_some());
        motion(&mut scene, ms + 2600., []);
        assert!(scene.coverage.live_dir.is_none());
        assert_eq!(
            scene.coverage.coverage(CalibrationMode::Accel18).covered,
            18
        );
    }

    #[test]
    fn arbitrary_gravity_poses_use_the_firmware_separation_not_fixed_slots() {
        let mut scene = Scene::default();
        scene.configure(r#"{"scene":"imu","calibrationGuide":{"mode":"accel18","active":true}}"#);
        let packet = |ms, raw| imu_packet(ms, Some(raw), Some([0.; 3]));
        motion(&mut scene, 0., [packet(0., [5.6; 3])]);
        motion(&mut scene, 600., []);
        assert_eq!(scene.coverage.covered_mask, 0);
        let corner = sensor_vector([1.; 3]).normalize_or_zero();
        assert!(sensor_vector(scene.coverage.captured_poses[0]).dot(corner) > 0.9999);
        let pose = |degrees: f32| {
            let (sin, cos) = degrees.to_radians().sin_cos();
            (corner.scale(cos) + sensor_vector([1., -1., 0.]).normalize_or_zero().scale(sin))
                .scale(9.81)
                .0
        };
        motion(&mut scene, 700., [packet(700., pose(25.))]);
        motion(&mut scene, 1300., []);
        assert!(matches!(
            scene.imu().unwrap().calibration_overlay,
            Some(ImuCalibrationOverlay::Accel18Poses {
                duplicate_pose: true,
                dwell_progress: 0.0,
                ..
            })
        ));
        assert_eq!(scene.coverage.captured_poses.len(), 1);
        motion(&mut scene, 1400., [packet(1400., pose(26.))]);
        motion(&mut scene, 1999., []);
        assert_eq!(scene.coverage.captured_poses.len(), 1);
        motion(&mut scene, 2000., []);
        assert_eq!(scene.coverage.coverage(CalibrationMode::Accel18).covered, 2);
    }

    #[test]
    fn idle_accel_follows_linear_hid_attitude_without_counting_or_carrying_dwell() {
        let mut scene = Scene::default();
        let mut config = json!({"scene":"imu","calibrationGuide":{"mode":"accel18"}});
        scene.configure(&config.to_string());
        let packet = |ms, roll| imu_packet(ms, Some([0.; 3]), Some([0., 0., roll]));
        motion(&mut scene, 0., [packet(0., 90.)]);
        motion(&mut scene, 1000., []);
        assert!(scene.coverage.live_dir.unwrap()[0] > 0.9999);
        assert!(scene.coverage.dwell.is_none());
        assert_eq!(scene.coverage.coverage(CalibrationMode::Accel18).covered, 0);

        config["calibrationGuide"]["active"] = json!(true);
        scene.configure(&config.to_string());
        motion(&mut scene, 1100., []);
        motion(&mut scene, 1400., []);
        assert_eq!(scene.coverage.dwell.unwrap().progress, 0.5);
        motion(&mut scene, 1700., []);
        let captured = scene.coverage.captured_poses.clone();
        assert_eq!(captured.len(), 1);

        config["calibrationGuide"]["active"] = json!(false);
        config["calibrationGuide"]["firmwareCompletedCount"] = json!(9);
        scene.configure(&config.to_string());
        motion(&mut scene, 1800., [packet(1800., -90.)]);
        motion(&mut scene, 2600., []);
        assert!(scene.coverage.live_dir.unwrap()[0] < -0.9999);
        assert!(scene.coverage.dwell.is_none());
        assert_eq!(scene.imu().unwrap().rotation_xyzw, xyzw([0., 0., -90.]));
        assert_eq!(scene.coverage.captured_poses, captured);
        assert_eq!(scene.coverage.coverage(CalibrationMode::Accel18).covered, 1);
    }

    #[test]
    fn stationary_overview_keeps_gravity_live_only_for_present_trackers() {
        let mut scene = Scene::default();
        scene.configure(r#"{"scene":"imu","calibrationGuide":{"mode":"accel18","active":true}}"#);
        let mut row = calibration_row();
        row.accel_mps2 = Some([0.; 3]);
        row.raw_rotation_deg = Some([0., 0., 90.]);
        assert!(scene.stage_motion(0., Some(&row)));
        assert!(scene.coverage.live_dir.unwrap()[0] > 0.9999);
        row.status = TrackerStatus::Busy;
        scene.stage_motion(600., Some(&row));
        assert_eq!(scene.coverage.captured_poses.len(), 1);
        row.raw_rotation_deg = Some([90., 0., 0.]);
        scene.stage_motion(3200., Some(&row));
        assert!(scene.coverage.live_dir.unwrap()[2] < -0.9999);
        assert_eq!(scene.imu().unwrap().rotation_xyzw, xyzw([90., 0., 0.]));
        scene.stage_motion(3800., Some(&row));
        assert_eq!(scene.coverage.captured_poses.len(), 2);
        row.status = TrackerStatus::Active(ActiveStatus::Sleeping);
        scene.stage_motion(3900., Some(&row));
        assert!(scene.coverage.live_dir.is_none());
        assert!(scene.coverage.dwell.is_none());
    }

    #[test]
    fn firmware_zero_blocks_local_holds_until_the_count_is_absent() {
        let mut scene = Scene::default();
        let mut config = json!({"scene":"imu","calibrationGuide":{"mode":"accel18","active":true,"firmwareCompletedCount":0}});
        scene.configure(&config.to_string());
        motion(&mut scene, 0., [imu_packet(0., Some([9.81, 0., 0.]), None)]);
        motion(&mut scene, 700., []);
        let mode = CalibrationMode::Accel18;
        assert_eq!(scene.coverage.coverage(mode).covered, 0);
        assert!(scene.coverage.captured_poses.is_empty());
        assert_eq!(scene.coverage.covered_mask, 0);

        config["calibrationGuide"]
            .as_object_mut()
            .unwrap()
            .remove("firmwareCompletedCount");
        scene.configure(&config.to_string());
        motion(&mut scene, 800., []);
        assert_eq!(scene.coverage.coverage(mode).covered, 0);
        motion(&mut scene, 1400., []);
        assert_eq!(scene.coverage.coverage(mode).covered, 1);

        config["calibrationGuide"]["firmwareCompletedCount"] = json!(0);
        scene.configure(&config.to_string());
        assert_eq!(scene.coverage.coverage(mode).covered, 0);
        assert!(scene.coverage.captured_poses.is_empty());
        assert_eq!(scene.coverage.covered_mask, 0);
    }

    #[test]
    fn firmware_zero_only_locates_poses_when_the_count_advances() {
        let mut scene = Scene::default();
        let mut config = json!({"scene":"imu","calibrationGuide":{"mode":"accel18","active":true,"firmwareCompletedCount":0}});
        scene.configure(&config.to_string());
        motion(&mut scene, 0., [imu_packet(0., Some([9.81, 0., 0.]), None)]);
        config["calibrationGuide"]["firmwareCompletedCount"] = json!(1);
        scene.configure(&config.to_string());
        assert_eq!(scene.coverage.captured_poses.len(), 1);
        motion(
            &mut scene,
            100.,
            [imu_packet(100., Some([0., 9.81, 0.]), None)],
        );
        config["calibrationGuide"]["firmwareCompletedCount"] = json!(18);
        config["calibrationGuide"]["active"] = json!(false);
        scene.configure(&config.to_string());
        assert_eq!(
            scene.coverage.coverage(CalibrationMode::Accel18).covered,
            18
        );
        assert_eq!(scene.coverage.captured_poses.len(), 2);
    }

    #[test]
    fn firmware_counts_locate_only_observed_poses_and_override_local_holds() {
        let mut scene = Scene::default();
        let mut config = json!({"scene":"imu","calibrationGuide":{"mode":"accel18","active":true}});
        scene.configure(&config.to_string());
        let pose = |t, dir: [f32; 3]| imu_packet(t, Some(dir.map(|v| v * 9.81)), None);
        for (ms, dir) in [(0., [1., 0., 0.]), (700., [0., 1., 0.])] {
            motion(&mut scene, ms, [pose(ms, dir)]);
            motion(&mut scene, ms + 600., []);
        }
        let mode = CalibrationMode::Accel18;
        assert_eq!(scene.coverage.coverage(mode).covered, 2);
        config["calibrationGuide"]["firmwareCompletedCount"] = json!(1);
        scene.configure(&config.to_string());
        assert_eq!(scene.coverage.coverage(mode).covered, 1);
        assert_eq!(scene.coverage.captured_poses.len(), 2);

        let dir = sensor_vector([0.2, 0., 1.]).normalize_or_zero();
        motion(&mut scene, 1400., [pose(1400., dir.0)]);
        motion(&mut scene, 2200., []);
        assert_eq!(scene.coverage.captured_poses.len(), 2);
        config["calibrationGuide"]["firmwareCompletedCount"] = json!(16);
        scene.configure(&config.to_string());
        assert_eq!(scene.coverage.coverage(mode).covered, 16);
        assert_eq!(scene.coverage.captured_poses.len(), 3);
        assert!(sensor_vector(scene.coverage.captured_poses[2]).dot(dir) > 0.9999);
        assert_ne!(scene.coverage.covered_mask & (1 << 4), 0);
        config["calibrationGuide"]["firmwareCompletedCount"] = json!(21);
        scene.configure(&config.to_string());
        assert_eq!(scene.coverage.coverage(mode).covered, 18);
        assert_eq!(scene.coverage.captured_poses.len(), 3);

        config["calibrationGuide"]["resetToken"] = json!(1);
        scene.configure(&config.to_string());
        config["resetCamera"] = json!(1);
        scene.configure(&config.to_string());
        assert_eq!(scene.coverage.coverage(mode).covered, 0);
        assert!(scene.coverage.captured_poses.is_empty());
        assert!(scene.coverage.dwell.is_none());
    }

    #[test]
    fn magnetic_guide_tracks_all_patches_and_uses_gravity_only_without_a_field() {
        let mut tracker = CalibrationCoverageTracker::default();
        tracker.mag(true, None, None, None);
        assert_eq!(tracker.covered_mask, 0);
        tracker.mag(true, Some([2., 0., 0.]), Some([0., 0., 9.81]), None);
        assert_eq!(tracker.live_dir, Some([0., 0., 1.]));
        tracker.mag(true, None, None, Some(xyzw([0., 0., 90.])));
        assert!(tracker.live_dir.unwrap()[0] > 0.999);
        tracker = CalibrationCoverageTracker::default();
        for (i, dir) in MAG_DIRECTIONS.iter().enumerate() {
            let field = dir.map(|v| v * 45.);
            tracker.mag(true, Some(field), Some([0., 9.81, 0.]), None);
            assert_eq!(tracker.covered_mask.count_ones(), i as u32 + 1);
            assert_ne!(tracker.covered_mask & (1 << i), 0);
        }
        assert_eq!(tracker.covered_mask, u32::MAX);
    }

    #[test]
    fn mag_trail_samples_five_degree_steps_and_freezes_with_coverage() {
        let mut scene = Scene::default();
        let mut row = calibration_row();
        let mut config =
            json!({"scene":"imu","calibrationGuide":{"mode":"magSphere","active":false}});
        scene.configure(&config.to_string());
        row.mag_ut = Some([45., 0., 0.]);
        scene.stage_mag(Some(&row));
        assert_eq!(scene.coverage.live_dir, Some([1., 0., 0.]));
        assert!(scene.coverage.mag_trail.is_empty());
        assert_eq!(scene.coverage.covered_mask, 0);

        config["calibrationGuide"]["active"] = json!(true);
        scene.configure(&config.to_string());
        scene.stage_mag(Some(&row));
        assert_eq!(scene.coverage.mag_trail.len(), 1);
        for (angle, expected) in [(4.9_f32, 1), (5.1, 2)] {
            let (sin, cos) = angle.to_radians().sin_cos();
            row.mag_ut = Some([45. * cos, 45. * sin, 0.]);
            scene.stage_mag(Some(&row));
            assert_eq!(scene.coverage.mag_trail.len(), expected);
        }
        for i in 0..=MAX_MAG_TRAIL {
            row.mag_ut = Some(ACCEL_DIRECTIONS[i % 6].map(|v| v * 45.));
            scene.stage_mag(Some(&row));
        }
        let trail = scene.coverage.mag_trail.clone();
        assert_eq!(trail.len(), MAX_MAG_TRAIL);
        assert_eq!(trail[0], ACCEL_DIRECTIONS[1]);
        let mask = scene.coverage.covered_mask;
        assert_ne!(mask, 0);
        config["calibrationGuide"]["active"] = json!(false);
        scene.configure(&config.to_string());
        row.mag_ut = Some([36., 0., 27.]);
        scene.stage_mag(Some(&row));
        assert!((scene.coverage.live_dir.unwrap()[0] - 0.8).abs() < 1e-6);
        assert_eq!(scene.coverage.mag_trail, trail);
        assert_eq!(scene.coverage.covered_mask, mask);
        config["calibrationGuide"]["resetToken"] = json!(1);
        scene.configure(&config.to_string());
        assert!(scene.coverage.mag_trail.is_empty());
        assert_eq!(scene.coverage.covered_mask, 0);
    }

    #[test]
    fn gyro_guide_integrates_signed_local_turns_across_quaternion_twins() {
        let mut scene = Scene::default();
        let base = Rotation::<SensorSpace, WorldSpace>::from_euler_yxz(0.6, -1.2, 0.4);
        for (name, axis) in [
            ("x", Vector::<SensorSpace>::X),
            ("y", Vector::Y),
            ("z", Vector::Z),
        ] {
            scene.configure(
                &json!({"scene":"imu","calibrationGuide":{
                    "mode":"gyroAxis", "axis":name, "targetTurns":2, "active":true
                }})
                .to_string(),
            );
            let run = scene.calibration_run.unwrap();
            assert_eq!(scene.coverage.turns(), 0.0);
            let packet = |n: i32, angle: f32| {
                let q = base * Rotation::from_axis_angle(axis, angle.to_radians());
                imu_packet(
                    n as f64 * 50.,
                    None,
                    Some(q.to_euler_yxz().map(f32::to_degrees)),
                )
            };
            motion(&mut scene, 0., [packet(-1, -90.), packet(0, 0.)]);
            for step in 1..=12 {
                let t = step * 2;
                let batch = [
                    packet(t - 1, (t - 1) as f32 * 30.),
                    packet(t, t as f32 * 30.),
                ];
                motion(&mut scene, t as f64 * 50., batch);
            }
            let summary = scene.coverage.coverage(run.mode);
            assert!((summary.turns - 2.).abs() < 1e-5);
            assert!((summary.rate_dps - 600.).abs() < 0.05);
            assert_eq!(summary.target_turns, 2.);
            motion(&mut scene, 1250., [packet(25, 630.)]);
            assert!((scene.coverage.turns() - 1.75).abs() < 1e-5);
            assert!((scene.coverage.rate_dps + 240.).abs() < 0.05);
            motion(&mut scene, 1550., []);
            assert_eq!(scene.coverage.rate_dps, 0.);
            motion(&mut scene, 1600., [packet(32, 30.)]);
            assert!((scene.coverage.turns() - 1.75).abs() < 1e-5);
        }
        scene.configure(
            r#"{"scene":"imu","calibrationGuide":{"mode":"gyroAxis","axis":"z","active":true,"resetToken":1}}"#,
        );
        assert_eq!(scene.coverage.turns(), 0.);
        assert!(scene.coverage.spin_axis.is_none());
    }

    #[test]
    fn gyro_locks_a_cross_mounted_board_and_skips_bundled_timestamps_and_gaps() {
        let mut scene = Scene::default();
        let mut config =
            json!({"scene":"imu","calibrationGuide":{"mode":"gyroAxis","axis":"x","active":false}});
        scene.configure(&config.to_string());
        let packet = |ms, roll| imu_packet(ms, None, Some([0., 0., roll]));
        motion(&mut scene, 0., [packet(0., 0.)]);
        motion(&mut scene, 100., [packet(100., 90.)]);
        assert_eq!(scene.imu().unwrap().rotation_xyzw, xyzw([0., 0., 90.]));
        assert!(scene.coverage.spin_axis.is_none());
        assert_eq!(scene.coverage.turns(), 0.);

        config["calibrationGuide"]["active"] = json!(true);
        scene.configure(&config.to_string());
        motion(&mut scene, 200., [packet(200., 0.)]);
        motion(&mut scene, 300., [packet(300., 0.5)]);
        assert!(scene.coverage.spin_axis.is_none());
        motion(&mut scene, 400., [packet(400., 90.5), packet(400., 160.)]);
        motion(&mut scene, 500., [packet(500., 180.5)]);
        let axis = scene.coverage.spin_axis.unwrap();
        assert!(axis[2] > 0.9999);
        assert!((scene.coverage.turns() - 0.5).abs() < 1e-5);
        assert!((scene.coverage.rate_dps - 519.75).abs() < 0.01);
        motion(&mut scene, 751., [packet(500., 270.)]);
        assert!(scene.coverage.previous_rotation.is_none());
        assert_eq!(scene.coverage.rate_dps, 0.);
        assert_eq!(scene.coverage.spin_axis, Some(axis));
        motion(&mut scene, 800., [packet(800., 10.)]);
        motion(&mut scene, 900., [packet(900., -80.)]);
        assert!((scene.coverage.turns() - 0.25).abs() < 1e-5);
        assert!(scene.coverage.rate_dps < -300.);
        motion(&mut scene, 1000., [packet(1000., -80.05)]);
        assert_eq!(scene.coverage.rate_dps, 0.);
        motion(&mut scene, 1100., [packet(1100., 10.)]);
        let turns = scene.coverage.turns();
        assert!(scene.coverage.rate_dps > 300.);

        config["calibrationGuide"]["active"] = json!(false);
        scene.configure(&config.to_string());
        assert_eq!(scene.coverage.rate_dps, 0.);
        motion(&mut scene, 1200., [packet(1200., 100.)]);
        assert_eq!(scene.coverage.turns(), turns);
        assert!(scene.coverage.spin_axis.unwrap()[2] > 0.9999);
        config["calibrationGuide"]["axis"] = json!("y");
        scene.configure(&config.to_string());
        assert!(scene.coverage.spin_axis.is_none());
        assert_eq!(scene.coverage.turns(), 0.);
    }

    #[test]
    fn gyro_axis_refines_aligned_steps_without_following_a_transverse_wobble() {
        let mut scene = Scene::default();
        scene.configure(r#"{"scene":"imu","calibrationGuide":{"mode":"gyroAxis","active":true}}"#);
        let mut rotation = Rotation::<SensorSpace, WorldSpace>::IDENTITY;
        motion(&mut scene, 0., [imu_packet(0., None, Some([0.; 3]))]);
        let mut step = |scene: &mut Scene, ms, axis, angle| {
            rotation = rotation * Rotation::from_axis_angle(axis, angle);
            let raw = rotation.to_euler_yxz().map(f32::to_degrees);
            motion(scene, ms, [imu_packet(ms, None, Some(raw))]);
            scene.coverage.spin_axis.unwrap()
        };
        step(&mut scene, 50., Vector::Z, 0.5);
        let tilted = sensor_vector([0.6, 0., 0.8]);
        let axis = step(&mut scene, 100., tilted, -0.5);
        assert!((0.04..0.06).contains(&axis[0]) && axis[2] > 0.99);
        let turns = scene.coverage.turns();
        assert!(turns < 0.02);
        assert_eq!(step(&mut scene, 150., Vector::Y, 0.5), axis);
        assert!((scene.coverage.turns() - turns).abs() < 1e-5);
    }

    fn guide_event(scene: &mut Scene) -> serde_json::Value {
        let target = preview_target_spec(320., 320., 1.).unwrap();
        scene.refresh(Instant::now(), target);
        scene.frame_event(target).unwrap()["calibrationCoverage"].take()
    }

    #[test]
    fn keyed_mag_guide_emits_zero_before_live_coverage_for_each_new_session() {
        let mut scene = Scene::default();
        let mut row = calibration_row();
        row.mag_ut = Some([45., 0., 0.]);
        for key in ["mag-start", "mag-switch"] {
            let config = json!({"scene":"imu","calibrationGuide":{
                "sessionKey":key,"mode":"magSphere","active":true
            }});
            scene.configure(&config.to_string());
            scene.stage_mag(Some(&row));
            assert_eq!(guide_event(&mut scene)["covered"], 0);
            let mut resumed = Scene::default();
            resumed.configure(&config.to_string());
            assert_eq!(guide_event(&mut resumed)["covered"], 1);
        }
    }

    #[test]
    fn keyed_mag_guide_restores_patches_and_trail_until_reset() {
        let mut config = json!({"scene":"imu","calibrationGuide":{
            "sessionKey":"mag-remount","mode":"magSphere","active":true
        }});
        let mut row = calibration_row();
        let mut scene = Scene::default();
        scene.configure(&config.to_string());
        for dir in MAG_DIRECTIONS.iter().take(17) {
            row.mag_ut = Some(dir.map(|v| v * 45.0));
            scene.stage_mag(Some(&row));
        }
        let mut fresh = Scene::default();
        fresh.configure(&config.to_string());
        fresh.stage_mag(Some(&row));
        let event = guide_event(&mut fresh);
        assert_eq!(event["covered"], 17);
        assert_eq!(event["total"], 32);
        assert_eq!(fresh.coverage.mag_trail, scene.coverage.mag_trail);
        assert_eq!(fresh.coverage.covered_mask, (1 << 17) - 1);

        config["calibrationGuide"]["sessionKey"] = json!("mag-other");
        fresh.configure(&config.to_string());
        assert_eq!(guide_event(&mut fresh)["covered"], 0);
        config["calibrationGuide"]["sessionKey"] = json!("mag-remount");
        fresh.configure(&config.to_string());
        assert_eq!(guide_event(&mut fresh)["covered"], 17);
        config["calibrationGuide"]["resetToken"] = json!(1);
        fresh.configure(&config.to_string());
        assert!(fresh.coverage.mag_trail.is_empty());
        fresh.stage_mag(Some(&row));
        assert_eq!(guide_event(&mut fresh)["covered"], 0);
        assert_eq!(fresh.coverage.covered_mask.count_ones(), 1);
        config["calibrationGuide"]["resetToken"] = json!(0);
        fresh.configure(&config.to_string());
        assert_eq!(fresh.coverage.covered_mask, 0);
    }

    #[test]
    fn keyed_gyro_guide_reanchors_without_replaying_retained_turns() {
        let mut config = json!({"scene":"imu","calibrationGuide":{
            "sessionKey":"gyro-remount","mode":"gyroAxis","axis":"z","targetTurns":9,"active":true
        }});
        let mut scene = Scene::default();
        scene.configure(&config.to_string());
        let packet = |step: i32| {
            imu_packet(
                f64::from(step) * 10.,
                None,
                Some([0., 0., (step % 4) as f32 * 90.]),
            )
        };
        for step in 0..=24 {
            motion(&mut scene, f64::from(step) * 10., [packet(step)]);
        }
        assert!((scene.coverage.turns() - 6.).abs() < 1e-5);
        config["calibrationGuide"]
            .as_object_mut()
            .unwrap()
            .remove("targetTurns");
        let mut fresh = Scene::default();
        fresh.configure(&config.to_string());
        motion(&mut fresh, 250., (1..=25).map(packet));
        let event = guide_event(&mut fresh);
        assert!((event["turns"].as_f64().unwrap() - 6.).abs() < 1e-5);
        assert_eq!(event["targetTurns"], 9.);
        motion(&mut fresh, 260., [imu_packet(260., None, Some([0.; 3]))]);
        assert!((fresh.coverage.turns() - 5.75).abs() < 1e-5);

        config["calibrationGuide"]["axis"] = json!("x");
        fresh.configure(&config.to_string());
        assert_eq!(fresh.coverage.turns(), 0.);
        config["calibrationGuide"]["axis"] = json!("z");
        config["calibrationGuide"]["resetToken"] = json!(1);
        let mut reset = Scene::default();
        reset.configure(&config.to_string());
        motion(&mut reset, 260., (1..=26).map(packet));
        assert_eq!(guide_event(&mut reset)["turns"], 0.);
        assert_eq!(reset.coverage.turns(), 0.);
        assert!(reset.coverage.spin_axis.is_none());
    }

    #[test]
    fn keyed_accel_guide_does_not_grant_local_poses_when_firmware_zero_is_omitted() {
        let mut config = json!({"scene":"imu","calibrationGuide":{
            "sessionKey":"accel-zero","mode":"accel18","active":true,"firmwareCompletedCount":0
        }});
        let mut scene = Scene::default();
        scene.configure(&config.to_string());
        config["calibrationGuide"]
            .as_object_mut()
            .unwrap()
            .remove("firmwareCompletedCount");
        let mut fresh = Scene::default();
        fresh.configure(&config.to_string());
        motion(&mut fresh, 0., [imu_packet(0., Some([9.81, 0., 0.]), None)]);
        motion(&mut fresh, 700., []);
        assert_eq!(guide_event(&mut fresh)["covered"], 0);
        assert!(fresh.coverage.captured_poses.is_empty());
    }

    #[test]
    fn keyed_accel_zero_clears_poses_and_restarts_the_firmware_count() {
        let mut config = json!({"scene":"imu","calibrationGuide":{
            "sessionKey":"accel-restart","mode":"accel18","active":true,"firmwareCompletedCount":0
        }});
        let mut scene = Scene::default();
        scene.configure(&config.to_string());
        motion(&mut scene, 0., [imu_packet(0., Some([9.81, 0., 0.]), None)]);
        config["calibrationGuide"]["firmwareCompletedCount"] = json!(1);
        scene.configure(&config.to_string());
        assert_ne!(scene.coverage.covered_mask, 0);
        config["calibrationGuide"]["firmwareCompletedCount"] = json!(null);
        scene.configure(&config.to_string());
        assert_eq!(scene.coverage.firmware_completed_count, Some(1));
        assert_eq!(scene.coverage.captured_poses.len(), 1);

        config["calibrationGuide"]["firmwareCompletedCount"] = json!(0);
        scene.configure(&config.to_string());
        assert_eq!(scene.coverage.firmware_completed_count, Some(0));
        assert_eq!(scene.coverage.covered_mask, 0);
        assert!(scene.coverage.captured_poses.is_empty());
        motion(
            &mut scene,
            100.,
            [imu_packet(100., Some([0., 9.81, 0.]), None)],
        );
        config["calibrationGuide"]["firmwareCompletedCount"] = json!(1);
        scene.configure(&config.to_string());
        let mut fresh = Scene::default();
        fresh.configure(&config.to_string());
        assert_eq!(guide_event(&mut fresh)["covered"], 1);
        assert_eq!(fresh.coverage.captured_poses.len(), 1);
        assert!(fresh.coverage.captured_poses[0][1] > 0.9999);
    }

    #[test]
    fn keyed_accel_final_count_only_locates_a_pose_in_the_observing_scene() {
        for remount in ["none", "inactive", "active"] {
            let mut config = json!({"scene":"imu","calibrationGuide":{
                "sessionKey":format!("accel-final-{remount}"),"mode":"accel18",
                "active":true,"firmwareCompletedCount":17
            }});
            let mut scene = Scene::default();
            scene.configure(&config.to_string());
            guide_event(&mut scene);
            motion(&mut scene, 0., [imu_packet(0., Some([9.81, 0., 0.]), None)]);
            if remount != "none" {
                scene = Scene::default();
                if remount == "active" {
                    scene.configure(&config.to_string());
                    motion(&mut scene, 100., []);
                }
            }
            config["calibrationGuide"]["active"] = json!(false);
            config["calibrationGuide"]["firmwareCompletedCount"] = json!(18);
            scene.configure(&config.to_string());
            assert_eq!(guide_event(&mut scene)["covered"], 18);
            assert_eq!(
                scene.coverage.captured_poses.len(),
                usize::from(remount == "none")
            );
            assert_eq!(scene.coverage.covered_mask != 0, remount == "none");
        }
    }

    #[test]
    fn retiring_scene_cannot_overwrite_progress_or_reset_the_new_owner() {
        let mut config = json!({"scene":"imu","calibrationGuide":{
            "sessionKey":"mag-overlap","mode":"magSphere","active":true
        }});
        let mut old = Scene::default();
        let mut current = Scene::default();
        let mut row = calibration_row();
        old.configure(&config.to_string());
        current.configure(&config.to_string());
        row.mag_ut = Some(MAG_DIRECTIONS[0].map(|v| v * 45.));
        current.stage_mag(Some(&row));
        row.mag_ut = Some(MAG_DIRECTIONS[1].map(|v| v * 45.));
        old.stage_mag(Some(&row));
        let mut resumed = Scene::default();
        resumed.configure(&config.to_string());
        assert_eq!(resumed.coverage.mag_trail, current.coverage.mag_trail);

        config["calibrationGuide"]["resetToken"] = json!(1);
        resumed.configure(&config.to_string());
        resumed.stage_mag(Some(&row));
        old.configure(&config.to_string());
        config["calibrationGuide"]["resetToken"] = json!(0);
        old.configure(&config.to_string());
        config["calibrationGuide"]["resetToken"] = json!(1);
        let mut fresh = Scene::default();
        fresh.configure(&config.to_string());
        assert_eq!(guide_event(&mut fresh)["covered"], 1);
        assert_eq!(fresh.coverage.mag_trail, resumed.coverage.mag_trail);
    }

    #[test]
    fn keyed_accel_guide_keeps_held_direction_and_firmware_baseline() {
        let mut config = json!({"scene":"imu","calibrationGuide":{
            "sessionKey":"accel-remount","mode":"accel18","active":true
        }});
        let mut scene = Scene::default();
        scene.configure(&config.to_string());
        let pose = |ms, dir| imu_packet(ms, Some(dir), None);
        let x = [9.81, 0., 0.];
        let y = [0., 9.81, 0.];
        motion(&mut scene, 0., [pose(0., x)]);
        motion(&mut scene, 600., []);
        motion(&mut scene, 700., [pose(700., y)]);
        motion(&mut scene, 1000., [pose(1000., y)]);
        let mut fresh = Scene::default();
        fresh.configure(&config.to_string());
        assert_eq!(fresh.coverage.dwell.unwrap().progress, 0.5);
        motion(&mut fresh, 1300., [pose(600., x), pose(1300., y)]);
        assert_eq!(guide_event(&mut fresh)["covered"], 2);
        assert!(fresh.coverage.captured_poses[0][0] > 0.9999);
        assert!(fresh.coverage.captured_poses[1][1] > 0.9999);

        config["calibrationGuide"]["firmwareCompletedCount"] = json!(7);
        fresh.configure(&config.to_string());
        let mut resumed = Scene::default();
        resumed.configure(&config.to_string());
        assert_eq!(guide_event(&mut resumed)["covered"], 7);
        assert_eq!(resumed.coverage.captured_poses.len(), 2);
        config["calibrationGuide"]["resetToken"] = json!(1);
        resumed.configure(&config.to_string());
        assert_eq!(guide_event(&mut resumed)["covered"], 0);
        let mut reset = Scene::default();
        reset.configure(&config.to_string());
        assert_eq!(guide_event(&mut reset)["covered"], 0);
        assert!(reset.coverage.captured_poses.is_empty());
        assert!(reset.coverage.dwell.is_none());
    }

    #[test]
    fn activation_and_reset_emit_immediately_and_cached_frames_release_due_events() {
        let mut scene = Scene::default();
        let target = preview_target_spec(320., 320., 1.).unwrap();
        let mut config =
            json!({"scene":"imu","calibrationGuide":{"mode":"magSphere","active":false}});
        scene.configure(&config.to_string());
        scene.refresh(Instant::now(), target);
        let covered = |scene: &mut Scene| {
            scene.frame_event(target).unwrap()["calibrationCoverage"]["covered"]
                .as_u64()
                .unwrap()
        };
        assert_eq!(covered(&mut scene), 0);
        config["calibrationGuide"]["active"] = json!(true);
        scene.configure(&config.to_string());
        assert_eq!(covered(&mut scene), 0);
        let last = Instant::now() - COVERAGE_INTERVAL;
        scene.last_tick = Some(last);
        scene.coverage.last_event.as_mut().unwrap().0 = last;
        scene
            .coverage
            .mag(scene.active, Some([45., 0., 0.]), None, None);
        assert_eq!(covered(&mut scene), 1);
        config["calibrationGuide"]["resetToken"] = json!(1);
        scene.configure(&config.to_string());
        assert_eq!(covered(&mut scene), 0);
        assert!(scene.frame_event(target).is_none());
    }

    #[test]
    fn coverage_events_coalesce_counts_without_inventing_poses_and_reset_with_the_run() {
        let mut scene = Scene::default();
        let target = preview_target_spec(320., 320., 1.).unwrap();
        let now = Instant::now();
        let mut config = json!({"scene":"imu", "trackerKey":"1:1", "calibrationGuide":{"mode":"accel18","active":true}});
        scene.configure(&config.to_string());
        assert_eq!(scene.cadence(), Some(CALIBRATION_INTERVAL));
        assert!(scene.refresh(now, target));
        assert_eq!(
            scene.frame_event(target).unwrap(),
            json!({
                "pick":null, "status":null, "calibrationCoverage":{
                    "mode":"accel18","covered":0,"total":18,"turns":0.,"targetTurns":0.,"rateDps":0.
                }
            })
        );
        let now = scene.coverage.last_event.unwrap().0;
        config["calibrationGuide"]["firmwareCompletedCount"] = json!(5);
        scene.configure(&config.to_string());
        scene.refresh(now + Duration::from_millis(99), target);
        assert!(scene.frame_event(target).is_none());
        assert!(scene.refresh(now + COVERAGE_INTERVAL, target));
        assert_eq!(
            scene.frame_event(target).unwrap()["calibrationCoverage"]["covered"],
            5
        );
        assert_eq!(scene.coverage.covered_mask, 0);
        assert!(!scene.refresh(now + COVERAGE_INTERVAL * 2, target));
        assert!(scene.frame_event(target).is_none());
        config["calibrationGuide"] = json!({"mode":"magSphere","active":true});
        scene.configure(&config.to_string());
        scene
            .coverage
            .mag(scene.active, Some([40., 0., 0.]), None, None);
        scene.refresh(now + COVERAGE_INTERVAL * 2, target);
        assert_eq!(
            scene.frame_event(target).unwrap()["calibrationCoverage"]["covered"],
            0
        );
        assert!(scene.refresh(now + COVERAGE_INTERVAL * 3, target));
        let mag = &scene.frame_event(target).unwrap()["calibrationCoverage"];
        assert_eq!(mag["mode"], "magSphere");
        assert_eq!(mag["covered"], 1);
        assert_eq!(mag["total"], 32);
        config["resetCamera"] = json!(1);
        scene.configure(&config.to_string());
        assert_ne!(scene.coverage.covered_mask, 0);
        config["trackerKey"] = json!("1:2");
        scene.configure(&config.to_string());
        assert_eq!(scene.coverage.covered_mask, 0);
        scene.configure(r#"{"scene":"imu"}"#);
        assert!(scene.imu().unwrap().calibration_overlay.is_none());
        assert_eq!(scene.camera(), &OrbitCamera::new_imu());
        assert_eq!(scene.cadence(), Some(FRAME_INTERVAL));
    }

    #[test]
    fn software_guide_keeps_the_cage_in_frame_and_draws_the_live_field() {
        let mut scene = Scene::default();
        scene.configure(r#"{"scene":"imu","calibrationGuide":{"mode":"magSphere","active":true}}"#);
        scene
            .coverage
            .mag(scene.active, Some([40., 0., 0.]), None, None);
        let target = preview_target_spec(320., 320., 1.).unwrap();
        let frame = scene.draw_software(target);
        let rows = frame.pixels.as_chunks::<4>().0.as_chunks::<320>().0;
        let cyan = [srgb(0.2).round() as u8, srgb(0.9).round() as u8, 255, 255];
        assert!(rows.iter().flatten().filter(|&&p| p == cyan).count() > 40);
        assert!(rows.iter().all(|r| r[0][3] == 0 && r[319][3] == 0));
        assert!(rows[0].iter().chain(&rows[319]).all(|p| p[3] == 0));
    }

    #[test]
    fn software_imu_cases_show_the_cyan_light_below_center() {
        let mut scene = Scene::default();
        let target = preview_target_spec(256.0, 256.0, 1.0).unwrap();
        for (name, model) in [
            ("Wifi", ImuModelKind::Wifi),
            ("Generic", ImuModelKind::Generic),
            ("Hid", ImuModelKind::Hid),
        ] {
            scene.configure(&format!(r#"{{"scene":"imu","imuModel":"{name}"}}"#));
            assert_eq!(scene.imu().unwrap().model_kind, model);
            let frame = scene.draw_software(target);
            let cyan = |&[r, g, b, a]: &[u8; 4]| a == 255 && r < 100 && g > 150 && b > 180;
            let (top, bottom) = frame.pixels.as_chunks::<4>().0.split_at(256 * 128);
            assert!(bottom.iter().any(cyan), "{name}");
            assert!(!top.iter().any(cyan), "{name}");
        }
    }

    #[test]
    fn software_draws_both_styles_and_clears_sensor_vectors_when_switching_tracker() {
        let mut scene = Scene::default();
        let target = preview_target_spec(192.0, 192.0, 1.0).unwrap();
        assert!(scene.imu().is_none());
        let mesh = scene.draw_software(target);
        assert!(mesh.pixels.as_chunks::<4>().0.iter().any(|p| p[3] == 255));
        scene.configure(r#"{"styleMode":"lines"}"#);
        assert_ne!(mesh.pixels, scene.draw_software(target).pixels);
        scene.configure(r#"{"scene":"imu","trackerKey":"1:1","imuModel":"Wifi"}"#);
        let wifi = scene.draw_software(target);
        let sample = ImuSample {
            rotation_xyzw: [0.0, 0.0, 0.0, 1.0],
            accel_mps2: [9.8, 0.0, 0.0],
            mag_ut: Some([0.0, 45.0, 0.0]),
        };
        assert!(scene.stage_imu(sample));
        assert!(!scene.stage_imu(sample));
        assert_ne!(wifi.pixels, scene.draw_software(target).pixels);
        scene.configure(r#"{"scene":"imu","trackerKey":"1:2","imuModel":"Hid"}"#);
        let imu = scene.imu().unwrap();
        assert!(!imu.show_accel && !imu.show_mag);
        assert_eq!(imu.model_kind, ImuModelKind::Hid);
        assert_ne!(wifi.pixels, scene.draw_software(target).pixels);
        scene.configure(r#"{"scene":"imu","trackerKey":"1:2","imuModel":"auto"}"#);
        assert_eq!(scene.imu().unwrap().model_kind, ImuModelKind::Generic);
    }
}
