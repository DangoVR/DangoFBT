//! Firmware candidates and job outcomes shared by update providers.

use serde::{Deserialize, Serialize};

use super::{
    BootloaderDeviceKind, DeviceActionError, DeviceOperationCoordinator, FrozenTrackerTarget,
    ProtocolFamily,
};

/// Firmware component selected for replacement.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum FirmwareUpdateKind {
    Application,
    Bootloader,
}

/// Delivery method available to a particular firmware target.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum FirmwareMethod {
    EsbOta,
    EspArduinoOta,
    Uf2Single,
    Uf2Batch,
    OpenDfu,
    EspSerial,
}

/// Identity to revalidate before writing. Tracker jobs retain the inspected route.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum FirmwareTarget {
    Tracker(FrozenTrackerTarget),
    Receiver {
        family: ProtocolFamily,
        serial: Box<str>,
    },
    BootloaderVolume {
        kind: BootloaderDeviceKind,
        volume_identity: Box<str>,
    },
}

/// One update option with the metadata the device reported during inspection.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FirmwareCandidateSnapshot {
    pub target: FirmwareTarget,
    pub method: FirmwareMethod,
    pub kind: FirmwareUpdateKind,
    pub board_id: Option<Box<str>>,
    pub current_version: Option<Box<str>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub firmware_date: Option<Box<str>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub build_time: Option<Box<str>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub firmware_size: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bootloader_type: Option<Box<str>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bootloader_version: Option<Box<str>>,
}

/// Job status, distinguishing incomplete verification from a confirmed failure.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum FirmwareJobState {
    Preparing,
    Transferring {
        percent: Option<u8>,
        bytes_written: u64,
        total_bytes: Option<u64>,
    },
    Activating,
    /// The device has not yet confirmed activation after reboot.
    ActivationUnconfirmed,
    /// The host could not confirm that the volume received the complete image.
    Uf2CopyUnconfirmed,
    Complete,
    Failed {
        reason: Box<str>,
    },
    Cancelled,
}

/// Inspects update options and manages provider-local firmware jobs.
pub trait FirmwareUpdateProvider: Send + Sync {
    /// List candidates without starting an update.
    fn firmware_candidates(&self) -> Result<Vec<FirmwareCandidateSnapshot>, DeviceActionError>;

    /// Acquire admission, revalidate the candidate and return a job ID.
    /// `image_ref` is a provider-owned image identifier, never the image bytes.
    fn start_firmware_update(
        &self,
        coordinator: &DeviceOperationCoordinator,
        candidate: &FirmwareCandidateSnapshot,
        image_ref: &str,
    ) -> Result<u64, DeviceActionError>;

    /// Read the latest outcome without retrying the update.
    fn firmware_job(&self, job_id: u64) -> Result<FirmwareJobState, DeviceActionError>;

    /// Request cancellation. Inspect the job to determine the actual outcome.
    fn cancel_firmware_update(&self, job_id: u64) -> Result<(), DeviceActionError>;
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{BootloaderDeviceKind, FirmwareJobState, FirmwareTarget};

    #[test]
    fn unconfirmed_outcomes_remain_distinct_from_success_and_failure() {
        let states = [
            FirmwareJobState::ActivationUnconfirmed,
            FirmwareJobState::Uf2CopyUnconfirmed,
            FirmwareJobState::Complete,
            FirmwareJobState::Failed {
                reason: "device rejected image".into(),
            },
        ];
        let value = json!([
            "activationUnconfirmed",
            "uf2CopyUnconfirmed",
            "complete",
            {"failed": {"reason": "device rejected image"}}
        ]);
        assert_eq!(json!(states), value);
        assert_eq!(
            serde_json::from_value::<[FirmwareJobState; 4]>(value).unwrap(),
            states
        );
    }

    #[test]
    fn bootloader_target_preserves_volume_identity() {
        let target = FirmwareTarget::BootloaderVolume {
            kind: BootloaderDeviceKind::Uf2,
            volume_identity: "volume-2".into(),
        };
        assert_eq!(
            json!(target),
            json!({"bootloaderVolume": {"kind": "uf2", "volumeIdentity": "volume-2"}})
        );
    }
}
