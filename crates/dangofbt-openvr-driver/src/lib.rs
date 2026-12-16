//! Bundled OpenVR tracker driver for DangoFBT.
//!
//! Architecture: Rust owns the SolarXR `AF_UNIX` client, coordinate/universe transforms,
//! virtual tracker state machine, feeder pose loop, and reconnect lifecycle. A thin C++
//! adapter (`cpp/openvr_adapter.cpp`) implements Valve's `openvr_driver.h` interfaces
//! (`IServerTrackedDeviceProvider` and `ITrackedDeviceServerDriver`) and forwards plain
//! `#[repr(C)]` data across the ABI boundary.

pub mod capture;
pub mod chaperone;
pub mod core;
pub mod fallback;
pub mod ffi;
mod hand_skeleton;
pub mod ipc;
pub mod log;
pub mod math;
pub mod roles;
pub mod runtime;
pub mod short_occlusion;
mod skeletal_output;

/// Distinct SteamVR driver ID matching `driver.vrdrivermanifest` and `driver_<id>` binary.
pub const DRIVER_ID: &str = "dangofbt";

/// SteamVR settings section key for this driver.
pub const DRIVER_SETTINGS_SECTION: &str = "driver_dangofbt";

/// SolarXR `HandshakeRequest.driver_name` matching SteamVR convention so the host
/// `DriverRegistry` prevents duplicate active SteamVR tracker drivers.
pub const HANDSHAKE_DRIVER_NAME: &str = "SteamVR";

/// Manufacturer property reported for virtual trackers.
pub const TRACKER_MANUFACTURER: &str = "DangoVR";

/// Model number property reported for virtual trackers.
pub const TRACKER_MODEL: &str = "DangoFBT Virtual Tracker";

/// Maximum OpenVR tracked device slots (`vr::k_unMaxTrackedDeviceCount`).
pub const MAX_TRACKED_DEVICES: usize = 64;

pub use crate::core::{
    DriverCore, DriverHost, DriverPose, FeederDeviceMeta, FeederPoseSample, TrackerStatus,
};
pub use crate::fallback::{
    ControllerCandidate, ControllerPoseSubmission, FallbackEngine, NativePoseSample,
};
pub use crate::hand_skeleton::{BoneTransform, HandSkeleton};
pub use crate::math::{FullDriverPose, UniverseTranslation};
pub use crate::runtime::DriverRuntime;
pub use crate::skeletal_output::HandFrame;
