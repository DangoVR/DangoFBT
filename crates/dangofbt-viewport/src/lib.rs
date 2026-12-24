//! DangoFBT skeleton and IMU scene geometry, camera controls, and a headless RGBA renderer.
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
pub mod guide;
pub mod imu_scene;
#[cfg(feature = "gpu")]
pub mod scene_buffers;
pub mod shaders;
pub mod skeleton_scene;
#[cfg(feature = "gpu")]
pub use wgpu;

mod math;

#[cfg(test)]
mod test_pose;

use dangofbt_domain::{BONE_COUNT, BoneSpace, BoneState, PoseFrame, Rotation, SensorSpace};

/// Default sRGB accent color (`dango-dark` / SteamVR overlay `#36D9D9`) for accented body joints.
pub const DEFAULT_JOINT_ACCENT_SRGB: [u8; 3] = [0x36, 0xD9, 0xD9];

/// Converts an 8-bit sRGB color into linear RGB for the GPU shader.
#[must_use]
pub fn srgb_to_linear_rgb([r, g, b]: [u8; 3]) -> [f32; 3] {
    [r, g, b].map(|channel| {
        let c = f32::from(channel) / 255.0;
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    })
}

/// Parses a 6-digit hex color (`#RRGGBB` or `RRGGBB`) into sRGB bytes.
#[must_use]
pub fn parse_hex_srgb(hex: &str) -> Option<[u8; 3]> {
    let raw = hex.trim();
    let raw = raw.strip_prefix('#').unwrap_or(raw);
    if raw.len() != 6 || !raw.is_ascii() {
        return None;
    }
    let r = u8::from_str_radix(&raw[0..2], 16).ok()?;
    let g = u8::from_str_radix(&raw[2..4], 16).ok()?;
    let b = u8::from_str_radix(&raw[4..6], 16).ok()?;
    Some([r, g, b])
}

/// Selects the skeleton's painted rigid parts or its colored bone segments.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SkeletonStyle {
    RigidMesh,
    LineSegments,
}

pub use dangofbt_domain::ImuModelKind;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TrackerMount {
    /// Wearable yaw at rest: back 0°, wearer's left +90°, front ±180°.
    pub yaw_deg: f32,
    /// Calibrated case axes in the segment's rest frame, before mesh alignment.
    pub sensor_to_bone: Option<Rotation<SensorSpace, BoneSpace>>,
    /// Measured case center in metres from the bone head, in bone-local axes.
    pub position: Option<[f32; 3]>,
    pub model: ImuModelKind,
}

const fn case_face_srgb(kind: ImuModelKind) -> [u8; 3] {
    match kind {
        ImuModelKind::Wifi => [107, 115, 124],
        ImuModelKind::Generic => [166, 167, 165],
        ImuModelKind::Hid => [218, 219, 217],
    }
}

/// Width, height and thickness along the local X, Y and Z axes of the shell.
#[must_use]
pub const fn case_size_m(kind: ImuModelKind) -> [f32; 3] {
    match kind {
        ImuModelKind::Wifi => [0.046, 0.049, 0.020],
        ImuModelKind::Generic => [0.039, 0.037, 0.014],
        ImuModelKind::Hid => [0.028, 0.035, 0.010],
    }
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
    pub mounts: [Option<TrackerMount>; BONE_COUNT],
}

impl StagedSkeletonPose {
    #[must_use]
    pub fn from_pose_frame(frame: &PoseFrame) -> Self {
        Self {
            sequence: frame.sequence,
            bones: frame.bones,
            mounts: [None; BONE_COUNT],
        }
    }

    /// Returns true when all 61 rendered bone endpoints, lengths, and orientations
    /// match `bones` within sub-pixel thresholds (~0.15 mm / ~0.05 deg).
    #[must_use]
    pub fn visually_matches_bones(&self, bones: &[BoneState; BONE_COUNT]) -> bool {
        const POS_EPS_SQ: f32 = 2.25e-8;
        const LEN_EPS: f32 = 1e-4;
        const QUAT_DOT_MIN: f32 = 0.999_999_8;

        let differs = |a: [f32; 4], b: [f32; 4]| {
            let dot = a[0] * b[0] + a[1] * b[1] + a[2] * b[2] + a[3] * b[3];
            dot.abs() < QUAT_DOT_MIN
        };
        for ((a, b), mount) in self.bones.iter().zip(bones).zip(&self.mounts) {
            if (a.length.0 - b.length.0).abs() > LEN_EPS {
                return false;
            }
            let dh = math::sub(a.head.0, b.head.0);
            if math::dot(dh, dh) > POS_EPS_SQ {
                return false;
            }
            let dt = math::sub(a.tail.0, b.tail.0);
            if math::dot(dt, dt) > POS_EPS_SQ {
                return false;
            }
            if differs(a.output_orientation.xyzw(), b.output_orientation.xyzw())
                || (mount.is_some_and(|m| m.sensor_to_bone.is_some() || m.position.is_some())
                    && differs(a.rotation.xyzw(), b.rotation.xyzw()))
            {
                return false;
            }
        }
        true
    }

    /// Returns true when two staged poses produce visually indistinguishable frames.
    #[must_use]
    pub fn visually_matches(&self, other: &Self) -> bool {
        self.mounts == other.mounts
            && (self.sequence == other.sequence || self.visually_matches_bones(&other.bones))
    }
}
