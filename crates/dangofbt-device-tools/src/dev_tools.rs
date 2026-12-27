//! SlimeNRF capture, offline VQF replay, HID inspection and thermal calibration diagnostics.

use std::path::Path;

pub mod cdc;
pub mod hid_log_service;
pub mod raw_capture;
pub mod thermal_dump_service;
pub mod vqf_replay;

#[cfg(feature = "serial")]
pub use cdc::RawCdcPort;
pub use cdc::RawCdcTransport;
pub use hid_log_service::{HidLogService, HidLogSnapshot};
pub use raw_capture::{
    RawCaptureControl, RawCapturePreview, RawCaptureSession, RawCaptureSummary, RawCaptureTarget,
};
pub use thermal_dump_service::{ThermalAxisSnapshot, ThermalDumpAnalysisSnapshot};
pub use vqf_replay::{
    GyroMode, VqfChartPoint, VqfDrift, VqfReplaySession, VqfReplaySnapshot, VqfSettings, VqfTrack,
};

fn write_export(path: &Path, bytes: &[u8]) -> Result<(), String> {
    if path.file_name().is_none() {
        return Err("Choose a file for the export".into());
    }
    // A bare filename needs an explicit parent for the directory sync on Unix.
    let local;
    let path = if path.parent() == Some(Path::new("")) {
        local = Path::new(".").join(path);
        &local
    } else {
        path
    };
    dangofbt_state::atomic_replace(path, bytes).map_err(|err| err.to_string())
}

#[cfg(test)]
mod tests {
    use super::write_export;
    use std::fs;

    #[test]
    fn failed_export_leaves_the_destination_intact_and_cleans_up_the_temporary_file() {
        let dir = tempfile::tempdir().unwrap();
        let target = dir.path().join("existing");
        fs::create_dir(&target).unwrap();
        let file = target.join("settings.yaml");
        fs::write(&file, b"previous").unwrap();
        assert!(write_export(&target, b"not a directory").is_err());
        assert_eq!(fs::read(&file).unwrap(), b"previous");
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);
        write_export(&file, b"replacement").unwrap();
        assert_eq!(fs::read(&file).unwrap(), b"replacement");
    }
}
