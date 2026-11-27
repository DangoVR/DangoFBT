//! Lightweight `wgpu` + `gltf` 3D renderer for SlimeVR's two 3D surfaces:
//! 1. Skeleton preview (`body.glb` rigid sub-meshes or 4px bone lines + radial grid + follow camera)
//! 2. Tracker IMU preview (`tracker.gltf` / `extension.gltf` / `butterfly_slime.gltf` + axes + accel/mag arrows)
//!
//! Zero NSH or QuickJS dependency inside this crate; testable headless to RGBA in `cargo test`.

#![forbid(unsafe_code)]

use slimevr_domain::{BONE_COUNT, BoneState, PoseFrame};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SkeletonStyle {
    RigidMesh,
    LineSegments,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImuModelKind {
    OfficialTracker,
    Extension,
    Butterfly,
}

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
