//! Viewport state shared by the platform presenters, with no NSH or QuickJS dependency.

use std::time::{Duration, Instant};

use slimevr_domain::PoseFrame;
use slimevr_host::EngineHandle;
pub use slimevr_viewport::frame::ViewportTargetSpec;
use slimevr_viewport::{CameraPreset, ImuModelKind, SkeletonStyle, StagedSkeletonPose};

const POSE_INTERVAL: Duration = Duration::from_millis(25);

/// Identifies the surface epoch within one presenter; async work carries this value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Generation(u64);

/// Renderer choices that do not change the lifetime of the native surface.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct ViewportPreferences {
    pub skeleton_style: SkeletonStyle,
    pub imu_model: ImuModelKind,
    pub camera_preset: CameraPreset,
}

impl Default for ViewportPreferences {
    fn default() -> Self {
        Self {
            skeleton_style: SkeletonStyle::RigidMesh,
            imu_model: ImuModelKind::OfficialTracker,
            camera_preset: CameraPreset::DesktopSidebar,
        }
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
        engine.with_latest_pose(|frame| self.seed_pose(frame))
    }

    /// Synchronously seeds an initial pose without arming the 40 Hz refresh throttle.
    pub fn seed_pose(&mut self, pose: Option<&PoseFrame>) -> bool {
        stage_pose_if_visually_changed(&mut self.staged, pose)
    }

    /// Stages directly from the running host, dropping the engine borrow before returning.
    ///
    /// Returns `false` (while updating `sequence`) if all 61 rendered bones remain visually
    /// indistinguishable from the previously staged pose, avoiding redundant GPU passes at rest.
    pub fn refresh_from_engine(
        &mut self,
        generation: Generation,
        now: Instant,
        engine: &EngineHandle,
    ) -> bool {
        self.refresh(generation, now, |staged| {
            engine.with_latest_pose(|frame| stage_pose_if_visually_changed(staged, frame))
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

fn stage_pose_if_visually_changed(
    staged: &mut Option<StagedSkeletonPose>,
    pose: Option<&PoseFrame>,
) -> bool {
    match (staged.as_mut(), pose) {
        (None, None) | (Some(_), None) => false,
        (Some(prev), Some(next)) => {
            if prev.sequence == next.sequence {
                return false;
            }
            if prev.visually_matches_bones(&next.bones) {
                prev.sequence = next.sequence;
                return false;
            }
            *prev = StagedSkeletonPose::from_pose_frame(next);
            true
        }
        (_, next) => {
            *staged = next.map(StagedSkeletonPose::from_pose_frame);
            true
        }
    }
}

#[cfg(test)]
mod tests {
    use std::marker::PhantomData;

    use slimevr_domain::{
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
                geometric_orientation: Rotation::IDENTITY,
                output_orientation: Rotation::IDENTITY,
                linear_velocity: Vector([0.0; 3], PhantomData),
                angular_velocity: Vector([0.0; 3], PhantomData),
            }; BONE_COUNT],
            head_position: None,
        }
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
    }
}
