use dangofbt_domain::{HardwareTrackerId, TrackerIdentity};
use dangofbt_host_core::{
    CapabilityAvailability, ChannelStateSnapshot, ChannelSupport, DeviceManagementSnapshot,
    FrozenTrackerTarget, HidTapBridge, HidTapDevice, PairingCapability, ProtocolFamily,
    ReceiverCapabilities, ReceiverManagementSnapshot, TrackerCapabilities,
    TrackerManagementSnapshot, UntrackedDeviceSnapshot,
};
use dangofbt_protocol::FirmwareInfo;
use dangofbt_state::TrackerSummary;
use dangofbt_transport_slimenrf::{PairedSlotInfo, ReceiverControlSnapshot};

use super::radio::{persistent_id, wireless_target};
use super::{SlimeNrfProvider, tracker_snapshot};
use crate::calibration::DirectTracker;
use crate::firmware::esb_ota::{receiver_update_support, supports_tracker_esb_ota};

pub(super) const MAX_SLOTS: u8 = 16;

pub(super) fn direct_hid(route: &ReceiverControlSnapshot) -> bool {
    route.is_direct_tracker()
}

pub(super) fn receiver_capabilities(
    route: &ReceiverControlSnapshot,
    (hid_console, cdc_serial): (bool, bool),
    firmware: Option<&FirmwareInfo>,
) -> ReceiverCapabilities {
    let channels = ChannelSupport {
        main_hid_out: !route.input_only && route.protocol_version.is_some(),
        hid_console,
        cdc_serial,
        remote_forwarded: route.remote_forwarded,
    };
    if route.protocol_version == Some(3) {
        return ReceiverCapabilities::slime_nrf_v3(channels);
    }
    if route.input_only || route.protocol_version != Some(2) {
        return ReceiverCapabilities::slime_nrf_legacy(channels);
    }
    let mut caps = if route.binary_cmd_supported == Some(true) {
        let mut custom = ReceiverCapabilities::slime_nrf_custom(channels, MAX_SLOTS);
        custom.tracker_events = route.tracker_events_supported;
        custom
    } else {
        ReceiverCapabilities::slime_nrf_legacy(channels)
    };
    caps.firmware_update = receiver_update_support(firmware);
    caps
}

fn radio_id(row: &TrackerSummary) -> Option<&HardwareTrackerId> {
    match &row.identity {
        TrackerIdentity::Persistent(
            id @ (HardwareTrackerId::HidRadio { .. } | HardwareTrackerId::HidRadioV3 { .. }),
        ) => Some(id),
        _ => None,
    }
}

fn paired_slot(route: &ReceiverControlSnapshot, id: &HardwareTrackerId) -> Option<PairedSlotInfo> {
    let HardwareTrackerId::HidRadio { wireless_addr } = id else {
        return None;
    };
    route
        .paired_trackers
        .iter()
        .find(|p| p.rf_addr == *wireless_addr)
        .copied()
}

fn direct_target(tracker: &DirectTracker) -> FrozenTrackerTarget {
    FrozenTrackerTarget::DirectSerial {
        port_id: tracker.port_id.clone(),
        port_gen: tracker.port_gen,
        identity: tracker.identity.clone(),
    }
}

fn usb_capabilities(
    serial: &str,
    port: Option<&DirectTracker>,
    has_mag: bool,
) -> TrackerCapabilities {
    if let Some(port) = port {
        return TrackerCapabilities::slime_nrf_usb_direct(port.port_id.clone(), port.has_mag);
    }
    // The direct HID interface only streams input. A CDC association supplies the command route.
    let mut caps = TrackerCapabilities::slime_nrf_usb_direct(serial, has_mag);
    let cal = &mut caps.calibrations;
    for feature in [
        &mut cal.zro,
        &mut cal.accel_18pose,
        &mut cal.gyro_sens_auto,
        &mut cal.gyro_sens_manual,
        &mut cal.mag_cal,
        &mut cal.mag_toggle,
        &mut cal.mag_online,
        &mut cal.tcal_settings,
        &mut cal.tcal_heat,
        &mut cal.tcal_dump_chart,
    ] {
        if *feature == CapabilityAvailability::Available {
            *feature = CapabilityAvailability::RequiresDesktopConsole;
        }
    }
    caps.enter_dfu.uf2 = false;
    caps.debug = Default::default();
    caps
}

impl SlimeNrfProvider {
    pub(super) fn inventory(&self) -> DeviceManagementSnapshot {
        let devices = self
            .tap
            .as_ref()
            .map_or_else(Vec::new, HidTapBridge::devices);
        self.inventory_with_devices(&devices)
    }

    pub(super) fn inventory_with_devices(
        &self,
        tap_devices: &[HidTapDevice],
    ) -> DeviceManagementSnapshot {
        let overview = (self.overview)();
        let mut ports = self
            .direct
            .as_ref()
            .map_or_else(Vec::new, |console| console.trackers());
        let routes = self.radio.snapshots();
        let announced_id = |route: &ReceiverControlSnapshot| {
            tap_devices
                .iter()
                .find(|device| device.serial == route.serial)
                .and_then(|device| device.dongle.as_deref())
        };
        let mut inventory = DeviceManagementSnapshot::default();
        self.receivers
            .lock()
            .expect("receiver state poisoned")
            .retain_connections(&routes);
        for route in routes.iter().filter(|r| !direct_hid(r)) {
            let serial = &route.serial;
            let announced = announced_id(route);
            let id = announced.unwrap_or(serial);
            let engine = overview.dongles.iter().find(|d| d.id.0.as_ref() == id);
            let dongle_id =
                (announced.is_some() || engine.is_some() || route.protocol_version == Some(2))
                    .then(|| id.into());
            let firmware = self.firmware.as_ref().and_then(|read| read(serial, None));
            let capabilities =
                receiver_capabilities(route, self.consoles.channels(serial), firmware.as_ref());
            let firmware_version = firmware
                .map(|info| info.firmware_version.into_boxed_str())
                .or_else(|| {
                    engine
                        .filter(|d| !d.hardware.firmware.is_empty())
                        .map(|d| d.hardware.firmware.clone())
                });
            let (auto_channel, rssi_scan) = self.consoles.snapshot(serial);
            let (pairing, last_paired, current_channel) = self
                .receivers
                .lock()
                .expect("receiver state poisoned")
                .observe(route);
            inventory.receivers.push(ReceiverManagementSnapshot {
                serial: serial.as_ref().into(),
                dongle_id,
                paired_slot_count: matches!(
                    capabilities.pairing,
                    PairingCapability::FullBinary { .. }
                )
                .then(|| u8::try_from(route.paired_trackers.len()).unwrap_or(u8::MAX)),
                last_paired,
                online: true,
                firmware_version,
                capabilities,
                pairing,
                channel: ChannelStateSnapshot {
                    current_channel,
                    auto_channel,
                    online_trackers: 0,
                },
                rssi_scan,
            });
        }

        for row in &overview.trackers {
            let Some(id) = radio_id(row) else { continue };
            let persistent_id = id.to_string().into_boxed_str();
            let reported = row.dongle_id.as_ref().map(|d| d.0.as_ref());
            let route = if let Some(serial) = reported {
                routes.iter().find(|route| {
                    announced_id(route) == Some(serial) || route.serial.as_ref() == serial
                })
            } else {
                // A duplicated registration without an owner is not a safe command route.
                let mut matching = routes
                    .iter()
                    .filter(|route| paired_slot(route, id).is_some());
                matching.next().filter(|_| matching.next().is_none())
            };
            let has_mag = row.hardware.as_ref().is_some_and(|h| h.has_mag);
            let port = ports
                .iter()
                .position(|port| {
                    port.identity.eq_ignore_ascii_case(&persistent_id)
                        || route.is_some_and(|r| {
                            direct_hid(r) && port.identity.eq_ignore_ascii_case(&r.serial)
                        })
                })
                .map(|index| ports.remove(index));
            if port.is_some() || route.is_some_and(direct_hid) {
                let caps = usb_capabilities(
                    route.map_or(&*persistent_id, |r| &r.serial),
                    port.as_ref(),
                    has_mag,
                );
                inventory.trackers.push(tracker_snapshot(
                    row,
                    persistent_id,
                    caps,
                    port.as_ref().map(direct_target),
                ));
                continue;
            }
            let paired = route.and_then(|r| paired_slot(r, id));
            let slot = paired
                .map(|p| p.slot)
                .or_else(|| row.hardware.as_ref()?.pairing_id);
            let mut receiver = route.and_then(|r| {
                inventory
                    .receivers
                    .iter_mut()
                    .find(|rx| rx.serial.as_ref() == r.serial.as_ref())
            });
            if row.status.is_present()
                && let Some(rx) = receiver.as_mut()
            {
                rx.channel.online_trackers = rx.channel.online_trackers.saturating_add(1);
            }
            let Some((serial, slot)) = route.map(|r| r.serial.as_ref()).or(reported).zip(slot)
            else {
                inventory.trackers.push(tracker_snapshot(
                    row,
                    persistent_id,
                    TrackerCapabilities::external("slimenrf"),
                    None,
                ));
                continue;
            };
            let offline;
            let caps = if let Some(rx) = receiver {
                &rx.capabilities
            } else {
                offline = match id {
                    HardwareTrackerId::HidRadioV3 { .. } => {
                        ReceiverCapabilities::slime_nrf_v3(ChannelSupport::default())
                    }
                    _ => ReceiverCapabilities::slime_nrf_legacy(ChannelSupport::default()),
                };
                &offline
            };
            let mut tracker = tracker_snapshot(
                row,
                persistent_id,
                TrackerCapabilities::wireless(caps, serial, slot, has_mag),
                None,
            );
            if let Some((route, paired)) = route.zip(paired) {
                self.attach_target(&mut tracker, route, paired);
            }
            inventory.trackers.push(tracker);
        }

        // The receiver can register a slot before the engine publishes its first overview row.
        for route in &routes {
            for &paired in &route.paired_trackers {
                let id = persistent_id(paired.rf_addr);
                if inventory.trackers.iter().any(|row| row.persistent_id == id) {
                    continue;
                }
                let serial = &route.serial;
                let mut target = None;
                let caps = if direct_hid(route) {
                    let port = ports
                        .iter()
                        .position(|p| {
                            p.identity.eq_ignore_ascii_case(serial)
                                || p.identity.eq_ignore_ascii_case(&id)
                        })
                        .map(|index| ports.remove(index));
                    target = port.as_ref().map(direct_target);
                    usb_capabilities(serial, port.as_ref(), false)
                } else {
                    let Some(receiver) = inventory
                        .receivers
                        .iter()
                        .find(|rx| rx.serial.as_ref() == serial.as_ref())
                    else {
                        continue;
                    };
                    TrackerCapabilities::wireless(
                        &receiver.capabilities,
                        serial.as_ref(),
                        paired.slot,
                        false,
                    )
                };
                let mut tracker = TrackerManagementSnapshot {
                    persistent_id: id,
                    online: false,
                    firmware_version: None,
                    battery_pct: None,
                    rssi_dbm: None,
                    mag_enabled: None,
                    capabilities: caps,
                    target,
                };
                self.attach_target(&mut tracker, route, paired);
                inventory.trackers.push(tracker);
            }
        }
        inventory.untracked_devices = ports
            .into_iter()
            .map(|port| UntrackedDeviceSnapshot::WiredUsbTracker {
                capabilities: Box::new(TrackerCapabilities::slime_nrf_usb_direct(
                    port.port_id.clone(),
                    port.has_mag,
                )),
                port_id: port.port_id,
                port_gen: port.port_gen,
                identity: port.identity,
            })
            .collect();
        inventory
    }

    fn attach_target(
        &self,
        tracker: &mut TrackerManagementSnapshot,
        route: &ReceiverControlSnapshot,
        paired: PairedSlotInfo,
    ) {
        if route.protocol_version != Some(2) || route.input_only || direct_hid(route) {
            return;
        }
        let serial = &route.serial;
        if tracker.capabilities.family == ProtocolFamily::SlimeNrfCustom {
            tracker.target = Some(wireless_target(serial, paired));
        }
        if let Some(info) = self
            .firmware
            .as_ref()
            .and_then(|read| read(serial, Some((paired.slot, paired.rf_addr))))
        {
            let update = &mut tracker.capabilities.firmware_update;
            (update.esb_app, update.esb_bootloader) = supports_tracker_esb_ota(&info);
            tracker.firmware_version = Some(info.firmware_version.into());
        }
    }
}
