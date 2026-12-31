//! Exclusive device operations and the receiver's ESB ABORT quiet period.

use std::borrow::Cow;
use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use super::{DeviceActionError, FrozenTrackerTarget, ManagedDeviceId};

const ABORT_COOLDOWN: Duration = Duration::from_secs(10);

/// Lease protection level governing how a custom command contends with active operations.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum CustomCommandLease {
    /// Read-only query or stateless inspection; coexists with other shared reads,
    /// but is blocked by any exclusive lease on an overlapping receiver or device.
    SharedRead,
    /// Mutating control command requiring exclusive access to overlapping targets.
    ExclusiveControl,
    /// Long-running exclusive custom session, mutually exclusive with OTA and calibration.
    ExclusiveSession,
}

impl CustomCommandLease {
    fn into_lease_params(self) -> (bool, DeviceOperation) {
        match self {
            Self::SharedRead => (true, DeviceOperation::DeviceAction),
            Self::ExclusiveControl => (false, DeviceOperation::DeviceAction),
            Self::ExclusiveSession => (false, DeviceOperation::CustomSession),
        }
    }
}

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
    /// Protocol-namespaced exclusive custom session on a receiver or tracker.
    CustomSession,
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

fn tracker_key(device: &ManagedDeviceId) -> Option<&str> {
    match device {
        ManagedDeviceId::Tracker { persistent_id }
        | ManagedDeviceId::WiredUsbTracker {
            identity: persistent_id,
            ..
        } => Some(ManagedDeviceId::normalized_tracker_key(persistent_id)),
        ManagedDeviceId::Receiver { .. } | ManagedDeviceId::BootloaderVolume { .. } => None,
    }
}

/// One reservation, published only after all its keys are free.
#[derive(Debug)]
struct Lease {
    receiver: Option<Box<str>>,
    device: Option<ManagedDeviceId>,
    canonical_device: Option<Box<str>>,
    operation: DeviceOperation,
    shared: bool,
}

#[derive(Debug, Default)]
struct LeaseState {
    active: Vec<Arc<Lease>>,
    cooldowns: HashMap<Box<str>, Instant>,
    /// Lowercased normalized alias -> lowercased normalized canonical tracker key.
    tracker_aliases: HashMap<Box<str>, Box<str>>,
}

impl LeaseState {
    fn cooldown_until(&mut self, serial: &str, now: Instant) -> Option<Instant> {
        self.cooldowns.retain(|_, until| *until > now);
        self.cooldowns.get(serial).copied()
    }

    fn resolve_tracker_key<'a>(&'a self, raw: &'a str) -> Cow<'a, str> {
        let key = ManagedDeviceId::normalized_tracker_key(raw);
        if self.tracker_aliases.is_empty() {
            return Cow::Borrowed(key);
        }
        let lower = key.to_ascii_lowercase();
        match self.tracker_aliases.get(lower.as_str()) {
            Some(canonical) => Cow::Borrowed(canonical.as_ref()),
            None => Cow::Borrowed(key),
        }
    }

    fn devices_conflict(
        &self,
        held: &Lease,
        requested: &ManagedDeviceId,
        requested_canonical: Option<&str>,
    ) -> bool {
        let Some(held_device) = &held.device else {
            return false;
        };
        match (tracker_key(held_device), tracker_key(requested)) {
            (Some(held_raw), Some(req_raw)) => {
                if held_raw.eq_ignore_ascii_case(req_raw) {
                    return true;
                }
                let held_live = self.resolve_tracker_key(held_raw);
                let req_live = requested_canonical.unwrap_or(req_raw);
                if held_live.eq_ignore_ascii_case(req_live)
                    || held_live.eq_ignore_ascii_case(req_raw)
                    || held_raw.eq_ignore_ascii_case(req_live)
                {
                    return true;
                }
                held.canonical_device.as_deref().is_some_and(|held_snap| {
                    held_snap.eq_ignore_ascii_case(req_live)
                        || held_snap.eq_ignore_ascii_case(req_raw)
                })
            }
            _ => held_device == requested,
        }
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
        self.acquire(Some(serial.into()), None, operation, false, Instant::now())
    }

    /// Reserves the receiver using a custom command's shared or exclusive lease level.
    pub fn try_acquire_receiver_custom(
        &self,
        serial: &str,
        lease: CustomCommandLease,
    ) -> Result<DeviceLeaseGuard, DeviceActionError> {
        let (shared, operation) = lease.into_lease_params();
        self.acquire(Some(serial.into()), None, operation, shared, Instant::now())
    }

    /// Reserves a device by identity. Use [`Self::try_acquire_tracker`] for radio commands.
    pub fn try_acquire_device(
        &self,
        device: ManagedDeviceId,
        operation: DeviceOperation,
    ) -> Result<DeviceLeaseGuard, DeviceActionError> {
        match device {
            ManagedDeviceId::Receiver { serial, .. } => {
                self.acquire(Some(serial), None, operation, false, Instant::now())
            }
            id => self.acquire(None, Some(id), operation, false, Instant::now()),
        }
    }

    /// Reserves a device by identity using a custom command's shared or exclusive lease level.
    pub fn try_acquire_device_custom(
        &self,
        device: ManagedDeviceId,
        lease: CustomCommandLease,
    ) -> Result<DeviceLeaseGuard, DeviceActionError> {
        let (shared, operation) = lease.into_lease_params();
        match device {
            ManagedDeviceId::Receiver { serial, .. } => {
                self.acquire(Some(serial), None, operation, shared, Instant::now())
            }
            id => self.acquire(None, Some(id), operation, shared, Instant::now()),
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
            false,
            Instant::now(),
        )
    }

    /// Reserves the tracker (and its receiver, if wireless) using a custom command's lease level.
    pub fn try_acquire_tracker_custom(
        &self,
        target: &FrozenTrackerTarget,
        lease: CustomCommandLease,
    ) -> Result<DeviceLeaseGuard, DeviceActionError> {
        let (shared, operation) = lease.into_lease_params();
        self.acquire(
            target.receiver_serial().map(Into::into),
            Some(target.device_id()),
            operation,
            shared,
            Instant::now(),
        )
    }

    /// Associates a transport-specific tracker alias (such as a USB serial number) with a
    /// canonical physical tracker identity so leases on either route exclude each other.
    pub fn associate_tracker_identity(&self, alias: &str, canonical_id: &str) {
        if alias.trim().is_empty() || canonical_id.trim().is_empty() {
            return;
        }
        let alias_key = ManagedDeviceId::normalized_tracker_key(alias).to_ascii_lowercase();
        let canonical_key =
            ManagedDeviceId::normalized_tracker_key(canonical_id).to_ascii_lowercase();
        if alias_key == canonical_key {
            return;
        }
        self.lock()
            .tracker_aliases
            .insert(alias_key.into_boxed_str(), canonical_key.into_boxed_str());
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
        shared: bool,
        now: Instant,
    ) -> Result<DeviceLeaseGuard, DeviceActionError> {
        if operation.requires_receiver() && receiver.as_deref().is_none_or(str::is_empty) {
            return Err(DeviceActionError::InvalidArgument {
                reason: "Radio operations require a receiver serial".into(),
            });
        }
        let mut state = self.lock();
        let canonical_device: Option<Box<str>> = device.as_ref().and_then(tracker_key).map(|raw| {
            state
                .resolve_tracker_key(raw)
                .to_ascii_lowercase()
                .into_boxed_str()
        });
        if let Some(held) = state.active.iter().find(|held| {
            !(shared && held.shared)
                && ((receiver.is_some() && held.receiver == receiver)
                    || device.as_ref().is_some_and(|requested| {
                        state.devices_conflict(held, requested, canonical_device.as_deref())
                    }))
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
            canonical_device,
            operation,
            shared,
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

    use super::{
        CustomCommandLease, DeviceActionError, DeviceOperation as Op, DeviceOperationCoordinator,
    };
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
    fn direct_calibration_blocks_same_physical_device_across_generations() {
        let leases = DeviceOperationCoordinator::new();
        let target = FrozenTrackerTarget::DirectSerial {
            port_id: "COM3".into(),
            port_gen: 4,
            identity: "one".into(),
        };
        let guard = leases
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
        assert_eq!(
            leases
                .try_acquire_device(reconnected.clone(), Op::DeviceAction)
                .unwrap_err(),
            DeviceActionError::Busy {
                operation: Op::WiredCalibration
            }
        );
        let different = ManagedDeviceId::WiredUsbTracker {
            identity: "two".into(),
            port_gen: 4,
        };
        let _other = leases
            .try_acquire_device(different, Op::DeviceAction)
            .unwrap();
        drop(guard);
        let _reconnected = leases
            .try_acquire_device(reconnected, Op::DeviceAction)
            .unwrap();
    }

    #[test]
    fn wireless_and_direct_serial_leases_exclude_each_other_for_same_physical_tracker() {
        let leases = DeviceOperationCoordinator::new();
        let radio = wireless("A", "AA:BB:CC:DD:EE:FF");
        let direct = FrozenTrackerTarget::DirectSerial {
            port_id: "COM3".into(),
            port_gen: 1,
            identity: "AA:BB:CC:DD:EE:FF".into(),
        };
        let direct_lower = FrozenTrackerTarget::DirectSerial {
            port_id: "COM3".into(),
            port_gen: 2,
            identity: "aa:bb:cc:dd:ee:ff".into(),
        };
        let other_direct = FrozenTrackerTarget::DirectSerial {
            port_id: "COM4".into(),
            port_gen: 1,
            identity: "11:22:33:44:55:66".into(),
        };

        for op in [Op::WirelessCalibration, Op::WirelessOta] {
            let held = leases.try_acquire_tracker(&radio, op).unwrap();
            for usb in [&direct, &direct_lower] {
                assert_eq!(
                    leases
                        .try_acquire_tracker(usb, Op::WiredCalibration)
                        .unwrap_err(),
                    DeviceActionError::Busy { operation: op }
                );
                for custom in [
                    CustomCommandLease::SharedRead,
                    CustomCommandLease::ExclusiveControl,
                    CustomCommandLease::ExclusiveSession,
                ] {
                    assert_eq!(
                        leases.try_acquire_tracker_custom(usb, custom).unwrap_err(),
                        DeviceActionError::Busy { operation: op }
                    );
                }
            }
            let _unrelated = leases
                .try_acquire_tracker(&other_direct, Op::WiredCalibration)
                .unwrap();
            drop(held);
        }

        // Reverse direction: direct USB lease excludes wireless operations on the same tracker.
        let held = leases
            .try_acquire_tracker(&direct, Op::WiredCalibration)
            .unwrap();
        assert_eq!(
            leases
                .try_acquire_tracker(&radio, Op::WirelessCalibration)
                .unwrap_err(),
            DeviceActionError::Busy {
                operation: Op::WiredCalibration
            }
        );
        assert_eq!(
            leases
                .try_acquire_tracker(&radio, Op::WirelessOta)
                .unwrap_err(),
            DeviceActionError::Busy {
                operation: Op::WiredCalibration
            }
        );
        for custom in [
            CustomCommandLease::SharedRead,
            CustomCommandLease::ExclusiveControl,
            CustomCommandLease::ExclusiveSession,
        ] {
            assert_eq!(
                leases
                    .try_acquire_tracker_custom(&radio, custom)
                    .unwrap_err(),
                DeviceActionError::Busy {
                    operation: Op::WiredCalibration
                }
            );
        }
        let unrelated_radio = leases
            .try_acquire_tracker(&wireless("A", "11:22:33:44:55:66"), Op::DeviceAction)
            .unwrap();
        drop((held, unrelated_radio));

        // SharedRead coexists across wireless and direct routes for the same physical tracker,
        // while blocking ExclusiveControl on either route.
        let shared_radio = leases
            .try_acquire_tracker_custom(&radio, CustomCommandLease::SharedRead)
            .unwrap();
        let shared_direct = leases
            .try_acquire_tracker_custom(&direct, CustomCommandLease::SharedRead)
            .unwrap();
        assert_eq!(
            leases
                .try_acquire_tracker_custom(&direct, CustomCommandLease::ExclusiveControl)
                .unwrap_err(),
            DeviceActionError::Busy {
                operation: Op::DeviceAction
            }
        );
        assert_eq!(
            leases
                .try_acquire_tracker_custom(&radio, CustomCommandLease::ExclusiveControl)
                .unwrap_err(),
            DeviceActionError::Busy {
                operation: Op::DeviceAction
            }
        );
        drop((shared_radio, shared_direct));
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
                            .acquire(Some("A".into()), None, next, false, until - before)
                            .unwrap_err(),
                        DeviceActionError::AbortCooldown { remaining_ms }
                    );
                }
            }
            for next in ota {
                let _guard = leases
                    .acquire(Some("A".into()), None, next, false, until)
                    .unwrap();
            }
            assert_eq!(leases.abort_cooldown_until("A"), None);
        }
    }

    #[test]
    fn shared_read_coexists_with_shared_read_but_excludes_and_yields_to_exclusive_leases() {
        let leases = DeviceOperationCoordinator::new();
        let tracker_a1 = wireless("A", "one");
        let tracker_a2 = wireless("A", "two");
        let tracker_b1 = wireless("B", "one");

        // Multiple SharedRead leases coexist across overlapping receiver and tracker keys.
        let r1 = leases
            .try_acquire_receiver_custom("A", CustomCommandLease::SharedRead)
            .unwrap();
        let r2 = leases
            .try_acquire_receiver_custom("A", CustomCommandLease::SharedRead)
            .unwrap();
        let t1 = leases
            .try_acquire_tracker_custom(&tracker_a1, CustomCommandLease::SharedRead)
            .unwrap();
        let t2 = leases
            .try_acquire_tracker_custom(&tracker_a2, CustomCommandLease::SharedRead)
            .unwrap();

        // Any exclusive lease on overlapping receiver or device keys is blocked by SharedRead.
        assert_eq!(
            leases
                .try_acquire_receiver_custom("A", CustomCommandLease::ExclusiveControl)
                .unwrap_err(),
            DeviceActionError::Busy {
                operation: Op::DeviceAction,
            }
        );
        assert_eq!(
            leases
                .try_acquire_receiver_custom("A", CustomCommandLease::ExclusiveSession)
                .unwrap_err(),
            DeviceActionError::Busy {
                operation: Op::DeviceAction,
            }
        );
        assert_eq!(
            leases
                .try_acquire_tracker_custom(&tracker_a1, CustomCommandLease::ExclusiveControl)
                .unwrap_err(),
            DeviceActionError::Busy {
                operation: Op::DeviceAction,
            }
        );
        assert_eq!(
            leases
                .try_acquire_tracker(&tracker_b1, Op::DeviceAction)
                .unwrap_err(),
            DeviceActionError::Busy {
                operation: Op::DeviceAction,
            }
        );
        assert_eq!(
            leases
                .try_acquire_receiver("A", Op::WirelessOta)
                .unwrap_err(),
            DeviceActionError::Busy {
                operation: Op::DeviceAction,
            }
        );

        // Non-overlapping keys remain free.
        let _other = leases
            .try_acquire_tracker_custom(
                &wireless("B", "three"),
                CustomCommandLease::ExclusiveControl,
            )
            .unwrap();

        // Dropping only some shared leases still blocks exclusive access until all drop.
        drop((r1, t1, t2));
        assert_eq!(
            leases
                .try_acquire_receiver_custom("A", CustomCommandLease::ExclusiveControl)
                .unwrap_err(),
            DeviceActionError::Busy {
                operation: Op::DeviceAction,
            }
        );
        drop(r2);

        // Active OTA / calibration blocks both SharedRead and ExclusiveControl with its operation.
        for op in [Op::WirelessOta, Op::WirelessCalibration] {
            let held = leases.try_acquire_tracker(&tracker_a1, op).unwrap();
            for custom in [
                CustomCommandLease::SharedRead,
                CustomCommandLease::ExclusiveControl,
                CustomCommandLease::ExclusiveSession,
            ] {
                assert_eq!(
                    leases.try_acquire_receiver_custom("A", custom).unwrap_err(),
                    DeviceActionError::Busy { operation: op }
                );
                assert_eq!(
                    leases
                        .try_acquire_tracker_custom(&tracker_a1, custom)
                        .unwrap_err(),
                    DeviceActionError::Busy { operation: op }
                );
                assert_eq!(
                    leases
                        .try_acquire_tracker_custom(&tracker_a2, custom)
                        .unwrap_err(),
                    DeviceActionError::Busy { operation: op }
                );
            }
            drop(held);
        }
    }

    #[test]
    fn custom_session_works_on_direct_serial_without_receiver_and_reports_custom_session() {
        let leases = DeviceOperationCoordinator::new();
        let direct = FrozenTrackerTarget::DirectSerial {
            port_id: "COM3".into(),
            port_gen: 7,
            identity: "usb-1".into(),
        };

        let session = leases
            .try_acquire_tracker_custom(&direct, CustomCommandLease::ExclusiveSession)
            .unwrap();
        assert_eq!(session.record_abort(), Err(DeviceActionError::Unsupported));
        assert_eq!(
            leases
                .try_acquire_tracker_custom(&direct, CustomCommandLease::SharedRead)
                .unwrap_err(),
            DeviceActionError::Busy {
                operation: Op::CustomSession,
            }
        );
        assert_eq!(
            leases
                .try_acquire_tracker(&direct, Op::WiredCalibration)
                .unwrap_err(),
            DeviceActionError::Busy {
                operation: Op::CustomSession,
            }
        );
        assert_eq!(
            leases
                .try_acquire_device_custom(direct.device_id(), CustomCommandLease::SharedRead)
                .unwrap_err(),
            DeviceActionError::Busy {
                operation: Op::CustomSession,
            }
        );
        drop(session);

        let shared_a = leases
            .try_acquire_tracker_custom(&direct, CustomCommandLease::SharedRead)
            .unwrap();
        let shared_b = leases
            .try_acquire_device_custom(direct.device_id(), CustomCommandLease::SharedRead)
            .unwrap();
        assert_eq!(
            leases
                .try_acquire_tracker_custom(&direct, CustomCommandLease::ExclusiveControl)
                .unwrap_err(),
            DeviceActionError::Busy {
                operation: Op::DeviceAction,
            }
        );
        drop((shared_a, shared_b));
        let _next = leases
            .try_acquire_tracker(&direct, Op::WiredCalibration)
            .unwrap();
    }

    #[test]
    fn hid_prefixed_wireless_and_bare_or_aliased_usb_serials_exclude_each_other() {
        let leases = DeviceOperationCoordinator::new();
        let radio = wireless("A", "hid:010203040506");
        let direct_bare = FrozenTrackerTarget::DirectSerial {
            port_id: "COM3".into(),
            port_gen: 1,
            identity: "010203040506".into(),
        };
        let direct_lower = FrozenTrackerTarget::DirectSerial {
            port_id: "COM3".into(),
            port_gen: 2,
            identity: "010203040506".to_ascii_lowercase().into(),
        };
        let direct_alias = FrozenTrackerTarget::DirectSerial {
            port_id: "COM4".into(),
            port_gen: 1,
            identity: "USB-SERIAL-42".into(),
        };
        let unrelated = FrozenTrackerTarget::DirectSerial {
            port_id: "COM5".into(),
            port_gen: 1,
            identity: "AABBCCDDEEFF".into(),
        };

        // Bare hex USB serial matches hid:<hex> without explicit alias registration.
        for op in [Op::WirelessCalibration, Op::WirelessOta] {
            let held = leases.try_acquire_tracker(&radio, op).unwrap();
            for usb in [&direct_bare, &direct_lower] {
                assert_eq!(
                    leases
                        .try_acquire_tracker_custom(usb, CustomCommandLease::SharedRead)
                        .unwrap_err(),
                    DeviceActionError::Busy { operation: op }
                );
                assert_eq!(
                    leases
                        .try_acquire_tracker(usb, Op::WiredCalibration)
                        .unwrap_err(),
                    DeviceActionError::Busy { operation: op }
                );
            }
            let _free = leases
                .try_acquire_tracker(&unrelated, Op::WiredCalibration)
                .unwrap();
            drop(held);
        }

        // Reverse: bare USB calibration excludes hid:<hex> wireless custom & OTA.
        let wired = leases
            .try_acquire_tracker(&direct_bare, Op::WiredCalibration)
            .unwrap();
        assert_eq!(
            leases
                .try_acquire_tracker_custom(&radio, CustomCommandLease::SharedRead)
                .unwrap_err(),
            DeviceActionError::Busy {
                operation: Op::WiredCalibration,
            }
        );
        assert_eq!(
            leases
                .try_acquire_tracker(&radio, Op::WirelessOta)
                .unwrap_err(),
            DeviceActionError::Busy {
                operation: Op::WiredCalibration,
            }
        );
        drop(wired);

        // Distinct USB serial associated via canonical alias excludes in both directions,
        // even if the lease was acquired before the alias was registered.
        let held = leases.try_acquire_tracker(&radio, Op::WirelessOta).unwrap();
        leases.associate_tracker_identity("USB-SERIAL-42", "hid:010203040506");
        assert_eq!(
            leases
                .try_acquire_tracker_custom(&direct_alias, CustomCommandLease::SharedRead)
                .unwrap_err(),
            DeviceActionError::Busy {
                operation: Op::WirelessOta,
            }
        );
        assert_eq!(
            leases
                .try_acquire_tracker(&direct_alias, Op::WiredCalibration)
                .unwrap_err(),
            DeviceActionError::Busy {
                operation: Op::WirelessOta,
            }
        );
        drop(held);

        let wired_alias = leases
            .try_acquire_tracker(&direct_alias, Op::WiredCalibration)
            .unwrap();
        assert_eq!(
            leases
                .try_acquire_tracker_custom(&radio, CustomCommandLease::SharedRead)
                .unwrap_err(),
            DeviceActionError::Busy {
                operation: Op::WiredCalibration,
            }
        );
        assert_eq!(
            leases
                .try_acquire_tracker_custom(&radio, CustomCommandLease::ExclusiveControl)
                .unwrap_err(),
            DeviceActionError::Busy {
                operation: Op::WiredCalibration,
            }
        );
        assert_eq!(
            leases
                .try_acquire_tracker(&radio, Op::WirelessCalibration)
                .unwrap_err(),
            DeviceActionError::Busy {
                operation: Op::WiredCalibration,
            }
        );
        drop(wired_alias);
    }
}
