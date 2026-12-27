use std::fmt;
use std::sync::Mutex;

use dangofbt_host_core::{
    CalibrationSessionSnapshot, DeviceAction, DeviceActionError as Error, DeviceActionOutcome,
    DeviceManagementProvider, DeviceManagementSnapshot, DeviceOperationCoordinator,
    FrozenTrackerTarget, SensorCalibrationKind, SensorCalibrationProvider, UntrackedDeviceSnapshot,
};

/// Routes operations to the provider that reported the device. All providers share one lease table.
#[derive(Default)]
pub struct DeviceManagementHub {
    providers: Vec<Box<dyn DeviceManagementProvider>>,
    coordinator: DeviceOperationCoordinator,
    // Provider-local session IDs can collide; hub IDs index the original provider and session.
    sessions: Mutex<Vec<(usize, u64)>>,
}

impl fmt::Debug for DeviceManagementHub {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("DeviceManagementHub")
            .field("providers", &self.providers.len())
            .field("coordinator", &self.coordinator)
            .finish_non_exhaustive()
    }
}

impl DeviceManagementHub {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn with_coordinator(coordinator: DeviceOperationCoordinator) -> Self {
        Self {
            coordinator,
            ..Self::default()
        }
    }

    #[must_use]
    pub fn coordinator(&self) -> &DeviceOperationCoordinator {
        &self.coordinator
    }

    pub fn register_provider(&mut self, provider: Box<dyn DeviceManagementProvider>) {
        self.providers.push(provider);
    }

    /// An unavailable provider does not hide devices on the remaining transports.
    #[must_use]
    pub fn inspect_all(&self) -> DeviceManagementSnapshot {
        let mut merged = DeviceManagementSnapshot::default();
        for provider in &self.providers {
            let Ok(snapshot) = provider.inspect() else {
                continue;
            };
            merged.receivers.extend(snapshot.receivers);
            merged.trackers.extend(snapshot.trackers);
            for device in snapshot.untracked_devices {
                if !merged
                    .untracked_devices
                    .iter()
                    .any(|old| same_device(old, &device))
                {
                    merged.untracked_devices.push(device);
                }
            }
        }
        merged
            .receivers
            .sort_by(|a, b| a.serial.cmp(&b.serial).then(b.online.cmp(&a.online)));
        merged.receivers.dedup_by(|a, b| a.serial == b.serial);
        merged.trackers.sort_by(|a, b| {
            a.persistent_id
                .cmp(&b.persistent_id)
                .then(b.online.cmp(&a.online))
                .then(b.target.is_some().cmp(&a.target.is_some()))
        });
        merged
            .trackers
            .dedup_by(|a, b| a.persistent_id == b.persistent_id);
        merged
    }

    pub fn execute(&self, action: DeviceAction) -> Result<DeviceActionOutcome, Error> {
        let index = match &action {
            DeviceAction::Receiver {
                receiver_serial, ..
            } => self.provider_for(|s| {
                s.receivers
                    .iter()
                    .any(|r| r.online && r.serial == *receiver_serial)
            })?,
            DeviceAction::Tracker { target, .. } => self.tracker_provider(target)?,
        };
        self.providers[index].execute(&self.coordinator, action)
    }

    pub fn start_calibration(
        &self,
        target: FrozenTrackerTarget,
        kind: SensorCalibrationKind,
    ) -> Result<CalibrationSessionSnapshot, Error> {
        let index = self.tracker_provider(&target)?;
        let mut snapshot =
            self.calibration(index)?
                .start_calibration(&self.coordinator, target, kind)?;
        let mut sessions = self.sessions.lock().expect("calibration routes poisoned");
        sessions.push((index, snapshot.session_id));
        snapshot.session_id = sessions.len() as u64;
        Ok(snapshot)
    }

    pub fn calibration_session(
        &self,
        session_id: u64,
    ) -> Result<CalibrationSessionSnapshot, Error> {
        self.session(session_id, |provider, id| provider.calibration_session(id))
    }

    pub fn stop_observation(&self, session_id: u64) -> Result<CalibrationSessionSnapshot, Error> {
        self.session(session_id, |provider, id| provider.stop_observation(id))
    }

    fn calibration(&self, index: usize) -> Result<&dyn SensorCalibrationProvider, Error> {
        self.providers[index]
            .calibration_provider()
            .ok_or(Error::Unsupported)
    }

    fn session(
        &self,
        session_id: u64,
        read: impl FnOnce(
            &dyn SensorCalibrationProvider,
            u64,
        ) -> Result<CalibrationSessionSnapshot, Error>,
    ) -> Result<CalibrationSessionSnapshot, Error> {
        let (provider, local_id) = usize::try_from(session_id)
            .ok()
            .and_then(|id| id.checked_sub(1))
            .and_then(|index| {
                self.sessions
                    .lock()
                    .expect("calibration routes poisoned")
                    .get(index)
                    .copied()
            })
            .ok_or_else(|| Error::InvalidArgument {
                reason: "unknown calibration session".into(),
            })?;
        let mut snapshot = read(self.calibration(provider)?, local_id)?;
        snapshot.session_id = session_id;
        Ok(snapshot)
    }

    fn provider_for(
        &self,
        mut owns: impl FnMut(&DeviceManagementSnapshot) -> bool,
    ) -> Result<usize, Error> {
        let mut failure = Error::NotConnected;
        for (index, provider) in self.providers.iter().enumerate() {
            match provider.inspect() {
                Ok(snapshot) if owns(&snapshot) => return Ok(index),
                Ok(_) => (),
                Err(error) => failure = error,
            }
        }
        Err(failure)
    }

    fn tracker_provider(&self, target: &FrozenTrackerTarget) -> Result<usize, Error> {
        let mut changed = false;
        let result = self.provider_for(|snapshot| {
            for row in &snapshot.trackers {
                if row.target.as_ref() == Some(target) {
                    return true;
                }
                changed |= match target {
                    FrozenTrackerTarget::Wireless { persistent_id, .. } => row.persistent_id == *persistent_id,
                    FrozenTrackerTarget::WifiUdp { device_id, .. } => row.persistent_id == *device_id,
                    FrozenTrackerTarget::DirectSerial { identity, port_id, .. } => matches!(
                        &row.target, Some(FrozenTrackerTarget::DirectSerial { identity: id, port_id: port, .. }) if id == identity || port == port_id
                    ),
                };
            }
            match target {
                FrozenTrackerTarget::Wireless { receiver_serial, .. } => {
                    changed |= snapshot.receivers.iter().any(|r| r.serial == *receiver_serial);
                }
                FrozenTrackerTarget::DirectSerial { port_id, port_gen, identity } => {
                    for device in &snapshot.untracked_devices {
                        if let UntrackedDeviceSnapshot::WiredUsbTracker { identity: id, port_id: port, port_gen: generation, .. } = device {
                            if id == identity && port == port_id && generation == port_gen { return true; }
                            changed |= id == identity || port == port_id;
                        }
                    }
                }
                FrozenTrackerTarget::WifiUdp { .. } => (),
            }
            false
        });
        result.map_err(|err| if changed { Error::TargetChanged } else { err })
    }
}

fn same_device(a: &UntrackedDeviceSnapshot, b: &UntrackedDeviceSnapshot) -> bool {
    use UntrackedDeviceSnapshot::{OpenDfuBootloader, Uf2Volume, WiredUsbTracker};
    match (a, b) {
        (WiredUsbTracker { identity: a, .. }, WiredUsbTracker { identity: b, .. })
        | (OpenDfuBootloader { identity: a, .. }, OpenDfuBootloader { identity: b, .. })
        | (
            Uf2Volume {
                volume_identity: a, ..
            },
            Uf2Volume {
                volume_identity: b, ..
            },
        ) => a == b,
        _ => false,
    }
}
