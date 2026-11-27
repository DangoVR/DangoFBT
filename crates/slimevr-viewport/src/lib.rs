//! SlimeVR skeleton and IMU scene geometry, camera controls, and a headless RGBA renderer.
//!
//! The scene and shader inputs are independent of NSH and the GPU backend. All matrices
//! store columns in order (`matrix[column][row]`), as WGSL does.

#![forbid(unsafe_code)]

#[cfg(feature = "gpu")]
pub mod assets;
pub mod camera;
pub mod frame;
#[cfg(feature = "gpu")]
pub mod gpu_renderer;
pub mod imu_scene;
pub mod shaders;
pub mod skeleton_scene;

mod math;

#[cfg(test)]
mod test_pose;

use slimevr_domain::{BONE_COUNT, BoneState, PoseFrame};

/// Selects the skeleton's painted rigid parts or its colored bone segments.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SkeletonStyle {
    RigidMesh,
    LineSegments,
}

/// SlimeVR model assets offered by the tracker preview.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImuModelKind {
    OfficialTracker,
    Extension,
    Butterfly,
}

/// The page-specific framing of the skeleton preview.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CameraPreset {
    DesktopSidebar,
    NarrowVrMode,
    ManualProportions,
    ScaledProportions,
    CompletionDefault,
}

/// Viewport-owned staging copy refreshed at 40 Hz inside `EngineHandle::with_latest_pose`
/// so the viewport NEVER pins a shared solver `Arc<PoseFrame>` across display intervals.
#[derive(Debug, Clone, Copy)]
pub struct StagedSkeletonPose {
    pub sequence: u64,
    pub bones: [BoneState; BONE_COUNT],
}

impl StagedSkeletonPose {
    #[must_use]
    pub fn from_pose_frame(frame: &PoseFrame) -> Self {
        Self {
            sequence: frame.sequence,
            bones: frame.bones,
        }
    }
}
