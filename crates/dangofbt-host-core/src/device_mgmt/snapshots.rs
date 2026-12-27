//! Low-rate inventory and operation state published by a management provider.

use serde::{Deserialize, Serialize};

use super::{FrozenTrackerTarget, ReceiverCapabilities, TrackerCapabilities};

/// One inspection result. A provider can report devices that produce no tracking samples.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeviceManagementSnapshot {
    pub receivers: Vec<ReceiverManagementSnapshot>,
    pub trackers: Vec<TrackerManagementSnapshot>,
    pub untracked_devices: Vec<UntrackedDeviceSnapshot>,
}

/// Receiver state shared by local USB and remotely forwarded connections.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReceiverManagementSnapshot {
    pub serial: Box<str>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dongle_id: Option<Box<str>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub paired_slot_count: Option<u8>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub last_paired: Vec<PairedTrackerNotice>,
    pub online: bool,
    pub firmware_version: Option<Box<str>>,
    pub capabilities: ReceiverCapabilities,
    pub pairing: PairingSessionSnapshot,
    pub channel: ChannelStateSnapshot,
    pub rssi_scan: RssiScanSnapshot,
}

/// A known tracker can remain visible without a usable command route.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TrackerManagementSnapshot {
    pub persistent_id: Box<str>,
    pub online: bool,
    pub firmware_version: Option<Box<str>>,
    pub battery_pct: Option<u8>,
    pub rssi_dbm: Option<i8>,
    #[serde(default)]
    pub mag_enabled: Option<bool>,
    pub capabilities: TrackerCapabilities,
    /// Absent for read-only sources and trackers whose route cannot be verified.
    pub target: Option<FrozenTrackerTarget>,
}

/// Devices discovered outside the tracking inventory, including re-enumerated bootloaders.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum UntrackedDeviceSnapshot {
    WiredUsbTracker {
        identity: Box<str>,
        port_id: Box<str>,
        port_gen: u64,
        capabilities: Box<TrackerCapabilities>,
    },
    Uf2Volume {
        volume_identity: Box<str>,
        board_id: Option<Box<str>>,
    },
    OpenDfuBootloader {
        /// Identity of the enumerated USB device, independent of its serial port name.
        identity: Box<str>,
        port_id: Box<str>,
    },
}

/// A registration observed on the receiver during the current pairing window.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PairedTrackerNotice {
    pub persistent_id: Box<str>,
    pub slot: u8,
    pub rf_addr: [u8; 6],
}

/// Pairing progress counts newly registered trackers, not existing connections.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum PairingSessionSnapshot {
    #[default]
    Idle,
    Active {
        receiver_serial: Box<str>,
        /// Milliseconds since the server epoch.
        started_at_ms: u64,
        target_count: Option<u8>,
        newly_paired: Vec<PairedTrackerNotice>,
    },
    Completed,
    Failed,
}

/// Unknown settings stay absent: channel zero is a valid selection.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChannelStateSnapshot {
    pub current_channel: Option<u8>,
    pub auto_channel: Option<bool>,
    pub online_trackers: u8,
}

/// One measured channel. Unsampled channels are omitted rather than assigned a peak.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RssiChannelSample {
    pub channel: u8,
    pub peak_dbm: i16,
}

/// A scan may produce partial readings before the firmware recommends a channel.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum RssiScanSnapshot {
    #[default]
    Idle,
    Scanning {
        channel_range: Option<(u8, u8)>,
        current_channel: Option<u8>,
        samples: Vec<RssiChannelSample>,
        excluded_channels: Vec<u8>,
    },
    Complete {
        channel_range: Option<(u8, u8)>,
        current_channel: Option<u8>,
        samples: Vec<RssiChannelSample>,
        excluded_channels: Vec<u8>,
        recommended_channel: Option<u8>,
    },
    Failed {
        reason: Box<str>,
    },
}
