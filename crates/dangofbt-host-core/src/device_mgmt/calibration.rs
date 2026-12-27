//! Tracker-side sensor calibration and the evidence observed by the host.

use serde::{Deserialize, Serialize};

use super::{DeviceActionError, DeviceOperationCoordinator, FrozenTrackerTarget};

/// Axis in the sensor's local frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SensorAxis {
    X,
    Y,
    Z,
}

/// Calibration requested from the tracker, independent of body mounting calibration.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum SensorCalibrationKind {
    GyroZro,
    Accel18Pose,
    GyroSensitivity { axis: SensorAxis, revolutions: u16 },
    MagnetometerManual,
    TcalHeated,
}

/// Latest observed stage of one calibration attempt.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum CalibrationStage {
    Idle,
    Preparing,
    /// The host sent the command but has no matching acceptance event yet.
    Dispatched,
    Accepted,
    Running {
        phase: u8,
        detail: u8,
    },
    Applied,
    /// The tracker applied the calibration but reported a storage error.
    AppliedWithStorageWarning,
    Rejected {
        reason: Box<str>,
    },
    Failed {
        reason: Box<str>,
    },
    /// No definitive tracker outcome was observed.
    Uncertain {
        reason: Box<str>,
    },
    /// The host stopped listening. The tracker may still be calibrating.
    ObservingStopped,
}

/// Independent observations for the frozen target. A false flag means no such evidence.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CalibrationEvidence {
    /// Transport write receipt only, without any claim about tracker execution.
    pub write_receipt: bool,
    pub tracker_accepted: bool,
    pub applied: bool,
    pub storage_warning: bool,
    pub details: Vec<Box<str>>,
}

/// One provider session, retaining its original target even after a disconnect.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CalibrationSessionSnapshot {
    pub session_id: u64,
    pub target: FrozenTrackerTarget,
    pub kind: SensorCalibrationKind,
    pub stage: CalibrationStage,
    /// The observer holds the operation lease, including while awaiting late storage events.
    #[serde(default)]
    pub observing: bool,
    pub evidence: CalibrationEvidence,
}

/// Observes sensor calibration sessions across wireless and direct transports.
pub trait SensorCalibrationProvider: Send + Sync {
    /// Acquire admission and revalidate the frozen target before dispatching once.
    fn start_calibration(
        &self,
        coordinator: &DeviceOperationCoordinator,
        target: FrozenTrackerTarget,
        kind: SensorCalibrationKind,
    ) -> Result<CalibrationSessionSnapshot, DeviceActionError>;

    /// Inspect a session without sending another calibration command.
    fn calibration_session(
        &self,
        session_id: u64,
    ) -> Result<CalibrationSessionSnapshot, DeviceActionError>;

    /// Stop host observation and release the lease without cancelling tracker calibration.
    fn stop_observation(
        &self,
        session_id: u64,
    ) -> Result<CalibrationSessionSnapshot, DeviceActionError>;
}

#[cfg(test)]
mod tests {
    use serde::Deserialize;
    use serde_json::json;

    use super::{
        CalibrationEvidence, CalibrationSessionSnapshot, CalibrationStage, FrozenTrackerTarget,
        SensorAxis, SensorCalibrationKind,
    };

    #[test]
    fn write_without_tracker_reply_preserves_uncertainty() {
        let session = CalibrationSessionSnapshot {
            session_id: 7,
            target: FrozenTrackerTarget::DirectSerial {
                port_id: "COM3".into(),
                port_gen: 2,
                identity: "imu".into(),
            },
            kind: SensorCalibrationKind::GyroSensitivity {
                axis: SensorAxis::Z,
                revolutions: 3,
            },
            stage: CalibrationStage::Uncertain {
                reason: "timeout".into(),
            },
            observing: true,
            evidence: CalibrationEvidence {
                write_receipt: true,
                ..CalibrationEvidence::default()
            },
        };
        let mut value = json!(session);
        assert_eq!(value["observing"], true);
        assert_eq!(value["stage"], json!({"uncertain": {"reason": "timeout"}}));
        assert_eq!(value["kind"]["gyroSensitivity"]["axis"], "z");
        assert_eq!(
            value["evidence"],
            json!({
                "writeReceipt": true,
                "trackerAccepted": false,
                "applied": false,
                "storageWarning": false,
                "details": []
            })
        );
        assert_eq!(
            CalibrationSessionSnapshot::deserialize(&value).unwrap(),
            session
        );
        value.as_object_mut().unwrap().remove("observing");
        let legacy = serde_json::from_value::<CalibrationSessionSnapshot>(value).unwrap();
        assert!(!legacy.observing);
        assert_eq!(json!(legacy)["observing"], false);
    }

    #[test]
    fn stopping_observation_and_storage_errors_preserve_prior_evidence() {
        let mut evidence = CalibrationEvidence {
            tracker_accepted: true,
            ..CalibrationEvidence::default()
        };
        let stopped = json!((CalibrationStage::ObservingStopped, &evidence));
        assert_eq!(stopped[0], "observingStopped");
        assert_eq!(stopped[1]["trackerAccepted"], true);
        assert_eq!(stopped[1]["applied"], false);
        assert_eq!(stopped[1]["storageWarning"], false);
        evidence.applied = true;
        evidence.storage_warning = true;
        let value = json!((CalibrationStage::AppliedWithStorageWarning, evidence));
        assert_eq!(value[0], "appliedWithStorageWarning");
        assert_eq!(value[1]["applied"], true);
        assert_eq!(value[1]["storageWarning"], true);
    }
}
