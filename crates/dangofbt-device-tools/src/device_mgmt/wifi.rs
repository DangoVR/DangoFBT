use std::{collections::BTreeMap, fmt, net::IpAddr};

use dangofbt_domain::{
    Command, CommandError, CommandReceipt, EphemeralOrigin, HardwareTrackerId, TrackerIdentity,
};
use dangofbt_host_core::device_mgmt::{
    CapabilityAvailability, DeviceAction, DeviceActionError, DeviceActionOutcome,
    DeviceManagementProvider, DeviceManagementSnapshot, DeviceOperation,
    DeviceOperationCoordinator, FrozenTrackerTarget, ManagedDeviceId, TrackerAction,
    TrackerCapabilities, TrackerManagementSnapshot,
};
use dangofbt_state::TrackerSummary;

use super::{OverviewReader, tracker_snapshot};

type Peers = BTreeMap<Box<str>, IpAddr>;

pub struct EspWifiProvider {
    overview: OverviewReader,
    peers: Box<dyn Fn() -> Peers + Send + Sync>,
    command: Box<dyn Fn(Command) -> Result<CommandReceipt, CommandError> + Send + Sync>,
}

impl fmt::Debug for EspWifiProvider {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("EspWifiProvider").finish_non_exhaustive()
    }
}

impl EspWifiProvider {
    /// Read the live UDP peer table once per inspection. The command callback waits for
    /// the solver's receipt so the lease covers application, not just queue admission.
    pub fn new(
        overview: OverviewReader,
        peers: impl Fn() -> BTreeMap<Box<str>, IpAddr> + Send + Sync + 'static,
        command: impl Fn(Command) -> Result<CommandReceipt, CommandError> + Send + Sync + 'static,
    ) -> Self {
        Self {
            overview,
            peers: Box::new(peers),
            command: Box::new(command),
        }
    }
}

fn peer_host(peers: &Peers, device: &str) -> Box<str> {
    // An empty host freezes the absence of a route for host-only Forget.
    peers
        .get(device)
        .or_else(|| {
            peers
                .iter()
                .find(|(key, _)| key.eq_ignore_ascii_case(device))
                .map(|(_, ip)| ip)
        })
        .map(|ip| ip.to_string().into_boxed_str())
        .unwrap_or_default()
}

fn has_mag(row: &TrackerSummary) -> bool {
    row.hardware.as_ref().is_some_and(|hw| hw.has_mag)
}

fn inspect_tracker(row: &TrackerSummary, peers: &Peers) -> Option<TrackerManagementSnapshot> {
    let (id, source) = match &row.identity {
        TrackerIdentity::Persistent(
            id @ HardwareTrackerId::Udp {
                device_mac_or_host, ..
            },
        ) => {
            let id = id.to_string().into_boxed_str();
            let host = peer_host(peers, device_mac_or_host);
            let online = row.status.is_present() && !host.is_empty();
            let mut capabilities =
                TrackerCapabilities::esp_wifi(host.clone(), online && has_mag(row));
            let blocked = if !online {
                Some("No live UDP connection")
            } else {
                match row.battery_pct {
                    Some(0.2..=1.0) => None,
                    Some(0.0..0.2) => Some("OTA requires at least 20% battery"),
                    _ => Some("Battery level unknown"),
                }
            };
            if let Some(reason) = blocked {
                capabilities.firmware_update.esp_arduino_ota =
                    CapabilityAvailability::BlockedByPolicy {
                        reason: reason.into(),
                    };
            }
            let target = FrozenTrackerTarget::WifiUdp {
                device_id: id.clone(),
                host,
            };
            return Some(tracker_snapshot(row, id, capabilities, Some(target)));
        }
        TrackerIdentity::Persistent(id @ HardwareTrackerId::Driver { .. }) => {
            (id.to_string(), "driver")
        }
        TrackerIdentity::Persistent(id @ HardwareTrackerId::External { scheme, .. }) => {
            (id.to_string(), scheme.as_ref())
        }
        TrackerIdentity::Ephemeral { origin, name } => {
            let source = match origin {
                EphemeralOrigin::VrChatOsc => "vrchat-osc",
                EphemeralOrigin::Vmc => "vmc",
                EphemeralOrigin::SessionOnlyHardware => return None,
            };
            (format!("ephemeral:{source}:{name}"), source)
        }
        TrackerIdentity::Persistent(
            HardwareTrackerId::HidRadio { .. } | HardwareTrackerId::HidRadioV3 { .. },
        ) => return None,
    };
    Some(tracker_snapshot(
        row,
        id.into_boxed_str(),
        TrackerCapabilities::external(source),
        None,
    ))
}

impl DeviceManagementProvider for EspWifiProvider {
    fn name(&self) -> &str {
        "esp-wifi"
    }

    fn inspect(&self) -> Result<DeviceManagementSnapshot, DeviceActionError> {
        let overview = (self.overview)();
        let peers = (self.peers)();
        Ok(DeviceManagementSnapshot {
            trackers: overview
                .trackers
                .iter()
                .filter_map(|row| inspect_tracker(row, &peers))
                .collect(),
            ..Default::default()
        })
    }

    fn execute(
        &self,
        coordinator: &DeviceOperationCoordinator,
        action: DeviceAction,
    ) -> Result<DeviceActionOutcome, DeviceActionError> {
        let DeviceAction::Tracker { target, action } = action else {
            return Err(DeviceActionError::Unsupported);
        };
        let FrozenTrackerTarget::WifiUdp { device_id, host } = &target else {
            return Err(DeviceActionError::Unsupported);
        };
        let _lease = match &action {
            TrackerAction::Custom { lease, .. } => {
                coordinator.try_acquire_tracker_custom(&target, *lease)?
            }
            _ => coordinator.try_acquire_tracker(&target, DeviceOperation::DeviceAction)?,
        };
        let id: HardwareTrackerId = device_id
            .parse()
            .map_err(|_| DeviceActionError::TargetChanged)?;
        let HardwareTrackerId::Udp {
            device_mac_or_host: device,
            ..
        } = &id
        else {
            return Err(DeviceActionError::TargetChanged);
        };
        let overview = (self.overview)();
        let row = overview.trackers.iter().find(|row| matches!(&row.identity, TrackerIdentity::Persistent(current) if current == &id)).ok_or(DeviceActionError::TargetChanged)?;

        // Forget removes every sensor on this device, even when selected from one row.
        let mut siblings = Vec::new();
        if action == TrackerAction::Forget {
            for other in &overview.trackers {
                if let TrackerIdentity::Persistent(
                    id @ HardwareTrackerId::Udp {
                        device_mac_or_host, ..
                    },
                ) = &other.identity
                    && other.identity != row.identity
                    && device_mac_or_host.eq_ignore_ascii_case(device)
                {
                    siblings.push(coordinator.try_acquire_device(
                        ManagedDeviceId::Tracker {
                            persistent_id: id.to_string().into(),
                        },
                        DeviceOperation::DeviceAction,
                    )?);
                }
            }
        }
        target.verify(&FrozenTrackerTarget::WifiUdp {
            device_id: id.to_string().into(),
            host: peer_host(&(self.peers)(), device),
        })?;
        let command = match action {
            TrackerAction::Forget => Command::ForgetWifiDevice {
                mac_or_host: device.clone(),
            },
            TrackerAction::SetMagnetometer { enabled } if has_mag(row) => {
                if !row.status.is_present() || host.is_empty() {
                    return Err(DeviceActionError::NotConnected);
                }
                Command::SetTrackerMagnetometer {
                    id: device_id.clone(),
                    enabled,
                }
            }
            _ => return Err(DeviceActionError::Unsupported),
        };
        match (self.command)(command) {
            Ok(CommandReceipt::JobStarted { .. }) => Ok(DeviceActionOutcome::Accepted),
            Ok(_) => Ok(DeviceActionOutcome::Complete),
            Err(CommandError::NotFound) => Err(DeviceActionError::TargetChanged),
            Err(error) => Err(DeviceActionError::Rejected {
                reason: error.to_string().into(),
            }),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};

    use dangofbt_domain::{ActiveStatus, Revision, TrackerHardwareMeta, TrackerStatus};
    use dangofbt_state::OverviewSnapshot;

    use super::*;
    use crate::device_mgmt::overview;

    const DEVICE: &str = "AA:BB:CC:DD:EE:FF";
    const ID: &str = "udp:AA:BB:CC:DD:EE:FF:1";
    const IP: &str = "192.0.2.1";

    fn persistent(id: &str) -> TrackerIdentity {
        TrackerIdentity::Persistent(id.parse().unwrap())
    }

    fn peers() -> Peers {
        Peers::from([(DEVICE.to_ascii_lowercase().into(), IP.parse().unwrap())])
    }

    fn connected() -> OverviewSnapshot {
        let mut snapshot = overview([persistent(ID)]);
        let row = &mut snapshot.trackers[0];
        row.status = TrackerStatus::Active(ActiveStatus::Ok);
        row.hardware = Some(Arc::new(TrackerHardwareMeta {
            has_mag: true,
            ..Default::default()
        }));
        row.battery_pct = Some(0.2);
        snapshot
    }

    fn request(target: &FrozenTrackerTarget, action: TrackerAction) -> DeviceAction {
        DeviceAction::Tracker {
            target: target.clone(),
            action,
        }
    }

    fn wifi() -> FrozenTrackerTarget {
        FrozenTrackerTarget::WifiUdp {
            device_id: ID.into(),
            host: IP.into(),
        }
    }

    #[test]
    fn ota_checks_unrounded_charge_and_requires_both_liveness_signals() {
        use CapabilityAvailability::{Available, BlockedByPolicy};
        let mut snapshot = connected();
        let row = &mut snapshot.trackers[0];
        let peers = peers();
        let wifi_row = inspect_tracker(row, &peers).unwrap();
        assert_eq!(wifi_row.target, Some(wifi()));
        assert_eq!(
            wifi_row.capabilities,
            TrackerCapabilities::esp_wifi(IP, true)
        );
        for (charge, allowed) in [
            (None, false),
            (Some(0.1999), false),
            (Some(0.2), true),
            (Some(1.0), true),
            (Some(20.0), false),
        ] {
            row.battery_pct = charge;
            let ota = inspect_tracker(row, &peers)
                .unwrap()
                .capabilities
                .firmware_update
                .esp_arduino_ota;
            if allowed {
                assert_eq!(ota, Available);
            } else {
                assert!(matches!(ota, BlockedByPolicy { .. }));
            }
        }
        row.battery_pct = Some(0.9);
        let missing = inspect_tracker(row, &Peers::new()).unwrap();
        row.status = TrackerStatus::Disconnected;
        let offline = inspect_tracker(row, &peers).unwrap();
        for caps in [missing.capabilities, offline.capabilities] {
            assert!(matches!(
                caps.firmware_update.esp_arduino_ota,
                BlockedByPolicy { .. }
            ));
            assert_ne!(caps.calibrations.mag_toggle, Available);
            assert!(caps.wifi_provisioning && caps.forget);
        }
    }

    #[test]
    fn host_receives_sensor_id_for_mag_and_device_id_for_forget_under_lease() {
        let coordinator = DeviceOperationCoordinator::new();
        let during = coordinator.clone();
        let provider = EspWifiProvider::new(Arc::new(connected), peers, move |command| {
            assert!(matches!(
                during.try_acquire_tracker(&wifi(), DeviceOperation::DeviceFirmwareUpdate),
                Err(DeviceActionError::Busy {
                    operation: DeviceOperation::DeviceAction
                })
            ));
            match command {
                Command::SetTrackerMagnetometer { id, enabled: false } => {
                    assert_eq!(&*id, ID);
                    Ok(CommandReceipt::Applied {
                        accepted_rev: Revision(1),
                    })
                }
                Command::ForgetWifiDevice { mac_or_host } => {
                    assert_eq!(&*mac_or_host, DEVICE);
                    Err(CommandError::NotFound)
                }
                other => panic!("unexpected command: {other:?}"),
            }
        });
        let target = provider
            .inspect()
            .unwrap()
            .trackers
            .remove(0)
            .target
            .unwrap();
        assert_eq!(
            provider.execute(
                &coordinator,
                request(&target, TrackerAction::SetMagnetometer { enabled: false })
            ),
            Ok(DeviceActionOutcome::Complete)
        );
        assert_eq!(
            provider.execute(&coordinator, request(&target, TrackerAction::Forget)),
            Err(DeviceActionError::TargetChanged)
        );
    }

    #[test]
    fn offline_forget_cannot_follow_a_new_peer_or_reuse_an_old_address() {
        let live = Arc::new(Mutex::new(Peers::new()));
        let read = live.clone();
        let provider = EspWifiProvider::new(
            Arc::new(|| overview([persistent(ID)])),
            move || read.lock().unwrap().clone(),
            |command| {
                assert!(
                    matches!(command, Command::ForgetWifiDevice { mac_or_host } if &*mac_or_host == DEVICE)
                );
                Ok(CommandReceipt::Applied {
                    accepted_rev: Revision(1),
                })
            },
        );
        let coordinator = DeviceOperationCoordinator::new();
        let target = provider
            .inspect()
            .unwrap()
            .trackers
            .remove(0)
            .target
            .unwrap();
        let forget = |target: &FrozenTrackerTarget| {
            provider.execute(&coordinator, request(target, TrackerAction::Forget))
        };
        assert_eq!(forget(&target), Ok(DeviceActionOutcome::Complete));
        assert_eq!(forget(&wifi()), Err(DeviceActionError::TargetChanged));
        live.lock()
            .unwrap()
            .insert(DEVICE.into(), "192.0.2.2".parse().unwrap());
        assert_eq!(forget(&target), Err(DeviceActionError::TargetChanged));
        assert_eq!(forget(&wifi()), Err(DeviceActionError::TargetChanged));
    }

    #[test]
    fn sensor_and_peer_are_rechecked_before_mag_write() {
        let snapshot = Arc::new(Mutex::new(connected()));
        let read = snapshot.clone();
        let provider = EspWifiProvider::new(
            Arc::new(move || read.lock().unwrap().clone()),
            peers,
            |_| panic!("unexpected host write"),
        );
        let coordinator = DeviceOperationCoordinator::new();
        let execute = |action| provider.execute(&coordinator, request(&wifi(), action));
        for action in [
            TrackerAction::Identify,
            TrackerAction::Unpair,
            TrackerAction::Reboot,
            TrackerAction::SetMagnetometerAuto { enabled: true },
            TrackerAction::SetTestMode {
                enabled: true,
                tps: None,
            },
            TrackerAction::SetTdma { enabled: true },
            TrackerAction::Meow,
            TrackerAction::Custom {
                namespace: "slimenrf".into(),
                command: "capabilities".into(),
                lease: dangofbt_host_core::CustomCommandLease::SharedRead,
                payload: serde_json::Value::Null,
            },
            TrackerAction::Custom {
                namespace: "espwifi".into(),
                command: "ping".into(),
                lease: dangofbt_host_core::CustomCommandLease::ExclusiveControl,
                payload: serde_json::json!({}),
            },
        ] {
            assert_eq!(execute(action), Err(DeviceActionError::Unsupported));
        }
        let toggle = TrackerAction::SetMagnetometer { enabled: true };
        snapshot.lock().unwrap().trackers[0].status = TrackerStatus::Disconnected;
        assert_eq!(
            execute(toggle.clone()),
            Err(DeviceActionError::NotConnected)
        );
        let mut no_mag = connected();
        no_mag.trackers[0].hardware = Some(Arc::default());
        *snapshot.lock().unwrap() = no_mag;
        assert_eq!(
            provider.inspect().unwrap().trackers[0]
                .capabilities
                .calibrations
                .mag_toggle,
            CapabilityAvailability::Unsupported
        );
        assert_eq!(execute(toggle.clone()), Err(DeviceActionError::Unsupported));
        snapshot.lock().unwrap().trackers[0].identity = persistent("udp:AA:BB:CC:DD:EE:FF:0");
        assert_eq!(execute(toggle), Err(DeviceActionError::TargetChanged));
    }

    #[test]
    fn forget_respects_firmware_lease_on_another_sensor_of_the_same_board() {
        let sibling = "udp:AA:BB:CC:DD:EE:FF:0";
        let coordinator = DeviceOperationCoordinator::new();
        let _lease = coordinator
            .try_acquire_device(
                ManagedDeviceId::Tracker {
                    persistent_id: sibling.into(),
                },
                DeviceOperation::DeviceFirmwareUpdate,
            )
            .unwrap();
        let provider = EspWifiProvider::new(
            Arc::new(move || overview([persistent(ID), persistent(sibling)])),
            peers,
            |_| panic!("device busy"),
        );
        assert_eq!(
            provider.execute(&coordinator, request(&wifi(), TrackerAction::Forget)),
            Err(DeviceActionError::Busy {
                operation: DeviceOperation::DeviceFirmwareUpdate
            })
        );
        assert!(
            coordinator
                .try_acquire_tracker(&wifi(), DeviceOperation::DeviceAction)
                .is_ok()
        );
    }

    #[test]
    fn external_sources_are_distinct_read_only_rows_and_radio_rows_are_excluded() {
        let provider = EspWifiProvider::new(
            Arc::new(|| {
                let ephemeral = |origin| TrackerIdentity::Ephemeral {
                    origin,
                    name: "waist".into(),
                };
                overview([
                    persistent("driver:head"),
                    persistent("ext:custom:waist"),
                    ephemeral(EphemeralOrigin::VrChatOsc),
                    ephemeral(EphemeralOrigin::Vmc),
                    ephemeral(EphemeralOrigin::SessionOnlyHardware),
                    persistent("hid:001122334455"),
                    persistent("hid:0011223344556677"),
                ])
            }),
            Peers::new,
            |_| panic!("read-only source"),
        );
        let snapshot = provider.inspect().unwrap();
        assert_eq!(snapshot.trackers.len(), 4);
        for (id, source) in [
            ("driver:head", "driver"),
            ("ext:custom:waist", "custom"),
            ("ephemeral:vrchat-osc:waist", "vrchat-osc"),
            ("ephemeral:vmc:waist", "vmc"),
        ] {
            let row = snapshot
                .trackers
                .iter()
                .find(|row| &*row.persistent_id == id)
                .unwrap();
            assert_eq!(row.target, None);
            assert_eq!(row.capabilities, TrackerCapabilities::external(source));
        }
    }

    #[test]
    fn custom_commands_enforce_leases_and_target_verification_before_unsupported() {
        use dangofbt_host_core::CustomCommandLease;

        let snapshot = Arc::new(Mutex::new(connected()));
        let read_snapshot = Arc::clone(&snapshot);
        let live_peers = Arc::new(Mutex::new(peers()));
        let read_peers = Arc::clone(&live_peers);
        let provider = EspWifiProvider::new(
            Arc::new(move || read_snapshot.lock().unwrap().clone()),
            move || read_peers.lock().unwrap().clone(),
            |_| panic!("unexpected host write"),
        );
        let coordinator = DeviceOperationCoordinator::new();
        let custom = |target: &FrozenTrackerTarget, lease| {
            provider.execute(
                &coordinator,
                request(
                    target,
                    TrackerAction::Custom {
                        namespace: "slimenrf".into(),
                        command: "capabilities".into(),
                        lease,
                        payload: serde_json::Value::Null,
                    },
                ),
            )
        };

        // Active firmware update blocks every custom lease level before Unsupported.
        let ota = coordinator
            .try_acquire_tracker(&wifi(), DeviceOperation::DeviceFirmwareUpdate)
            .unwrap();
        for lease in [
            CustomCommandLease::SharedRead,
            CustomCommandLease::ExclusiveControl,
            CustomCommandLease::ExclusiveSession,
        ] {
            assert_eq!(
                custom(&wifi(), lease),
                Err(DeviceActionError::Busy {
                    operation: DeviceOperation::DeviceFirmwareUpdate,
                })
            );
        }
        drop(ota);

        // SharedRead coexists with SharedRead (reaching Unsupported) but blocks ExclusiveControl.
        let shared = coordinator
            .try_acquire_tracker_custom(&wifi(), CustomCommandLease::SharedRead)
            .unwrap();
        assert_eq!(
            custom(&wifi(), CustomCommandLease::SharedRead),
            Err(DeviceActionError::Unsupported)
        );
        assert_eq!(
            custom(&wifi(), CustomCommandLease::ExclusiveControl),
            Err(DeviceActionError::Busy {
                operation: DeviceOperation::DeviceAction,
            })
        );
        drop(shared);

        // Connected idle tracker rejects custom commands with Unsupported.
        assert_eq!(
            custom(&wifi(), CustomCommandLease::ExclusiveControl),
            Err(DeviceActionError::Unsupported)
        );

        // Stale peer address or missing tracker returns TargetChanged before Unsupported.
        live_peers.lock().unwrap().insert(
            DEVICE.to_ascii_lowercase().into(),
            "192.0.2.9".parse().unwrap(),
        );
        assert_eq!(
            custom(&wifi(), CustomCommandLease::SharedRead),
            Err(DeviceActionError::TargetChanged)
        );
        *live_peers.lock().unwrap() = peers();
        *snapshot.lock().unwrap() = overview([]);
        assert_eq!(
            custom(&wifi(), CustomCommandLease::SharedRead),
            Err(DeviceActionError::TargetChanged)
        );
    }
}
