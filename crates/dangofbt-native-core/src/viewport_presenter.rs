//! Viewport state shared by the platform presenters, with no NSH or QuickJS dependency.

use std::sync::{Arc, Mutex, Weak};
use std::time::{Duration, Instant};

use dangofbt_domain::{BONE_COUNT, Bone, GameSupport, Point, PoseFrame, WorldSpace};
use dangofbt_host::EngineHandle;
use dangofbt_state::TrackerSummary;
use dangofbt_viewport::camera::{GuideView, OrbitCamera};
pub use dangofbt_viewport::frame::{ViewportMemoryBudget, ViewportRenderPath, ViewportTargetSpec};
use dangofbt_viewport::guide::{GuideFrame, GuideMotion};
use dangofbt_viewport::{CameraPreset, SkeletonStyle, StagedSkeletonPose, TrackerMount};

const POSE_INTERVAL: Duration = Duration::from_millis(25);

/// Minimum physical pixel extent for either dimension of a native preview target.
pub const MIN_PREVIEW_PX: f32 = 64.0;
/// Maximum physical pixel extent for either dimension of a native preview target.
pub const MAX_PREVIEW_EDGE_PX: f32 = 2048.0;
/// Maximum physical pixel area for a native preview target (~1536 × 1024).
pub const MAX_PREVIEW_AREA_PX: f32 = 1_572_864.0;

/// Computes physical framebuffer dimensions within edge and pixel-area budgets.
#[must_use]
pub fn preview_target_spec(width: f32, height: f32, dpi_scale: f32) -> Option<ViewportTargetSpec> {
    ViewportMemoryBudget::default().target_spec(width, height, dpi_scale)
}

/// Latest IMU sensor orientation, linear acceleration, and optional magnetometer reading
/// for the native 3D IMU preview widget.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ImuSample {
    pub rotation_xyzw: [f32; 4],
    pub accel_mps2: [f32; 3],
    pub mag_ut: Option<[f32; 3]>,
}

impl ImuSample {
    /// Returns `true` when `other` is visually indistinguishable from `self` on screen,
    /// avoiding redundant GPU/CPU repaints for sub-pixel sensor noise.
    #[must_use]
    pub fn visually_matches(self, other: Self) -> bool {
        let qdot = self.rotation_xyzw[0] * other.rotation_xyzw[0]
            + self.rotation_xyzw[1] * other.rotation_xyzw[1]
            + self.rotation_xyzw[2] * other.rotation_xyzw[2]
            + self.rotation_xyzw[3] * other.rotation_xyzw[3];
        if qdot.abs() < 0.999_999_5 {
            return false;
        }
        let da0 = self.accel_mps2[0] - other.accel_mps2[0];
        let da1 = self.accel_mps2[1] - other.accel_mps2[1];
        let da2 = self.accel_mps2[2] - other.accel_mps2[2];
        if da0 * da0 + da1 * da1 + da2 * da2 > 4e-4 {
            return false;
        }
        match (self.mag_ut, other.mag_ut) {
            (None, None) => true,
            (Some(a), Some(b)) => {
                let dm0 = a[0] - b[0];
                let dm1 = a[1] - b[1];
                let dm2 = a[2] - b[2];
                dm0 * dm0 + dm1 * dm1 + dm2 * dm2 <= 0.04
            }
            _ => false,
        }
    }
}

/// Identifies the surface epoch within one presenter; async work carries this value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Generation(u64);

impl Generation {
    /// Returns the raw monotonic surface generation counter.
    #[must_use]
    pub const fn raw(self) -> u64 {
        self.0
    }
}

/// Renderer choices that do not change the lifetime of the native surface.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct ViewportPreferences {
    pub skeleton_style: SkeletonStyle,
    pub camera_preset: CameraPreset,
}

impl Default for ViewportPreferences {
    fn default() -> Self {
        Self {
            skeleton_style: SkeletonStyle::RigidMesh,
            camera_preset: CameraPreset::DesktopSidebar,
        }
    }
}

#[derive(Debug)]
struct GuideRun {
    id: u64,
    motion: GuideMotion,
    start: Instant,
}

impl GuideRun {
    fn join(id: u64, motion: GuideMotion, now: Instant) -> Arc<Self> {
        // Surfaces may render their first frames on different ticks of the same replay.
        static RUNS: Mutex<Vec<Weak<GuideRun>>> = Mutex::new(Vec::new());
        let mut runs = RUNS.lock().unwrap_or_else(|err| err.into_inner());
        runs.retain(|run| run.strong_count() != 0);
        if let Some(run) = runs
            .iter()
            .filter_map(Weak::upgrade)
            .find(|run| run.id == id && run.motion == motion)
        {
            return run;
        }
        let run = Arc::new(Self {
            id,
            motion,
            start: now,
        });
        runs.push(Arc::downgrade(&run));
        run
    }
}

/// Owns presenter-local pose staging and fences obsolete surface work.
#[derive(Debug, Default)]
pub struct ViewportPresenter {
    preferences: ViewportPreferences,
    target: Option<ViewportTargetSpec>,
    generation: u64,
    last_refresh: Option<Instant>,
    staged: Option<StagedSkeletonPose>,
    guide: Option<GuideMotion>,
    guide_frame: Option<GuideFrame>,
    guide_view: GuideView,
    guide_run: Option<u64>,
    shared_run: Option<Arc<GuideRun>>,
    guide_playing: bool,
    guide_started: Option<Instant>,
    loop_elapsed: Option<Duration>,
}

impl ViewportPresenter {
    /// Creates a detached presenter with the given renderer choices.
    #[must_use]
    pub fn new(preferences: ViewportPreferences) -> Self {
        Self {
            preferences,
            ..Self::default()
        }
    }

    /// Returns the current renderer choices.
    #[must_use]
    pub const fn preferences(&self) -> ViewportPreferences {
        self.preferences
    }

    /// Updates renderer choices without invalidating the native surface.
    pub fn set_preferences(&mut self, preferences: ViewportPreferences) {
        self.preferences = preferences;
    }

    /// Selects or clears the animated calibration guide clip.
    pub fn set_guide_motion(&mut self, name: Option<&str>) -> bool {
        let motion = name.and_then(GuideMotion::parse);
        if motion == self.guide {
            return false;
        }
        self.guide = motion;
        self.guide_frame = None;
        self.staged = None;
        self.reset_guide_clock();
        true
    }

    /// Returns the active guide frame metadata for highlighting and procedural 3D cues.
    #[must_use]
    pub const fn guide_frame(&self) -> Option<GuideFrame> {
        self.guide_frame
    }

    /// Selects the framing angle for calibration guide clips (`"front"`, `"side"`, `"feet"`, or three-quarter).
    pub fn set_guide_view(&mut self, name: Option<&str>) -> bool {
        let view = match name {
            Some("front") => GuideView::Front,
            Some("side") => GuideView::Side,
            Some("feet") => GuideView::Feet,
            _ => GuideView::ThreeQuarter,
        };
        if self.guide_view == view {
            return false;
        }
        self.guide_view = view;
        self.guide.is_some()
    }

    /// Returns the orbit camera configured for the active calibration guide view.
    #[must_use]
    pub fn guide_camera(&self) -> OrbitCamera {
        OrbitCamera::new_guide_for_motion(self.guide_view, self.guide)
    }

    /// Joins sibling guide viewports onto one shared start timestamp when `id` is positive.
    pub fn set_guide_run(&mut self, id: Option<f64>) -> bool {
        let run = id.map(|id| id as u64).filter(|&id| id > 0);
        if self.guide_run == run {
            return false;
        }
        self.guide_run = run;
        if self.loop_elapsed.is_some() {
            self.staged = None;
        }
        self.reset_guide_clock();
        self.guide.is_some()
    }

    /// Enables or disables continuous looping for the active guide clip.
    pub fn set_guide_loop(&mut self, looping: bool) -> bool {
        if self.loop_elapsed.is_some() == looping {
            return false;
        }
        self.loop_elapsed = looping.then_some(Duration::ZERO);
        self.staged = None;
        self.reset_guide_clock();
        self.guide.is_some()
    }

    fn reset_guide_clock(&mut self) {
        self.shared_run = None;
        self.guide_started = None;
        self.last_refresh = None;
        if let Some(elapsed) = &mut self.loop_elapsed {
            *elapsed = Duration::ZERO;
        }
    }

    /// Starts or pauses guide clip playback.
    pub fn set_guide_playing(&mut self, playing: bool) -> bool {
        if self.guide_playing == playing {
            return false;
        }
        self.guide_playing = playing;
        if self.loop_elapsed.is_none() {
            self.reset_guide_clock();
        } else {
            // Resume from the displayed sample without counting the pause.
            self.last_refresh = None;
        }
        true
    }

    /// Returns whether a guide clip is active and currently playing.
    #[must_use]
    pub fn guide_playing(&self) -> Option<bool> {
        self.guide.map(|_| self.guide_playing)
    }

    /// Samples on the native presentation clock; no engine or tracker stream is needed.
    pub fn refresh_guide(&mut self, now: Instant) -> bool {
        let Some(motion) = self.guide else {
            return false;
        };
        if !self.guide_playing {
            let frozen = if self.loop_elapsed.is_some() {
                self.staged.is_some()
            } else {
                self.last_refresh.is_some()
            };
            if frozen {
                return false;
            }
        } else if self
            .last_refresh
            .is_some_and(|last| now.saturating_duration_since(last) < POSE_INTERVAL)
        {
            return false;
        }
        let last = self.last_refresh.replace(now);
        let frame = if !self.guide_playing {
            GuideFrame::keyframe(motion)
        } else if let Some(elapsed) = &mut self.loop_elapsed {
            let seconds = match self.guide_run {
                Some(id) => {
                    let start = self
                        .shared_run
                        .get_or_insert_with(|| GuideRun::join(id, motion, now))
                        .start;
                    now.saturating_duration_since(start).as_secs_f64()
                }
                None => {
                    if let Some(last) = last {
                        *elapsed += now.saturating_duration_since(last);
                    }
                    elapsed.as_secs_f64()
                }
            };
            GuideFrame::animated(motion, seconds)
        } else {
            let start = match self.guide_run {
                Some(id) => {
                    self.shared_run
                        .get_or_insert_with(|| GuideRun::join(id, motion, now))
                        .start
                }
                None => *self.guide_started.get_or_insert(now),
            };
            let duration = motion.loop_duration_secs().max(0.1) as f32;
            let phase = (now.saturating_duration_since(start).as_secs_f32() / duration).min(1.0);
            GuideFrame::at(motion, phase)
        };
        let next = motion.sample(frame.phase);
        let cue_changed = self.guide_frame != Some(frame);
        let pose_unchanged = self
            .staged
            .as_ref()
            .is_some_and(|pose| pose.visually_matches(&next));
        if pose_unchanged && !cue_changed {
            return false;
        }
        self.guide_frame = Some(frame);
        self.staged = Some(next);
        true
    }

    /// Returns whether a native surface is currently attached.
    #[must_use]
    pub const fn is_attached(&self) -> bool {
        self.target.is_some()
    }

    /// Attaches a new surface, even if its dimensions match the previous surface.
    pub fn attach_surface(&mut self, target: ViewportTargetSpec) -> Generation {
        self.target = Some(target);
        self.advance_generation()
    }

    /// Resizes the current surface. A late resize for an obsolete surface is ignored.
    pub fn resize_surface(
        &mut self,
        generation: Generation,
        target: ViewportTargetSpec,
    ) -> Option<Generation> {
        let current = self.target.as_ref()?;
        if generation.0 != self.generation {
            return None;
        }
        if *current == target {
            return Some(generation);
        }
        Some(self.attach_surface(target))
    }

    /// Detaches the identified surface; a stale destroy callback cannot detach its replacement.
    pub fn detach_surface(&mut self, generation: Generation) -> bool {
        if generation.0 != self.generation || self.target.is_none() {
            return false;
        }
        self.target = None;
        self.advance_generation();
        true
    }

    fn advance_generation(&mut self) -> Generation {
        self.generation += 1;
        Generation(self.generation)
    }

    /// Returns the drawable target only if this generation is still active.
    ///
    /// Check this before consuming a completed render or readback. Zero-sized targets do not draw.
    #[must_use]
    pub fn target(&self, generation: Generation) -> Option<&ViewportTargetSpec> {
        self.target.as_ref().filter(|target| {
            generation.0 == self.generation
                && target.width != 0
                && target.height != 0
                && target.scale_factor.is_finite()
                && target.scale_factor > 0.0
        })
    }

    /// Returns the latest staged pose only to the Rust renderer for a current, drawable surface.
    #[must_use]
    pub fn staged_pose(&self, generation: Generation) -> Option<&StagedSkeletonPose> {
        self.target(generation)?;
        self.staged.as_ref()
    }

    /// Returns the latest staged pose, including one seeded on mount before the first surface attach.
    #[must_use]
    pub const fn latest_staged_pose(&self) -> Option<&StagedSkeletonPose> {
        self.staged.as_ref()
    }

    /// Synchronously seeds the initial pose from the running host on mount so Frame 1 renders
    /// the live skeleton immediately without jumping from a default rest pose on Frame 2.
    pub fn seed_from_engine(&mut self, engine: &EngineHandle) -> bool {
        stage_live_pose(&mut self.staged, engine)
    }

    /// Synchronously seeds an initial pose without arming the 40 Hz refresh throttle.
    pub fn seed_pose(&mut self, pose: Option<&PoseFrame>) -> bool {
        stage_pose_if_visually_changed(&mut self.staged, pose, [None; BONE_COUNT])
    }

    /// Replaces the staged pose with a decoded replay frame, ignoring identical bone buffers.
    pub fn stage_replay(&mut self, next: Option<&StagedSkeletonPose>) -> bool {
        // Seek and replacement files can reuse a sequence number for a different pose.
        match (&self.staged, next) {
            (None, None) => return false,
            // Subpixel endpoint changes can cross the reach limit of a replayed limb.
            (Some(prev), Some(next)) if prev.bones == next.bones => return false,
            _ => {}
        }
        self.staged = next.copied();
        true
    }

    /// Stages directly from the running host, dropping the engine borrow before returning.
    ///
    /// Updates `sequence` without redrawing if neither bones nor tracker mounts changed visually.
    pub fn refresh_from_engine(
        &mut self,
        generation: Generation,
        now: Instant,
        engine: &EngineHandle,
    ) -> bool {
        self.refresh(generation, now, |staged| stage_live_pose(staged, engine))
    }

    /// Stages a live pose along with game wrist targets and foot/knee support weights.
    pub fn refresh_game_from_engine(
        &mut self,
        generation: Generation,
        now: Instant,
        engine: &EngineHandle,
        inputs: &mut GameInputs,
        adjust_legs: bool,
    ) -> bool {
        self.refresh(generation, now, |staged| {
            let mounts = tracker_mounts(&engine.overview_snapshot().trackers);
            engine.with_latest_pose_and_fallback(|pin| {
                let frame = pin.map(|(pose, meta)| {
                    (
                        pose,
                        GameInputs {
                            wrists: meta.game_wrists.map(|wrist| wrist.map(|w| w.position)),
                            support: meta.game_support,
                        },
                    )
                });
                stage_game_pose(staged, inputs, frame, mounts, adjust_legs)
            })
        })
    }

    /// Stages a frame from a caller-owned source using the same 40 Hz surface clock.
    pub fn refresh_pose(
        &mut self,
        generation: Generation,
        now: Instant,
        pose: Option<&PoseFrame>,
    ) -> bool {
        self.refresh(generation, now, |staged| stage_pose(staged, pose))
    }

    fn refresh(
        &mut self,
        generation: Generation,
        now: Instant,
        stage: impl FnOnce(&mut Option<StagedSkeletonPose>) -> bool,
    ) -> bool {
        if self.target(generation).is_none()
            || self
                .last_refresh
                .is_some_and(|last| now.saturating_duration_since(last) < POSE_INTERVAL)
        {
            return false;
        }
        self.last_refresh = Some(now);
        stage(&mut self.staged)
    }
}

fn stage_pose(staged: &mut Option<StagedSkeletonPose>, pose: Option<&PoseFrame>) -> bool {
    if staged.as_ref().map(|pose| pose.sequence) == pose.map(|pose| pose.sequence) {
        return false;
    }
    *staged = pose.map(StagedSkeletonPose::from_pose_frame);
    true
}

type Mounts = [Option<TrackerMount>; BONE_COUNT];

/// Side-channel game retargeting inputs paired with a staged skeleton pose.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct GameInputs {
    pub wrists: [Option<Point<WorldSpace>>; 2],
    pub support: [GameSupport; 2],
}

fn stage_game_pose(
    staged: &mut Option<StagedSkeletonPose>,
    inputs: &mut GameInputs,
    frame: Option<(&PoseFrame, GameInputs)>,
    mounts: Mounts,
    adjust_legs: bool,
) -> bool {
    let Some((pose, next)) = frame else {
        return stage_pose_if_visually_changed(staged, None, mounts);
    };
    // A subpixel change near full extension can cross the reach limit.
    let limb_changed = staged.as_ref().is_some_and(|prev| {
        if prev.sequence == pose.sequence {
            return false;
        }
        let changed = |bone: Bone| {
            let a = &prev.bones[bone.index()];
            let b = &pose.bones[bone.index()];
            a.head != b.head || a.tail != b.tail || a.rotation != b.rotation || a.length != b.length
        };
        (adjust_legs
            && [
                Bone::UpperChest,
                Bone::LowerChest,
                Bone::UpperWaist,
                Bone::LowerWaist,
                Bone::Hip,
                Bone::LeftUpperLeg,
                Bone::LeftLowerLeg,
                Bone::LeftFoot,
                Bone::RightUpperLeg,
                Bone::RightLowerLeg,
                Bone::RightFoot,
            ]
            .into_iter()
            .any(changed))
            || (next.wrists[0].is_some()
                && [Bone::LeftShoulder, Bone::LeftUpperArm, Bone::LeftLowerArm]
                    .into_iter()
                    .any(changed))
            || (next.wrists[1].is_some()
                && [
                    Bone::RightShoulder,
                    Bone::RightUpperArm,
                    Bone::RightLowerArm,
                ]
                .into_iter()
                .any(changed))
    });
    if inputs.wrists != next.wrists
        || (adjust_legs && inputs.support != next.support)
        || limb_changed
    {
        *inputs = next;
        *staged = Some(StagedSkeletonPose {
            sequence: pose.sequence,
            bones: pose.bones,
            mounts,
        });
        return true;
    }
    inputs.support = next.support;
    stage_pose_if_visually_changed(staged, Some(pose), mounts)
}

/// Extracts active, non-fallback wearable tracker case mounts indexed by [`Bone::index`].
#[must_use]
pub fn tracker_mounts(trackers: &[TrackerSummary]) -> [Option<TrackerMount>; BONE_COUNT] {
    let mut mounts = [None; BONE_COUNT];
    for row in trackers {
        if let (Some(bone), Some(mount)) = (row.assigned_bone, row.mounting)
            && let Some(yaw_deg) = mount.yaw_deg
            && row.status.active() == Some(dangofbt_domain::ActiveStatus::Ok)
            && !row.fallback_active
        {
            mounts[bone.index()] = Some(TrackerMount {
                yaw_deg,
                sensor_to_bone: mount.sensor_to_bone,
                position: mount.position,
                model: row.model_kind(),
            });
        }
    }
    mounts
}

fn stage_live_pose(staged: &mut Option<StagedSkeletonPose>, engine: &EngineHandle) -> bool {
    let mounts = tracker_mounts(&engine.overview_snapshot().trackers);
    engine.with_latest_pose(|frame| stage_pose_if_visually_changed(staged, frame, mounts))
}

fn stage_pose_if_visually_changed(
    staged: &mut Option<StagedSkeletonPose>,
    pose: Option<&PoseFrame>,
    mounts: Mounts,
) -> bool {
    let Some(prev) = staged else {
        *staged = pose.map(|frame| StagedSkeletonPose {
            sequence: frame.sequence,
            bones: frame.bones,
            mounts,
        });
        return staged.is_some();
    };
    // A missed pose pin keeps the last skeleton, but its trackers can still disconnect.
    let mut changed = prev.mounts != mounts;
    if changed {
        prev.mounts = mounts;
    }
    if let Some(next) = pose
        && prev.sequence != next.sequence
    {
        prev.sequence = next.sequence;
        if !prev.visually_matches_bones(&next.bones) {
            prev.bones = next.bones;
            changed = true;
        }
    }
    changed
}

#[cfg(test)]
mod tests {
    use std::marker::PhantomData;

    use dangofbt_domain::{
        BONE_COUNT, BoneState, Metres, MonoTime, Point, PoseTime, ProfileEpoch, Revision, Rotation,
        Vector,
    };

    use super::*;

    fn target(width: u32, height: u32) -> ViewportTargetSpec {
        ViewportTargetSpec {
            width,
            height,
            scale_factor: 1.0,
        }
    }

    #[test]
    fn replay_replaces_equal_sequence_and_clears_on_close() {
        let mut presenter = ViewportPresenter::default();
        let first = GuideMotion::Step.sample(0.0);
        let mut next = GuideMotion::Step.sample(0.25);
        next.sequence = first.sequence;
        assert!(presenter.stage_replay(Some(&first)));
        assert!(presenter.stage_replay(Some(&next)));
        assert!(!presenter.stage_replay(Some(&next)));
        next.bones[Bone::LeftLowerLeg.index()].tail.0[0] += 0.000_05;
        assert!(presenter.stage_replay(Some(&next)));
        assert!(presenter.stage_replay(None));
        assert!(presenter.latest_staged_pose().is_none());
    }

    #[test]
    fn guide_replays_on_its_own_clock_and_freezes_without_live_input() {
        let now = Instant::now();
        let mut presenter = ViewportPresenter::default();
        let generation = presenter.attach_surface(target(300, 160));
        assert!(presenter.set_guide_motion(Some("Step")));
        assert!(presenter.refresh_guide(now));
        let peak = *presenter.staged_pose(generation).unwrap();
        assert!(!presenter.refresh_guide(now + Duration::from_secs(1)));
        assert!(presenter.set_guide_playing(true));
        assert!(presenter.refresh_guide(now + Duration::from_secs(2)));
        let start = *presenter.staged_pose(generation).unwrap();
        assert!(!start.visually_matches(&peak));
        assert!(presenter.refresh_guide(now + Duration::from_millis(2700)));
        assert!(
            presenter
                .staged_pose(generation)
                .unwrap()
                .visually_matches(&GuideMotion::Step.sample(0.25))
        );
        assert!(presenter.refresh_guide(now + Duration::from_secs(8)));
        assert!(
            presenter
                .staged_pose(generation)
                .unwrap()
                .visually_matches(&GuideMotion::Step.sample(1.0))
        );
        assert!(presenter.set_guide_playing(false));
        presenter.refresh_guide(now + Duration::from_secs(9));
        assert!(
            presenter
                .staged_pose(generation)
                .unwrap()
                .visually_matches(&peak)
        );
        assert!(presenter.set_guide_motion(None));
        assert!(presenter.staged_pose(generation).is_none());
    }

    #[test]
    fn sibling_guides_join_the_same_replay_without_linking_other_runs() {
        let now = Instant::now();
        let mut front = ViewportPresenter::default();
        front.set_guide_view(Some("front"));
        front.set_guide_run(Some(1.0));
        front.set_guide_motion(Some("PoseSideTiptoe"));
        front.set_guide_playing(true);
        assert_eq!(
            front.guide_camera(),
            OrbitCamera::new_guide(GuideView::Front)
        );
        front.refresh_guide(now);

        let mut side = ViewportPresenter::default();
        side.set_guide_playing(true);
        side.set_guide_motion(Some("PoseSideTiptoe"));
        assert!(side.set_guide_view(Some("side")));
        side.set_guide_run(Some(1.0));
        let later = now + Duration::from_secs(1);
        side.refresh_guide(later);
        assert!(
            !side
                .staged
                .unwrap()
                .visually_matches(&front.staged.unwrap())
        );
        front.refresh_guide(later);
        assert!(
            side.staged
                .unwrap()
                .visually_matches(&front.staged.unwrap())
        );

        assert!(side.set_guide_run(Some(2.0)));
        side.refresh_guide(later);
        assert!(
            !side
                .staged
                .unwrap()
                .visually_matches(&front.staged.unwrap())
        );
        assert!(side.set_guide_view(None));
        assert_eq!(
            side.guide_camera(),
            OrbitCamera::new_guide(GuideView::ThreeQuarter)
        );
    }

    fn pose(sequence: u64) -> PoseFrame {
        PoseFrame {
            sequence,
            profile_epoch: ProfileEpoch(1),
            topology_revision: Revision(1),
            solved_at: PoseTime(MonoTime::ZERO),
            bones: [BoneState {
                head: Point([0.0; 3], PhantomData),
                tail: Point([0.0; 3], PhantomData),
                length: Metres(0.0),
                rotation: Rotation::IDENTITY,
                geometric_orientation: Rotation::IDENTITY,
                output_orientation: Rotation::IDENTITY,
                linear_velocity: Vector([0.0; 3], PhantomData),
                angular_velocity: Vector([0.0; 3], PhantomData),
            }; BONE_COUNT],
            head_position: None,
        }
    }

    #[test]
    fn game_wrist_motion_and_loss_redraw_a_stationary_skeleton() {
        let mut staged = None;
        let mut inputs = GameInputs::default();
        let mounts = [None; BONE_COUNT];
        let first = [Some(Point::ORIGIN), None];
        let moved = [Some(Point::new(0.05, 0.0, 0.0)), None];
        for (sequence, next) in [(1, first), (2, moved), (3, [None; 2])] {
            assert!(stage_game_pose(
                &mut staged,
                &mut inputs,
                Some((
                    &pose(sequence),
                    GameInputs {
                        wrists: next,
                        ..Default::default()
                    },
                )),
                mounts,
                false,
            ));
            assert!(!stage_game_pose(
                &mut staged,
                &mut inputs,
                None,
                mounts,
                false
            ));
            assert_eq!(inputs.wrists, next);
            assert_eq!(staged.as_ref().unwrap().sequence, sequence);
        }
    }

    #[test]
    fn game_contact_changes_redraw_a_stationary_retargeted_pose() {
        let mut staged = None;
        let mut inputs = GameInputs::default();
        let mut next = GameInputs::default();
        for (sequence, foot, knee, redraw) in [
            (1, 0.0, 0.0, true),
            (2, 0.5, 0.0, true),
            (3, 0.5, 0.0, false),
            (4, 0.5, 1.0, true),
            (5, 0.0, 0.0, true),
        ] {
            next.support[1] = GameSupport { foot, knee };
            assert_eq!(
                stage_game_pose(
                    &mut staged,
                    &mut inputs,
                    Some((&pose(sequence), next)),
                    [None; BONE_COUNT],
                    true,
                ),
                redraw
            );
            assert_eq!(inputs.support, next.support);
        }
    }

    #[test]
    fn game_knee_redraws_when_a_subpixel_ankle_change_crosses_the_reach_limit() {
        let mut staged = None;
        let mut inputs = GameInputs::default();
        let mut frame = pose(1);
        let thigh = Bone::RightUpperLeg.index();
        let shin = Bone::RightLowerLeg.index();
        frame.bones[thigh].length = Metres(0.4);
        frame.bones[thigh].tail = Point::new(0.0, -0.4, 0.0);
        frame.bones[shin].length = Metres(0.4);
        frame.bones[shin].head = frame.bones[thigh].tail;
        frame.bones[shin].tail = Point::new(0.0, -0.80045, 0.0);
        let mut draw = |frame: &PoseFrame, active| {
            stage_game_pose(
                &mut staged,
                &mut inputs,
                Some((frame, GameInputs::default())),
                [None; BONE_COUNT],
                active,
            )
        };
        assert!(draw(&frame, true));
        frame.sequence += 1;
        frame.bones[shin].tail.0[1] = -0.80055;
        assert!(draw(&frame, true));
        frame.sequence += 1;
        frame.bones[shin].tail.0[1] = -0.80045;
        assert!(!draw(&frame, false));
    }

    #[test]
    fn stationary_skeleton_tracks_mount_changes_and_removal() {
        use dangofbt_domain::{
            ActiveStatus, Bone, HardwareTrackerId, ImuModelKind, TrackerHardwareMeta,
            TrackerIdentity, TrackerStatus,
        };
        use dangofbt_state::TrackerRegistry;

        let mut registry = TrackerRegistry::default();
        let key = registry.register(
            TrackerIdentity::Persistent(HardwareTrackerId::Udp {
                device_mac_or_host: "imu".into(),
                sensor_index: 0,
            }),
            Revision(1),
        );
        let mut row = registry.remove(key).unwrap();
        row.assigned_bone = Some(Bone::LeftLowerLeg);
        row.status = TrackerStatus::Active(ActiveStatus::Ok);
        row.mounting = Some(dangofbt_state::MountingProjection {
            yaw_deg: Some(90.0),
            yaw_offset_deg: 0.0,
            sensor_to_bone: None,
            position: None,
        });
        let mounts = |row: &TrackerSummary| tracker_mounts(std::slice::from_ref(row));
        let mut staged = None;
        let frame = pose(1);
        let mut update = |frame, row: &TrackerSummary| {
            stage_pose_if_visually_changed(&mut staged, frame, mounts(row))
        };
        assert!(!update(None, &row));
        assert!(update(Some(&frame), &row));
        assert!(!update(Some(&frame), &row));
        let position = Some([0.04, -0.19, 0.01]);
        row.mounting.as_mut().unwrap().position = position;
        assert!(update(Some(&frame), &row));
        assert!(!update(Some(&frame), &row));
        row.mounting.as_mut().unwrap().yaw_deg = Some(0.0);
        assert!(update(Some(&frame), &row));
        let inverted = dangofbt_domain::Rotation::try_from_xyzw([0.0, 0.0, 1.0, 0.0]).unwrap();
        row.mounting.as_mut().unwrap().sensor_to_bone = Some(inverted);
        assert!(update(Some(&frame), &row));
        let hardware = |board_type, mcu_type| {
            Some(Arc::new(TrackerHardwareMeta {
                board_type,
                mcu_type,
                ..Default::default()
            }))
        };
        row.hardware = hardware(25, 6);
        assert!(!update(Some(&frame), &row));
        row.hardware = hardware(22, 0);
        assert!(!update(Some(&frame), &row));
        row.hardware = hardware(22, 6);
        assert!(update(Some(&frame), &row));
        assert!(!update(Some(&frame), &row));
        assert_eq!(
            mounts(&row)[Bone::LeftLowerLeg.index()].unwrap().model,
            ImuModelKind::Wifi
        );
        row.identity = TrackerIdentity::Persistent(HardwareTrackerId::HidRadioV3 {
            hardware_id: [1; 8],
        });
        assert!(update(None, &row));
        assert!(!update(Some(&frame), &row));
        row.assigned_bone = Some(Bone::RightLowerLeg);
        assert!(update(Some(&frame), &row));
        let mut expected = [None; BONE_COUNT];
        expected[Bone::RightLowerLeg.index()] = Some(TrackerMount {
            yaw_deg: 0.0,
            sensor_to_bone: Some(inverted),
            position,
            model: ImuModelKind::Hid,
        });
        assert_eq!(staged.as_ref().unwrap().mounts, expected);

        row.fallback_active = true;
        assert_eq!(mounts(&row), tracker_mounts(&[]));
        row.fallback_active = false;
        row.status = TrackerStatus::Active(ActiveStatus::TimedOut);
        assert_eq!(mounts(&row), [None; BONE_COUNT]);
        row.status = TrackerStatus::Disconnected;
        assert!(stage_pose_if_visually_changed(
            &mut staged,
            None,
            mounts(&row)
        ));
        assert_eq!(staged.unwrap().mounts, [None; BONE_COUNT]);
        row.status = TrackerStatus::Active(ActiveStatus::Ok);
        row.mounting.as_mut().unwrap().yaw_deg = None;
        assert_eq!(mounts(&row), [None; BONE_COUNT]);
    }

    #[test]
    fn resize_rotation_and_detach_fence_old_surface_work() {
        let mut presenter = ViewportPresenter::default();
        let first = presenter.attach_surface(target(640, 480));
        assert_eq!(
            presenter.resize_surface(first, target(640, 480)),
            Some(first)
        );
        let resized = presenter.resize_surface(first, target(800, 600)).unwrap();
        let rotated = presenter.attach_surface(target(800, 600));
        assert!(first < resized && resized < rotated);
        assert!(presenter.target(first).is_none());
        assert!(presenter.target(resized).is_none());
        assert!(presenter.resize_surface(first, target(640, 480)).is_none());
        assert!(!presenter.detach_surface(resized));
        assert_eq!(presenter.target(rotated).unwrap().width, 800);
        assert!(presenter.detach_surface(rotated));
        assert!(presenter.target(rotated).is_none());
        assert!(!presenter.detach_surface(rotated));
        assert!(presenter.attach_surface(target(800, 600)) > rotated);
    }

    #[test]
    fn staging_is_rate_limited_and_scoped_to_a_drawable_generation() {
        let mut presenter = ViewportPresenter::default();
        let start = Instant::now();
        let first = presenter.attach_surface(target(800, 600));
        assert!(presenter.refresh_pose(first, start, Some(&pose(1))));
        assert!(!presenter.refresh_pose(first, start + Duration::from_millis(24), Some(&pose(2))));
        assert_eq!(presenter.staged_pose(first).unwrap().sequence, 1);
        assert!(presenter.refresh_pose(first, start + POSE_INTERVAL, Some(&pose(2))));
        assert!(!presenter.refresh_pose(first, start + 2 * POSE_INTERVAL, Some(&pose(2))));

        let hidden = presenter.resize_surface(first, target(0, 0)).unwrap();
        assert!(!presenter.refresh_pose(first, start + 3 * POSE_INTERVAL, Some(&pose(3))));
        assert!(!presenter.refresh_pose(hidden, start + 3 * POSE_INTERVAL, Some(&pose(3))));
        assert!(presenter.staged_pose(hidden).is_none());
        let shown = presenter.resize_surface(hidden, target(800, 600)).unwrap();
        assert!(!presenter.refresh_pose(shown, start + 2 * POSE_INTERVAL, Some(&pose(3))));
        assert!(presenter.refresh_pose(shown, start + 3 * POSE_INTERVAL, Some(&pose(3))));
        assert_eq!(presenter.staged_pose(shown).unwrap().sequence, 3);
        assert!(presenter.refresh_pose(shown, start + 4 * POSE_INTERVAL, None));
        assert!(presenter.staged_pose(shown).is_none());
    }

    #[test]
    fn defaults_to_rigid_mesh_and_seeds_initial_pose_before_surface_attach() {
        let mut presenter = ViewportPresenter::default();
        assert_eq!(
            presenter.preferences().skeleton_style,
            SkeletonStyle::RigidMesh
        );
        assert!(presenter.latest_staged_pose().is_none());

        let initial = pose(7);
        assert!(presenter.seed_pose(Some(&initial)));
        assert_eq!(presenter.latest_staged_pose().unwrap().sequence, 7);

        let generation = presenter.attach_surface(target(640, 480));
        assert_eq!(presenter.staged_pose(generation).unwrap().sequence, 7);

        // A transient `None` (e.g., contended `PosePool::pin_latest`) must keep the staged pose
        // instead of reverting a live skeleton preview back to T-pose.
        assert!(!presenter.seed_pose(None));
        assert_eq!(presenter.staged_pose(generation).unwrap().sequence, 7);

        // Seeding does not arm the 25 ms rate-limit timer, so Frame 1 can still refresh immediately.
        let mut updated = pose(8);
        updated.bones[0].head.0[1] = 1.65;
        assert!(presenter.refresh_pose(generation, Instant::now(), Some(&updated)));
        assert_eq!(presenter.staged_pose(generation).unwrap().sequence, 8);
        assert!(generation.raw() > 0);
    }

    #[test]
    fn preview_target_spec_enforces_edge_area_and_validation_budgets() {
        assert!(preview_target_spec(0.0, 500.0, 1.0).is_none());
        assert!(preview_target_spec(500.0, -1.0, 1.0).is_none());
        assert!(preview_target_spec(f32::NAN, 500.0, 1.0).is_none());
        assert!(preview_target_spec(500.0, f32::INFINITY, 1.0).is_none());
        assert!(preview_target_spec(500.0, 500.0, 0.0).is_none());
        assert!(preview_target_spec(500.0, 500.0, -2.0).is_none());
        assert!(preview_target_spec(500.0, 500.0, f32::NAN).is_none());

        // 1280x720@2x would be 2560x1440 (3.68M px) uncapped and 2048x1152 (2.36M px) under edge
        // cap alone; the 1.57M px area budget scales it down proportionally.
        let wide = preview_target_spec(1280.0, 720.0, 2.0).unwrap();
        assert_eq!((wide.width, wide.height), (1672, 941));
        assert!((wide.width as f32 * wide.height as f32) <= MAX_PREVIEW_AREA_PX + 2048.0);

        let hidpi = preview_target_spec(400.0, 300.0, 2.0).unwrap();
        assert_eq!(
            (hidpi.width, hidpi.height, hidpi.scale_factor),
            (800, 600, 2.0)
        );

        let small = preview_target_spec(24.0, 32.0, 1.0).unwrap();
        assert_eq!((small.width, small.height), (64, 85));

        let tall = preview_target_spec(1.0, 3200.0, 1.0).unwrap();
        assert_eq!((tall.width, tall.height), (1, 2048));
    }

    #[test]
    fn memory_budget_caps_dimensions_and_adapts_msaa_for_both_paths() {
        let budget = ViewportMemoryBudget::default();
        const MIB: u64 = 1024 * 1024;

        // 1024x1024 fits within 48 MiB at 4x MSAA on both paths (40 MiB offscreen, 44 MiB shared).
        assert_eq!(
            ViewportMemoryBudget::nominal_gpu_bytes(
                1024,
                1024,
                4,
                ViewportRenderPath::OffscreenReadback
            ),
            40 * MIB
        );
        assert_eq!(
            ViewportMemoryBudget::nominal_gpu_bytes(
                1024,
                1024,
                4,
                ViewportRenderPath::SharedOutput { slots: 3 }
            ),
            44 * MIB
        );
        assert_eq!(
            budget.sample_count_for(1024, 1024, 4, ViewportRenderPath::OffscreenReadback),
            4
        );
        assert_eq!(
            budget.sample_count_for(1024, 1024, 4, ViewportRenderPath::SharedOutput { slots: 3 }),
            4
        );

        // 2048x2048 at 4x would be 160 MiB (offscreen) / 176 MiB (shared); budget adapts down to 1x.
        assert_eq!(
            ViewportMemoryBudget::nominal_gpu_bytes(
                2048,
                2048,
                4,
                ViewportRenderPath::OffscreenReadback
            ),
            160 * MIB
        );
        assert_eq!(
            ViewportMemoryBudget::nominal_gpu_bytes(
                2048,
                2048,
                4,
                ViewportRenderPath::SharedOutput { slots: 3 }
            ),
            176 * MIB
        );
        assert_eq!(
            budget.sample_count_for(2048, 2048, 4, ViewportRenderPath::OffscreenReadback),
            1
        );
        assert_eq!(
            budget.sample_count_for(2048, 2048, 4, ViewportRenderPath::SharedOutput { slots: 3 }),
            1
        );

        // 1536x1024 (~1.57M px area cap) adapts to 1x MSAA, keeping nominal bytes <= 24 MiB.
        assert_eq!(
            budget.sample_count_for(1536, 1024, 4, ViewportRenderPath::OffscreenReadback),
            1
        );
        assert_eq!(
            budget.sample_count_for(1536, 1024, 4, ViewportRenderPath::SharedOutput { slots: 3 }),
            1
        );
        assert!(
            ViewportMemoryBudget::nominal_gpu_bytes(
                1536,
                1024,
                1,
                ViewportRenderPath::SharedOutput { slots: 3 }
            ) <= 24 * MIB
        );
    }
}
