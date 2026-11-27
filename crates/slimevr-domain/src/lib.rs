//! Core domain ontology for SlimeVR-Rust (`server-rewrite` parity).
//!
//! Pure `std` crate (`#![forbid(unsafe_code)]`). Zero I/O, zero async, zero FlatBuffers/JSON/UI types.

#![forbid(unsafe_code)]

use std::fmt;
use std::marker::PhantomData;
use std::num::{NonZeroU16, NonZeroU64};
use std::path::PathBuf;
use std::time::Duration;

/// Number of canonical anatomical bones in the SlimeVR head-rooted rig.
pub const BONE_COUNT: usize = 61;

macro_rules! define_topology {
    ($($bone:ident => $parent:expr),+ $(,)?) => {
        /// Canonical 61-bone topological enum (parents always precede children).
        ///
        /// Wire `BodyPart::NONE` (`0`) does not exist in [`Bone`]; use `Option<Bone>`.
        /// Wire discriminants, VRM humanoid names, and glTF node names map at crate boundaries.
        #[repr(u8)]
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub enum Bone {
            $($bone),+
        }

        impl Bone {
            /// All 61 bones in strict parent-before-child topological order.
            pub const ALL: [Self; BONE_COUNT] = [$(Self::$bone),+];

            /// Zero-based index into `[T; BONE_COUNT]`.
            #[inline]
            #[must_use]
            pub const fn index(self) -> usize {
                self as usize
            }

            /// Direct anatomical parent (`None` only for [`Bone::Head`]).
            #[inline]
            #[must_use]
            pub const fn parent(self) -> Option<Self> {
                const PARENTS: [Option<Bone>; BONE_COUNT] = [$($parent),+];
                PARENTS[self as usize]
            }
        }
    };
}

define_topology! {
    Head => None,
    Neck => Some(Bone::Head),
    UpperChest => Some(Bone::Neck),
    LowerChest => Some(Bone::UpperChest),
    UpperWaist => Some(Bone::LowerChest),
    LowerWaist => Some(Bone::UpperWaist),
    Hip => Some(Bone::LowerWaist),
    LeftUpperLeg => Some(Bone::Hip),
    LeftLowerLeg => Some(Bone::LeftUpperLeg),
    LeftFoot => Some(Bone::LeftLowerLeg),
    RightUpperLeg => Some(Bone::Hip),
    RightLowerLeg => Some(Bone::RightUpperLeg),
    RightFoot => Some(Bone::RightLowerLeg),
    LeftShoulder => Some(Bone::Neck),
    LeftUpperArm => Some(Bone::LeftShoulder),
    LeftLowerArm => Some(Bone::LeftUpperArm),
    LeftHand => Some(Bone::LeftLowerArm),
    RightShoulder => Some(Bone::Neck),
    RightUpperArm => Some(Bone::RightShoulder),
    RightLowerArm => Some(Bone::RightUpperArm),
    RightHand => Some(Bone::RightLowerArm),
    LeftThumbMetacarpal => Some(Bone::LeftHand),
    LeftThumbProximal => Some(Bone::LeftThumbMetacarpal),
    LeftThumbDistal => Some(Bone::LeftThumbProximal),
    LeftIndexProximal => Some(Bone::LeftHand),
    LeftIndexIntermediate => Some(Bone::LeftIndexProximal),
    LeftIndexDistal => Some(Bone::LeftIndexIntermediate),
    LeftMiddleProximal => Some(Bone::LeftHand),
    LeftMiddleIntermediate => Some(Bone::LeftMiddleProximal),
    LeftMiddleDistal => Some(Bone::LeftMiddleIntermediate),
    LeftRingProximal => Some(Bone::LeftHand),
    LeftRingIntermediate => Some(Bone::LeftRingProximal),
    LeftRingDistal => Some(Bone::LeftRingIntermediate),
    LeftLittleProximal => Some(Bone::LeftHand),
    LeftLittleIntermediate => Some(Bone::LeftLittleProximal),
    LeftLittleDistal => Some(Bone::LeftLittleIntermediate),
    RightThumbMetacarpal => Some(Bone::RightHand),
    RightThumbProximal => Some(Bone::RightThumbMetacarpal),
    RightThumbDistal => Some(Bone::RightThumbProximal),
    RightIndexProximal => Some(Bone::RightHand),
    RightIndexIntermediate => Some(Bone::RightIndexProximal),
    RightIndexDistal => Some(Bone::RightIndexIntermediate),
    RightMiddleProximal => Some(Bone::RightHand),
    RightMiddleIntermediate => Some(Bone::RightMiddleProximal),
    RightMiddleDistal => Some(Bone::RightMiddleIntermediate),
    RightRingProximal => Some(Bone::RightHand),
    RightRingIntermediate => Some(Bone::RightRingProximal),
    RightRingDistal => Some(Bone::RightRingIntermediate),
    RightLittleProximal => Some(Bone::RightHand),
    RightLittleIntermediate => Some(Bone::RightLittleProximal),
    RightLittleDistal => Some(Bone::RightLittleIntermediate),
    LeftBigToe => Some(Bone::LeftFoot),
    LeftIndexToe => Some(Bone::LeftFoot),
    LeftMiddleToe => Some(Bone::LeftFoot),
    LeftRingToe => Some(Bone::LeftFoot),
    LeftLittleToe => Some(Bone::LeftFoot),
    RightBigToe => Some(Bone::RightFoot),
    RightIndexToe => Some(Bone::RightFoot),
    RightMiddleToe => Some(Bone::RightFoot),
    RightRingToe => Some(Bone::RightFoot),
    RightLittleToe => Some(Bone::RightFoot),
}

/// Monotonic duration relative to engine start or replay epoch.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct MonoTime(Duration);

impl MonoTime {
    pub const ZERO: Self = Self(Duration::ZERO);

    #[inline]
    #[must_use]
    pub const fn from_elapsed(elapsed: Duration) -> Self {
        Self(elapsed)
    }

    #[inline]
    #[must_use]
    pub const fn as_duration(self) -> Duration {
        self.0
    }

    #[inline]
    #[must_use]
    pub fn checked_since(self, earlier: Self) -> Option<Duration> {
        self.0.checked_sub(earlier.0)
    }
}

/// Host receive timestamp captured BEFORE channel queuing or batch admission.
/// Stay Aligned 2.0s silence detection and UDP/HID watchdogs observe [`CaptureTime`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CaptureTime(pub MonoTime);

/// Estimated/synchronized sample timestamp consumed by per-bone pose resampling.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PoseTime(pub MonoTime);

/// Globally ordered admission stamp across all hardware and control sources.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Stamp {
    pub at: MonoTime,
    pub seq: NonZeroU64,
}

/// Durable tracker key persisted in `devices.json` (`udp:<mac>:<s>`, `hid:<addr>`, `driver:<id>`).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum HardwareTrackerId {
    Udp {
        device_mac_or_host: Box<str>,
        sensor_index: u8,
    },
    HidRadio {
        wireless_addr: [u8; 6],
    },
    Driver {
        hardware_id: Box<str>,
    },
}

/// Durable USB HID receiver key (`devices.json` dongle serial or fallback path key).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DongleId(pub Box<str>);

/// Generational runtime handle for a tracker in the live registry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TrackerKey {
    pub slot: u32,
    pub generation: NonZeroU64,
}

/// Generational runtime handle for an open transport connection.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SessionId(pub NonZeroU64);

/// Ephemeral sensor/slot index within one [`SessionId`] (never persisted as hardware identity).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ChannelIndex(pub u16);

/// Scoped channel within an active transport session.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct LiveChannel {
    pub session: SessionId,
    pub channel: ChannelIndex,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum TrackerIdentity {
    Persistent(HardwareTrackerId),
    Ephemeral {
        origin: EphemeralOrigin,
        name: Box<str>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EphemeralOrigin {
    VrChatOsc,
    Vmc,
    SessionOnlyHardware,
}

/// Statuses counted as active inputs by the skeleton solver and Stay Aligned.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ActiveStatus {
    Ok,
    Sleeping,
    TimedOut,
}

/// Domain tracker status encoding exact active vs present predicates.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TrackerStatus {
    Active(ActiveStatus),
    Occluded,
    Disconnected,
    Busy,
    Error,
}

impl TrackerStatus {
    #[inline]
    #[must_use]
    pub const fn active(self) -> Option<ActiveStatus> {
        match self {
            Self::Active(status) => Some(status),
            _ => None,
        }
    }

    #[inline]
    #[must_use]
    pub const fn is_present(self) -> bool {
        matches!(self, Self::Active(_) | Self::Occluded)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SensorSpace {}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrackingSpace {}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoneSpace {}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParentSpace {}
/// Canonical SlimeVR world frame: right-handed, metres, `+Y` up, `-Z` forward.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorldSpace {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ValidationError(pub &'static str);

impl fmt::Display for ValidationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "invalid domain value: {}", self.0)
    }
}

impl std::error::Error for ValidationError {}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point<S>(pub [f32; 3], pub PhantomData<S>);

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vector<S>(pub [f32; 3], pub PhantomData<S>);

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Metres(pub f32);

/// Unit quaternion `[x, y, z, w]` mapping from `From` to `To`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rotation<From, To>([f32; 4], PhantomData<(From, To)>);

impl<From, To> Rotation<From, To> {
    pub const IDENTITY: Self = Self([0.0, 0.0, 0.0, 1.0], PhantomData);

    pub fn try_from_xyzw(xyzw: [f32; 4]) -> Result<Self, ValidationError> {
        let [x, y, z, w] = xyzw;
        if !(x.is_finite() && y.is_finite() && z.is_finite() && w.is_finite()) {
            return Err(ValidationError("non-finite quaternion component"));
        }
        let norm_sq = x * x + y * y + z * z + w * w;
        if norm_sq <= f32::EPSILON {
            return Ok(Self::IDENTITY);
        }
        let inv = norm_sq.sqrt().recip();
        Ok(Self([x * inv, y * inv, z * inv, w * inv], PhantomData))
    }

    #[inline]
    #[must_use]
    pub const fn xyzw(self) -> [f32; 4] {
        self.0
    }
}

/// Preserves raw wire quaternion observation BEFORE twin-polarity alignment so
/// Stay Aligned's distinct-raw-emission clock matches `server-rewrite` semantics.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RawRotation {
    attitude: Rotation<SensorSpace, TrackingSpace>,
    observed_xyzw: [f32; 4],
}

impl RawRotation {
    #[must_use]
    pub fn from_wire_xyzw(xyzw: [f32; 4]) -> Self {
        let attitude = Rotation::try_from_xyzw(xyzw).unwrap_or(Rotation::IDENTITY);
        Self {
            attitude,
            observed_xyzw: xyzw,
        }
    }

    #[inline]
    #[must_use]
    pub const fn attitude(self) -> Rotation<SensorSpace, TrackingSpace> {
        self.attitude
    }

    #[inline]
    #[must_use]
    pub fn is_distinct_from(self, prev: Self) -> bool {
        self.observed_xyzw != prev.observed_xyzw
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Revision(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct ProfileEpoch(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct JobId(pub NonZeroU64);

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BoneState {
    pub head: Point<WorldSpace>,
    pub tail: Point<WorldSpace>,
    pub length: Metres,
    /// Pre-twist geometric bone orientation solved by FK / constrained CCD IK.
    pub geometric_orientation: Rotation<BoneSpace, WorldSpace>,
    /// Output orientation after `UpperLegsTwist` post-processor (endpoints unchanged).
    pub output_orientation: Rotation<BoneSpace, WorldSpace>,
    pub linear_velocity: Vector<WorldSpace>,
    pub angular_velocity: Vector<WorldSpace>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PoseFrame {
    pub sequence: u64,
    pub profile_epoch: ProfileEpoch,
    pub topology_revision: Revision,
    pub solved_at: PoseTime,
    pub bones: [BoneState; BONE_COUNT],
    pub head_position: Option<Point<WorldSpace>>,
}

#[derive(Debug, Clone)]
pub struct RawSample {
    pub captured_at: CaptureTime,
    pub pose_time: PoseTime,
    pub rotation: Option<RawRotation>,
    pub position: Option<Point<WorldSpace>>,
    pub accel_mps2: Option<Vector<SensorSpace>>,
    pub mag_ut: Option<Vector<SensorSpace>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransportOrigin {
    Udp,
    HidLegacy,
    HidV3,
    Driver,
    VrChatOsc,
    Vmc,
}

#[derive(Debug, Clone)]
pub struct TrackerHardwareMeta {
    pub imu_type: u16,
    pub board_type: u16,
    pub mcu_type: u16,
    pub firmware: Box<str>,
    pub intended_role: Option<Bone>,
    pub reliable_reference: bool,
    pub has_mag: bool,
}

#[derive(Debug, Clone)]
pub enum IngressEvent {
    SessionOpened {
        session: SessionId,
        origin: TransportOrigin,
    },
    SessionClosed {
        session: SessionId,
    },
    DongleAttached {
        session: SessionId,
        dongle: DongleId,
        firmware: Box<str>,
    },
    TrackerRegistered {
        channel: LiveChannel,
        identity: TrackerIdentity,
        meta: TrackerHardwareMeta,
    },
    TrackerUnpaired {
        channel: LiveChannel,
    },
    Sample {
        channel: LiveChannel,
        sample: RawSample,
    },
    WakeOnMotion {
        channel: LiveChannel,
        captured_at: CaptureTime,
        deadline: Option<MonoTime>,
    },
    OcclusionChanged {
        channel: LiveChannel,
        occluded: bool,
    },
    Telemetry {
        channel: LiveChannel,
        captured_at: CaptureTime,
        battery_pct: Option<f32>,
        volts: Option<f32>,
        temp_c: Option<f32>,
        rssi_dbm: Option<i8>,
    },
    ButtonAction {
        channel: LiveChannel,
        captured_at: CaptureTime,
        button_id: u8,
    },
    ContinuityGap {
        session: SessionId,
        dropped_packets: NonZeroU16,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResetKind {
    Full,
    Yaw,
    MountingPose { parts: Option<Box<[Bone]>> },
    MountingStep,
    ClearMounting,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StayAlignedPreset {
    Standing,
    SittingChair,
    FlatGround,
}

/// AutoBone commands matching current `server-rewrite` protocol reservation.
/// Full pose recording + epoch optimizer is deferred to the Phase-2 AutoBone milestone.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AutoBoneCommand {
    QueryAvailability,
    Cancel,
}

#[derive(Debug, Clone)]
pub enum Command {
    AssignTracker {
        tracker: TrackerKey,
        epoch: ProfileEpoch,
        bone: Option<Bone>,
    },
    ManualMounting {
        tracker: TrackerKey,
        mounting: Rotation<SensorSpace, BoneSpace>,
    },
    ForgetDevice {
        hardware_id: HardwareTrackerId,
    },
    AllowWifiDevice {
        mac_or_host: Box<str>,
    },
    Reset(ResetKind),
    SetPauseTracking(bool),
    SwitchSettingsProfile(Box<str>),
    SwitchUserProfile(Box<str>),
    StartHeightCalibration,
    CancelHeightCalibration,
    StayAlignedRecordPose {
        pose: StayAlignedPreset,
    },
    StartBvhRecording {
        path: PathBuf,
    },
    StopBvhRecording,
    AutoBone(AutoBoneCommand),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommandReceipt {
    Applied { accepted_rev: Revision },
    Unchanged { current_rev: Revision },
    JobStarted { job: JobId, accepted_rev: Revision },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommandError {
    NotFound,
    StaleEpoch,
    Precondition(&'static str),
    Busy,
    ShuttingDown,
}

impl fmt::Display for CommandError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotFound => f.write_str("target not found"),
            Self::StaleEpoch => f.write_str("stale profile epoch"),
            Self::Precondition(msg) => write!(f, "precondition not met: {msg}"),
            Self::Busy => f.write_str("command admission queue full"),
            Self::ShuttingDown => f.write_str("engine shutting down"),
        }
    }
}

impl std::error::Error for CommandError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn topology_is_strictly_topological() {
        assert_eq!(Bone::ALL.len(), 61);
        assert_eq!(Bone::Head.parent(), None);
        for (idx, &bone) in Bone::ALL.iter().enumerate() {
            assert_eq!(bone.index(), idx);
            if let Some(parent) = bone.parent() {
                assert!(
                    parent.index() < idx,
                    "parent {parent:?} must precede child {bone:?}"
                );
            }
        }
    }

    #[test]
    fn status_predicates_match_server_rewrite() {
        assert!(TrackerStatus::Active(ActiveStatus::Ok).active().is_some());
        assert!(
            TrackerStatus::Active(ActiveStatus::Sleeping)
                .active()
                .is_some()
        );
        assert!(
            TrackerStatus::Active(ActiveStatus::TimedOut)
                .active()
                .is_some()
        );
        assert!(TrackerStatus::Occluded.active().is_none());
        assert!(TrackerStatus::Occluded.is_present());
        assert!(!TrackerStatus::Disconnected.is_present());
    }
}
