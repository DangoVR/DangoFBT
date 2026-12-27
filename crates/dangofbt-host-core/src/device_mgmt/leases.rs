//! Exclusive device operations and the receiver's ESB ABORT quiet period.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use super::{DeviceActionError, FrozenTrackerTarget, ManagedDeviceId};

const ABORT_COOLDOWN: Duration = Duration::from_secs(10);

/// Work occupying a receiver, an individual device, or both.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum DeviceOperation {
    Pairing,
    RssiScan,
    ChannelMigration,
    WirelessCalibration,
    WirelessOta,
    ReceiverSelfOta,
    RawCapture,
    WiredCalibration,
    /// Firmware transfers outside ESB, including ESP, UF2 and OpenDFU.
    DeviceFirmwareUpdate,
    DeviceAction,
}

impl DeviceOperation {
    fn requires_receiver(self) -> bool {
        matches!(
            self,
            Self::Pairing
                | Self::RssiScan
                | Self::ChannelMigration
                | Self::WirelessCalibration
                | Self::WirelessOta
                | Self::ReceiverSelfOta
        )
    }

    fn is_esb_ota(self) -> bool {
        matches!(self, Self::WirelessOta | Self::ReceiverSelfOta)
    }
}

/// One reservation, published only after all its keys are free.
#[derive(Debug)]
struct Lease {
    receiver: Option<Box<str>>,
    device: Option<ManagedDeviceId>,
    operation: DeviceOperation,
}

#[derive(Debug, Default)]
struct LeaseState {
    active: Vec<Arc<Lease>>,
    cooldowns: HashMap<Box<str>, Instant>,
}

impl LeaseState {
    fn cooldown_until(&mut self, serial: &str, now: Instant) -> Option<Instant> {
        self.cooldowns.retain(|_, until| *until > now);
        self.cooldowns.get(serial).copied()
    }
}

/// One host's lease table. Clones share both live leases and abort deadlines.
#[derive(Debug, Clone, Default)]
pub struct DeviceOperationCoordinator {
    state: Arc<Mutex<LeaseState>>,
}

impl DeviceOperationCoordinator {
    /// Creates an independent, empty lease table.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    fn lock(&self) -> MutexGuard<'_, LeaseState> {
        self.state.lock().unwrap_or_else(|err| err.into_inner())
    }

    /// Reserves the receiver across all interfaces and protocol families.
    pub fn try_acquire_receiver(
        &self,
        serial: &str,
        operation: DeviceOperation,
    ) -> Result<DeviceLeaseGuard, DeviceActionError> {
        self.acquire(Some(serial.into()), None, operation, Instant::now())
    }

    /// Reserves a device by identity. Use [`Self::try_acquire_tracker`] for radio commands.
    pub fn try_acquire_device(
        &self,
        device: ManagedDeviceId,
        operation: DeviceOperation,
    ) -> Result<DeviceLeaseGuard, DeviceActionError> {
        match device {
            ManagedDeviceId::Receiver { serial, .. } => {
                self.acquire(Some(serial), None, operation, Instant::now())
            }
            id => self.acquire(None, Some(id), operation, Instant::now()),
        }
    }

    /// Reserves the tracker and, for a wireless target, its receiver in one step.
    pub fn try_acquire_tracker(
        &self,
        target: &FrozenTrackerTarget,
        operation: DeviceOperation,
    ) -> Result<DeviceLeaseGuard, DeviceActionError> {
        self.acquire(
            target.receiver_serial().map(Into::into),
            Some(target.device_id()),
            operation,
            Instant::now(),
        )
    }

    /// Returns the receiver's outstanding ESB ABORT deadline, if any.
    #[must_use]
    pub fn abort_cooldown_until(&self, serial: &str) -> Option<Instant> {
        self.lock().cooldown_until(serial, Instant::now())
    }

    fn acquire(
        &self,
        receiver: Option<Box<str>>,
        device: Option<ManagedDeviceId>,
        operation: DeviceOperation,
        now: Instant,
    ) -> Result<DeviceLeaseGuard, DeviceActionError> {
        if operation.requires_receiver() && receiver.as_deref().is_none_or(str::is_empty) {
            return Err(DeviceActionError::InvalidArgument {
                reason: "Radio operations require a receiver serial".into(),
            });
        }
        let mut state = self.lock();
        if let Some(held) = state.active.iter().find(|held| {
            (receiver.is_some() && held.receiver == receiver)
                || (device.is_some() && held.device == device)
        }) {
            return Err(DeviceActionError::Busy {
                operation: held.operation,
            });
        }
        if operation.is_esb_ota()
            && let Some(serial) = receiver.as_deref()
            && let Some(until) = state.cooldown_until(serial, now)
        {
            let remaining = until - now;
            return Err(DeviceActionError::AbortCooldown {
                remaining_ms: remaining.as_nanos().div_ceil(1_000_000) as u64,
            });
        }
        let lease = Arc::new(Lease {
            receiver,
            device,
            operation,
        });
        state.active.push(Arc::clone(&lease));
        Ok(DeviceLeaseGuard {
            coordinator: self.clone(),
            lease,
        })
    }
}

/// Owns every key of one operation until dropped, even when moved to a worker thread.
#[derive(Debug)]
#[must_use = "dropping the guard immediately releases the device lease"]
pub struct DeviceLeaseGuard {
    coordinator: DeviceOperationCoordinator,
    lease: Arc<Lease>,
}

impl DeviceLeaseGuard {
    /// Records an ESB ABORT while the OTA lease is still held. Both OTA paths must
    /// wait ten seconds from this call, even if the guard drops immediately.
    pub fn record_abort(&self) -> Result<Instant, DeviceActionError> {
        self.record_abort_at(Instant::now())
    }

    fn record_abort_at(&self, dispatched_at: Instant) -> Result<Instant, DeviceActionError> {
        let Some(serial) = &self.lease.receiver else {
            return Err(DeviceActionError::Unsupported);
        };
        if !self.lease.operation.is_esb_ota() {
            return Err(DeviceActionError::Unsupported);
        }
        let mut state = self.coordinator.lock();
        let until = dispatched_at + ABORT_COOLDOWN;
        state.cooldowns.insert(serial.clone(), until);
        Ok(until)
    }
}

impl Drop for DeviceLeaseGuard {
    fn drop(&mut self) {
        self.coordinator
            .lock()
            .active
            .retain(|held| !Arc::ptr_eq(held, &self.lease));
    }
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use super::{DeviceActionError, DeviceOperation as Op, DeviceOperationCoordinator};
    use crate::device_mgmt::{FrozenTrackerTarget, ManagedDeviceId, ProtocolFamily};

    const RADIO: [Op; 7] = [
        Op::Pairing,
        Op::RssiScan,
        Op::ChannelMigration,
        Op::WirelessCalibration,
        Op::WirelessOta,
        Op::ReceiverSelfOta,
        Op::RawCapture,
    ];

    fn wireless(serial: &str, tracker: &str) -> FrozenTrackerTarget {
        FrozenTrackerTarget::Wireless {
            receiver_serial: serial.into(),
            slot: 2,
            rf_addr: [1; 6],
            persistent_id: tracker.into(),
        }
    }

    #[test]
    fn radio_operations_exclude_each_other_by_serial_only() {
        let leases = DeviceOperationCoordinator::new();
        for operation in RADIO {
            let guard = leases.try_acquire_receiver("A", operation).unwrap();
            for next in RADIO {
                assert_eq!(
                    leases.try_acquire_receiver("A", next).unwrap_err(),
                    DeviceActionError::Busy { operation }
                );
                let _other = leases.try_acquire_receiver("B", next).unwrap();
            }
            drop(guard);
        }
    }

    #[test]
    fn bare_tracker_allows_local_capture_but_not_receiver_operations() {
        let leases = DeviceOperationCoordinator::new();
        let target = wireless("A", "one");
        for operation in RADIO {
            if operation != Op::RawCapture {
                assert!(matches!(
                    leases.try_acquire_device(target.device_id(), operation),
                    Err(DeviceActionError::InvalidArgument { .. })
                ));
                assert!(matches!(
                    leases.try_acquire_receiver("", operation),
                    Err(DeviceActionError::InvalidArgument { .. })
                ));
            }
        }
        let _capture = leases
            .try_acquire_device(target.device_id(), Op::RawCapture)
            .unwrap();
    }

    #[test]
    fn clones_share_leases_across_threads_but_new_tables_are_independent() {
        let leases = DeviceOperationCoordinator::new();
        let guard = leases.try_acquire_receiver("A", Op::Pairing).unwrap();
        let worker = leases.clone();
        std::thread::spawn(move || {
            let _independent = DeviceOperationCoordinator::new()
                .try_acquire_receiver("A", Op::Pairing)
                .unwrap();
            for family in [ProtocolFamily::SlimeNrfLegacy, ProtocolFamily::SlimeNrfV3] {
                let receiver = ManagedDeviceId::Receiver {
                    family,
                    serial: "A".into(),
                };
                assert_eq!(
                    worker
                        .try_acquire_device(receiver, Op::RawCapture)
                        .unwrap_err(),
                    DeviceActionError::Busy {
                        operation: Op::Pairing
                    }
                );
            }
            drop(guard);
        })
        .join()
        .unwrap();
        let _next = leases.try_acquire_receiver("A", Op::RawCapture).unwrap();
    }

    #[test]
    fn wireless_claims_both_keys_without_stranding_a_free_key_on_failure() {
        let leases = DeviceOperationCoordinator::new();
        let tracker = wireless("A", "one");
        let guard = leases
            .try_acquire_tracker(&tracker, Op::WirelessOta)
            .unwrap();
        for target in [wireless("B", "one"), wireless("A", "two")] {
            assert_eq!(
                leases
                    .try_acquire_tracker(&target, Op::DeviceAction)
                    .unwrap_err(),
                DeviceActionError::Busy {
                    operation: Op::WirelessOta
                }
            );
        }
        let _other = leases
            .try_acquire_tracker(&wireless("B", "two"), Op::DeviceAction)
            .unwrap();
        assert_eq!(
            leases
                .try_acquire_device(tracker.device_id(), Op::DeviceAction)
                .unwrap_err(),
            DeviceActionError::Busy {
                operation: Op::WirelessOta
            }
        );
        drop(guard);
        let _next = leases
            .try_acquire_tracker(&tracker, Op::WirelessCalibration)
            .unwrap();
    }

    #[test]
    fn direct_calibration_blocks_only_the_same_device_generation() {
        let leases = DeviceOperationCoordinator::new();
        let target = FrozenTrackerTarget::DirectSerial {
            port_id: "COM3".into(),
            port_gen: 4,
            identity: "one".into(),
        };
        let _guard = leases
            .try_acquire_tracker(&target, Op::WiredCalibration)
            .unwrap();
        assert_eq!(
            leases
                .try_acquire_device(target.device_id(), Op::DeviceFirmwareUpdate)
                .unwrap_err(),
            DeviceActionError::Busy {
                operation: Op::WiredCalibration
            }
        );
        let reconnected = ManagedDeviceId::WiredUsbTracker {
            identity: "one".into(),
            port_gen: 5,
        };
        let _other = leases
            .try_acquire_device(reconnected, Op::DeviceAction)
            .unwrap();
    }

    #[test]
    fn abort_blocks_both_ota_paths_on_one_receiver_until_the_exact_deadline() {
        let ota = [Op::WirelessOta, Op::ReceiverSelfOta];
        for aborted in ota {
            let leases = DeviceOperationCoordinator::new();
            let guard = leases.try_acquire_receiver("A", aborted).unwrap();
            let dispatched_at = Instant::now();
            let until = guard.record_abort_at(dispatched_at).unwrap();
            assert_eq!(until, dispatched_at + Duration::from_secs(10));
            assert_eq!(leases.abort_cooldown_until("A"), Some(until));
            assert_eq!(
                leases.try_acquire_receiver("A", Op::Pairing).unwrap_err(),
                DeviceActionError::Busy { operation: aborted }
            );
            drop(guard);
            for next in ota {
                assert!(matches!(
                    leases.try_acquire_receiver("A", next),
                    Err(DeviceActionError::AbortCooldown {
                        remaining_ms: 1..=10_000
                    })
                ));
            }
            for operation in RADIO {
                let _other = leases.try_acquire_receiver("B", operation).unwrap();
                if !ota.contains(&operation) {
                    let guard = leases.try_acquire_receiver("A", operation).unwrap();
                    assert_eq!(guard.record_abort(), Err(DeviceActionError::Unsupported));
                }
            }
            for (before, remaining_ms) in [
                (Duration::from_secs(10), 10_000),
                (Duration::from_nanos(1), 1),
            ] {
                for next in ota {
                    assert_eq!(
                        leases
                            .acquire(Some("A".into()), None, next, until - before)
                            .unwrap_err(),
                        DeviceActionError::AbortCooldown { remaining_ms }
                    );
                }
            }
            for next in ota {
                let _guard = leases.acquire(Some("A".into()), None, next, until).unwrap();
            }
            assert_eq!(leases.abort_cooldown_until("A"), None);
        }
    }
}
