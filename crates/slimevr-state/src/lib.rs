//! Device/tracker registries, WOM/timeout watchdogs, tracking checklist, and
//! opaque versioned profile persistence state (`global.json` v1, `settings` v2,
//! `user` v1, `devices.json` v2, one-time `vrconfig.yml` import).

#![forbid(unsafe_code)]

use slimevr_domain::{
    BONE_COUNT, Bone, DongleId, ProfileEpoch, Revision, TrackerIdentity, TrackerKey, TrackerStatus,
};

/// Opaque persistence bundle owned exclusively by `slimevr-state` so on-disk document
/// splitting and selector-last commit ordering never leak into `slimevr-engine`.
#[derive(Debug)]
pub struct PersistentSnapshot {
    revision: Revision,
}

impl PersistentSnapshot {
    #[inline]
    #[must_use]
    pub const fn revision(&self) -> Revision {
        self.revision
    }
}

#[derive(Debug, Clone)]
pub struct TrackerSummary {
    pub key: TrackerKey,
    pub row_revision: Revision,
    pub identity: TrackerIdentity,
    pub assigned_bone: Option<Bone>,
    pub status: TrackerStatus,
    pub tps: u16,
    pub battery_pct: Option<f32>,
    pub battery_volts: Option<f32>,
    pub temp_c: Option<f32>,
    pub rssi_dbm: Option<i8>,
    pub ping_ms: Option<u16>,
    pub stay_aligned_yaw_deg: Option<f32>,
}

#[derive(Debug, Clone)]
pub struct DongleSummary {
    pub id: DongleId,
    pub connected: bool,
    pub paired_count: u16,
}

/// Coalesced low-rate snapshot projected at 10 Hz (or 90 Hz fast-mode) for NSH TSX UI & SolarXR feeds.
#[derive(Debug, Clone)]
pub struct OverviewSnapshot {
    pub accepted_revision: Revision,
    pub applied_revision: Revision,
    pub durable_revision: Revision,
    pub profile_epoch: ProfileEpoch,
    pub active_settings_profile: Box<str>,
    pub active_user_profile: Box<str>,
    pub trackers: Box<[TrackerSummary]>,
    pub dongles: Box<[DongleSummary]>,
    pub checklist_bits: u32,
}

/// Reliable topology snapshot consumed by external bridges (SteamVR driver, VRChat OSC, VMC)
/// so slow consumers resynchronize cleanly instead of missing disconnect+reconnect pairs.
#[derive(Debug, Clone)]
pub struct BridgeTopology {
    pub topology_revision: Revision,
    pub active_routes: [u8; BONE_COUNT],
    pub driver_trackers: Box<[(TrackerKey, Option<Bone>, TrackerStatus)]>,
}
