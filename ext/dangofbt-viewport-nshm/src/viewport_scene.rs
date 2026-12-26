use std::cell::RefCell;
use std::sync::LazyLock;
use std::time::{Duration, Instant};

use dangofbt_domain::{
    ArmReachError, BONE_COUNT, BindingOffset, Bone, BoneRegion, BoneSide, BoneSpace, BoneState,
    FootOutputAnchor, GAME_OFFSET_BONES, GamePose, GameProportions, GameSupport, Metres, Point,
    Rotation, SensorSpace, SkeletonProportions, TrackerKey, Vector, WorldSpace, game_pose,
};
use dangofbt_host::{EngineHandle, TelemetrySample, TelemetryTopic};
use dangofbt_state::TrackerSummary;
use dangofbt_viewport::camera::OrbitCamera;
use dangofbt_viewport::frame::{RgbaFrame, ViewportTargetSpec, render_skeleton_preview_rgba_into};
use dangofbt_viewport::imu_scene::{
    ImuTelemetryView, build_imu_grid_into, build_imu_lines_into, imu_view_projection_matrix,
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
use dangofbt_native_core::wire_core::{WireBone, game_points_cm};

mod picking;

const FRAME_INTERVAL: Duration = Duration::from_millis(25);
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
    paused: bool,
    throttled: bool,
    width: f32,
    height: f32,
    reset_camera: u64,
    camera: CameraInput,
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

fn default_game_percent() -> u8 {
    100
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
        let proportions = if self.proportions_enabled {
            GameProportions {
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
            GameProportions::default()
        };
        game_pose(&pose.bones, inputs.wrists, inputs.support, proportions)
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
    scratch: RefCell<FrameScratch>,
}

impl Default for Scene {
    fn default() -> Self {
        Self {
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
            scratch: RefCell::default(),
        }
    }
}

impl Scene {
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
                OrbitCamera::new_imu()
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
            Some(FRAME_INTERVAL)
        }
    }

    pub(super) fn prepare_draw(&mut self, now: Instant, target: ViewportTargetSpec) {
        // A hidden surface can deliver the watcher's wake long after its sample.
        if !self.dirty
            && let Some(last) = self.last_tick
            && now.duration_since(last) < FRAME_INTERVAL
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
                                        || point.ankle_height_cm != 0.0
                                        || point.ankle_shift_cm != 0.0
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
            let selected = GAME_OFFSET_BONES
                .iter()
                .position(|&bone| !self.replay && bone == point.bone.0);
            (0..GAME_OFFSET_BONES.len())
                .filter(move |&i| !point.detail && Some(i) != selected && self.draft.is_some())
                .chain(selected)
                .map(move |i| {
                    let bone = GAME_OFFSET_BONES[i];
                    let state = &pose.bones[bone.index()];
                    let game_state = self.draft.as_ref().map_or(state, |draft| &draft.points[i]);
                    let marker = GameMarker {
                        original: point.anchor_position(bone, state).0,
                        draft: point.position(i, game_state),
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

    pub(crate) fn imu(&self) -> Option<ImuTelemetryView> {
        if !self.is_imu {
            return None;
        }
        let sample = self.imu_sample;
        Some(ImuTelemetryView {
            rotation_xyzw: sample.map_or([0.0, 0.0, 0.0, 1.0], |s| s.rotation_xyzw),
            accel_mps2: sample.map_or([0.0; 3], |s| s.accel_mps2),
            mag_ut: sample.and_then(|s| s.mag_ut).unwrap_or([0.0; 3]),
            model_kind: self.imu_model_override.unwrap_or(self.detected_imu_model),
            show_accel: sample.is_some(),
            show_mag: sample.and_then(|s| s.mag_ut).is_some(),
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
        if let Some(sample) = row.and_then(overview_imu) {
            changed |= self.stage_imu(sample);
            return changed;
        }
        self.imu_batch.clear();
        engine.read_telemetry_ring(
            &TelemetryTopic::TrackerImu(key),
            &mut self.imu_cursor,
            &mut self.imu_batch,
        );
        if let Some(sample) = self.imu_batch.iter().rev().find_map(ring_imu) {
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
        if self.imu_grid.is_empty() {
            build_imu_grid_into(&mut self.imu_grid);
        }
        build_imu_lines_into(telemetry, &mut self.imu_lines);
        let mut raster = Raster::clear(target, frame, &mut self.depth);
        raster.lines(&projection, &self.imu_grid);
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
        let lead = sample(550);
        let split = sample(1100);
        let follow = sample(1650);
        let end = sample(2200);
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
        assert!(sample(2550).visually_matches(&end));
        assert!(sample(2600).visually_matches(&start));
        assert!(sample(3150).visually_matches(&lead));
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
        assert!(scene.pose().visually_matches(&motion.sample(0.0)));
        scene.refresh(at(1900), target);
        let midway = *scene.pose();
        assert!(midway.visually_matches(&motion.sample(0.25)));
        scene.refresh(at(2600), target);
        assert!(scene.pose().visually_matches(&peak));
        scene.refresh(at(3000), target);
        assert!(scene.pose().visually_matches(&peak));
        scene.refresh(at(3700), target);
        assert!(scene.pose().visually_matches(&midway));
        scene.configure(still);
        assert_eq!(scene.cadence(), None);
        scene.refresh(at(3900), target);
        assert!(scene.pose().visually_matches(&midway));
        assert!(!scene.refresh(at(50_000), target));
        scene.configure(play);
        scene.refresh(at(60_000), target);
        assert!(scene.pose().visually_matches(&midway));
        scene.refresh(at(60_900), target);
        assert!(scene.pose().visually_matches(&motion.sample(0.0)));
        scene.refresh(at(61_800), target);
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
