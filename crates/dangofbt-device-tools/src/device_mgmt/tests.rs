use std::sync::{Arc, Mutex, mpsc};

use dangofbt_domain::{
    ActiveStatus, DongleId, HardwareTrackerId, TrackerHardwareMeta, TrackerIdentity, TrackerStatus,
};
use dangofbt_host_core::{
    BootloaderDeviceKind, CalibrationResetScope, CalibrationStage,
    CapabilityAvailability as Availability, ChannelCapability, ChannelScope, CustomCommandLease,
    DeviceAction, DeviceActionError as Error, DeviceActionOutcome as Outcome,
    DeviceManagementProvider, DeviceOperation, DeviceOperationCoordinator, FrozenTrackerTarget,
    HidTapDevice, PairingCapability, PairingSessionSnapshot, ProtocolFamily, ReceiverAction,
    ReceiverActions, ReceiverUpdateSupport, RemoteTrackerCommands, SensorCalibrationKind,
    TcalSetting, TrackerAction, TrackerDebugSupport, TrackerDfuMode, TrackerLinkKind, TrackerPower,
    TrackerResets, UntrackedDeviceSnapshot,
};
use dangofbt_protocol::FirmwareInfo;
use dangofbt_protocol::hid_cmd::{
    AckPayload, HidCmdAck, HidCmdStatus, HidCommand, ReceiverTarget, TrackerCommand, TrackerSlot,
};
use dangofbt_transport_slimenrf::{
    CommandReply, HidConsoleLogLevel, HidConsoleManager, HidConsoleTransport, PairedSlotInfo,
    ReceiverControlSnapshot, TrackerEvent,
};

use super::{
    DeviceManagementHub, EspWifiProvider, Radio, SlimeNrfProvider,
    inventory::receiver_capabilities, overview, radio::wireless_target,
};
use crate::calibration::{DirectConsole, DirectTracker};

const PAIR: PairedSlotInfo = PairedSlotInfo {
    slot: 2,
    rf_addr: [1, 2, 3, 4, 5, 6],
};
const SECOND: PairedSlotInfo = PairedSlotInfo {
    slot: 4,
    rf_addr: [7; 6],
};

fn route() -> ReceiverControlSnapshot {
    ReceiverControlSnapshot {
        serial: "rx".into(),
        protocol_version: Some(2),
        input_only: false,
        usb_ids: Some((0x1209, 0x7690)),
        product: None,
        remote_forwarded: false,
        binary_cmd_supported: Some(true),
        tracker_events_supported: true,
        paired_trackers: vec![PAIR],
    }
}

type ExitReply = mpsc::Sender<Result<HidCmdStatus, Error>>;

#[derive(Default)]
struct TestRadio {
    exit: Mutex<Option<mpsc::Sender<ExitReply>>>,
    live: Mutex<Vec<ReceiverControlSnapshot>>,
    writes: Mutex<Vec<[u8; 64]>>,
    events: Mutex<Option<mpsc::Sender<TrackerEvent>>>,
    swap_on_send: Mutex<bool>,
    reply_status: Mutex<Option<HidCmdStatus>>,
}

impl Radio for TestRadio {
    fn snapshots(&self) -> Vec<ReceiverControlSnapshot> {
        self.live.lock().unwrap().clone()
    }
    fn snapshot(&self, serial: &str) -> Option<ReceiverControlSnapshot> {
        self.live
            .lock()
            .unwrap()
            .iter()
            .find(|route| &*route.serial == serial)
            .cloned()
    }
    fn send(&self, serial: &str, command: HidCommand) -> Result<CommandReply, Error> {
        assert_eq!(serial, "rx");
        let bytes = command.encode(1).unwrap();
        self.writes.lock().unwrap().push(bytes);
        if *self.swap_on_send.lock().unwrap() {
            self.live.lock().unwrap()[0].paired_trackers[0].rf_addr = [9; 6];
        }
        let mut reply = CommandReply {
            terminal: HidCmdAck {
                seq: 1,
                opcode: bytes[2],
                status: self
                    .reply_status
                    .lock()
                    .unwrap()
                    .unwrap_or(HidCmdStatus::Ok),
                payload: AckPayload::None,
            },
            wom_results: Vec::new(),
        };
        match command {
            HidCommand::ExitPair => {
                let exit = self.exit.lock().unwrap().take();
                if let Some(exit) = exit {
                    let (tx, rx) = mpsc::channel();
                    exit.send(tx).unwrap();
                    reply.terminal.status = rx
                        .recv_timeout(std::time::Duration::from_secs(5))
                        .unwrap()?;
                }
            }
            HidCommand::Add { address } => {
                let mut routes = self.live.lock().unwrap();
                let paired = &mut routes[0].paired_trackers;
                let rf_addr = address.to_be_bytes()[2..].try_into().unwrap();
                let slot = paired.last().map_or(0, |p| p.slot + 1);
                paired.push(PairedSlotInfo { slot, rf_addr });
                reply.terminal.payload = AckPayload::Added(TrackerSlot::new(slot).unwrap());
            }
            HidCommand::Remove => {
                self.live.lock().unwrap()[0].paired_trackers.pop().unwrap();
            }
            HidCommand::Clear => self.live.lock().unwrap()[0].paired_trackers.clear(),
            _ => {}
        }
        if let HidCommand::Tracker {
            target: ReceiverTarget::Single(slot),
            command: TrackerCommand::Wom(_),
        } = command
        {
            reply.terminal.payload = AckPayload::WomSummary {
                token: 45,
                success_mask: 1 << slot.get(),
                failure_mask: 0,
            };
            reply.wom_results.push(AckPayload::WomResult {
                tracker: slot,
                value: 42,
                errno: 0,
                token: 45,
            });
        }
        super::radio::classify_reply(command, reply)
    }
    fn subscribe_tracker_events(&self) -> mpsc::Receiver<TrackerEvent> {
        let (tx, rx) = mpsc::channel();
        *self.events.lock().unwrap() = Some(tx);
        rx
    }
}

fn fixture() -> (Arc<TestRadio>, SlimeNrfProvider) {
    let radio = Arc::new(TestRadio::default());
    radio.live.lock().unwrap().push(route());
    let provider = SlimeNrfProvider::from_radio(
        radio.clone(),
        Arc::new(|| {
            let mut snapshot =
                overview([TrackerIdentity::Persistent(HardwareTrackerId::HidRadio {
                    wireless_addr: PAIR.rf_addr,
                })]);
            let row = &mut snapshot.trackers[0];
            row.hardware = Some(Arc::new(TrackerHardwareMeta {
                pairing_id: Some(PAIR.slot),
                has_mag: true,
                ..Default::default()
            }));
            row.status = TrackerStatus::Active(ActiveStatus::Ok);
            row.dongle_id = Some(DongleId("rx".into()));
            row.battery_pct = Some(0.64);
            snapshot
        }),
    );
    (radio, provider)
}

fn firmware(bootloader_type: u8) -> FirmwareInfo {
    FirmwareInfo {
        firmware_version: "1.2.3".into(),
        firmware_date: String::new(),
        build_time: String::new(),
        firmware_size: 128,
        bootloader_type,
        bootloader_version: None,
        ota_protocol_version: 1,
        board_target: "foxdongleneo_uf2/nrf52840".into(),
        flash_base: 0x1000,
    }
}

fn receiver(action: ReceiverAction) -> DeviceAction {
    DeviceAction::Receiver {
        receiver_serial: "rx".into(),
        action,
    }
}

fn tracker(action: TrackerAction) -> DeviceAction {
    DeviceAction::Tracker {
        target: wireless_target("rx", PAIR),
        action,
    }
}

#[test]
fn inventory_distinguishes_absent_disabled_and_enabled_magnetometers() {
    let (_, mut provider) = fixture();
    let read = provider.overview.clone();
    for (has_mag, mag_enabled, expected) in [
        (false, true, None),
        (true, false, Some(false)),
        (true, true, Some(true)),
    ] {
        let read = read.clone();
        provider.overview = Arc::new(move || {
            let mut snapshot = read();
            let hardware = Arc::make_mut(snapshot.trackers[0].hardware.as_mut().unwrap());
            hardware.has_mag = has_mag;
            hardware.mag_enabled = mag_enabled;
            snapshot
        });
        assert_eq!(
            provider.inspect().unwrap().trackers[0].mag_enabled,
            expected
        );
    }
}

#[test]
fn probes_and_console_access_select_controls_independently() {
    let mut route = route();
    let caps = |rx: &ReceiverControlSnapshot, channels| receiver_capabilities(rx, channels, None);
    let main = caps(&route, (false, false));
    assert!(!main.channels.remote_forwarded);
    route.remote_forwarded = true;
    assert!(caps(&route, (false, false)).channels.remote_forwarded);
    route.remote_forwarded = false;
    assert_eq!(
        main.pairing,
        PairingCapability::FullBinary { max_slots: 16 }
    );
    assert_eq!(
        main.channel,
        ChannelCapability::CoordinatedAll { min: 0, max: 100 }
    );
    assert_eq!(main.rssi_scan, Availability::RequiresDesktopConsole);
    assert_eq!(main.auto_channel, Availability::RequiresDesktopConsole);
    assert!(main.tracker_events && main.actions.reboot && main.actions.clear_all_pairings);
    assert!(main.remote_tracker_commands.cal_gyro_sens && main.remote_tracker_commands.wom_timeout);
    assert!(!main.remote_tracker_commands.unpair);
    assert!(
        main.remote_tracker_commands.test_mode
            && main.remote_tracker_commands.tdma
            && main.remote_tracker_commands.meow
    );
    for channels in [(true, false), (false, true)] {
        let desktop = caps(&route, channels);
        assert_eq!(desktop.auto_channel, Availability::Available);
        assert_eq!(desktop.rssi_scan, Availability::Available);
    }
    let open_dfu = receiver_capabilities(&route, (false, false), Some(&firmware(2)));
    assert!(matches!(
        open_dfu.firmware_update,
        ReceiverUpdateSupport::WiredOnly {
            kind: BootloaderDeviceKind::OpenDfu,
            ..
        }
    ));
    for binary_cmd_supported in [Some(false), None] {
        route.binary_cmd_supported = binary_cmd_supported;
        let legacy = caps(&route, (false, false));
        assert_eq!(legacy.family, ProtocolFamily::SlimeNrfLegacy);
        assert!(matches!(
            receiver_capabilities(&route, (false, false), Some(&firmware(1))).firmware_update,
            ReceiverUpdateSupport::SelfOta {
                app: true,
                uf2_bootloader: true
            }
        ));
        assert_eq!(legacy.pairing, PairingCapability::PhysicalButtonOnly);
        assert_eq!(legacy.actions, ReceiverActions::default());
        assert_eq!(
            legacy.remote_tracker_commands,
            RemoteTrackerCommands::default()
        );
        for channels in [(true, false), (false, true), (true, true)] {
            let legacy_console = caps(&route, channels);
            assert_eq!(legacy_console.family, ProtocolFamily::SlimeNrfLegacy);
            assert_eq!(legacy_console.pairing, PairingCapability::ConsoleOnly);
            assert_eq!(legacy_console.actions, ReceiverActions::default());
            assert_eq!(
                legacy_console.remote_tracker_commands,
                RemoteTrackerCommands::default()
            );
        }
    }
    route.binary_cmd_supported = Some(false);
    route.remote_forwarded = true;
    let forwarded_legacy = caps(&route, (true, true));
    assert_eq!(
        forwarded_legacy.pairing,
        PairingCapability::PhysicalButtonOnly
    );
    assert_eq!(
        forwarded_legacy.remote_tracker_commands,
        RemoteTrackerCommands::default()
    );
    route.remote_forwarded = false;
    route.protocol_version = Some(3);
    let v3 = caps(&route, (false, false));
    assert_eq!(v3.family, ProtocolFamily::SlimeNrfV3);
    assert_eq!(v3.pairing, PairingCapability::ClearOnlyV3);
    assert!(v3.actions.clear_all_pairings);
    assert_eq!(
        caps(&route, (true, false)).pairing,
        PairingCapability::ConsoleOnly
    );
    assert_eq!(v3.remote_tracker_commands, RemoteTrackerCommands::default());
    route.protocol_version = Some(2);
    route.input_only = true;
    route.binary_cmd_supported = Some(true);
    let input_only = caps(&route, (false, false));
    assert!(!input_only.channels.main_hid_out);
    assert_eq!(
        receiver_capabilities(&route, (false, false), Some(&firmware(1))).firmware_update,
        ReceiverUpdateSupport::None
    );
    assert_eq!(input_only.pairing, PairingCapability::PhysicalButtonOnly);
    assert_eq!(
        input_only.remote_tracker_commands,
        RemoteTrackerCommands::default()
    );
}

#[test]
fn paired_slot_count_uses_each_live_table_even_when_tracker_rows_are_deduplicated_or_stale() {
    let (radio, provider) = fixture();
    radio.live.lock().unwrap().push(ReceiverControlSnapshot {
        serial: "other".into(),
        ..route()
    });
    let inventory = provider.inspect().unwrap();
    assert_eq!(inventory.trackers.len(), 1);
    assert_eq!(inventory.receivers[0].dongle_id.as_deref(), Some("rx"));
    assert_eq!(inventory.receivers[0].paired_slot_count, Some(1));
    assert_eq!(inventory.receivers[1].paired_slot_count, Some(1));

    {
        let mut routes = radio.live.lock().unwrap();
        routes[0].paired_trackers.clear();
        routes[1].binary_cmd_supported = Some(false);
    }
    let inventory = provider.inspect().unwrap();
    assert_eq!(inventory.trackers.len(), 1);
    assert_eq!(inventory.receivers[0].paired_slot_count, Some(0));
    assert_eq!(inventory.receivers[1].paired_slot_count, None);
}

#[test]
fn v3_inventory_uses_negotiated_engine_id_and_routes_commands_by_usb_serial() {
    let (radio, mut provider) = fixture();
    radio.live.lock().unwrap()[0].protocol_version = Some(3);
    radio.live.lock().unwrap()[0].paired_trackers.clear();
    provider.overview = Arc::new(|| {
        let mut snapshot = overview([TrackerIdentity::Persistent(HardwareTrackerId::HidRadioV3 {
            hardware_id: [5; 8],
        })]);
        let row = &mut snapshot.trackers[0];
        row.dongle_id = Some(DongleId("announced".into()));
        row.hardware = Some(Arc::new(TrackerHardwareMeta {
            pairing_id: Some(3),
            ..Default::default()
        }));
        snapshot
    });
    assert_eq!(provider.inspect().unwrap().receivers[0].dongle_id, None);
    let inventory = provider.inventory_with_devices(&[HidTapDevice {
        serial: "rx".into(),
        dongle: Some("announced".into()),
        protocol: 3,
        vendor_id: None,
        product_id: None,
    }]);
    let rx = &inventory.receivers[0];
    assert_eq!(&*rx.serial, "rx");
    assert_eq!(rx.dongle_id.as_deref(), Some("announced"));
    assert_eq!(rx.paired_slot_count, None);
    assert_eq!(
        inventory.trackers[0].capabilities.link,
        TrackerLinkKind::WirelessViaReceiver {
            receiver_serial: "rx".into(),
            slot: 3,
        }
    );
}

#[test]
fn inspection_matches_firmware_to_the_current_slot_and_keeps_wireless_identity() {
    let (_, provider) = fixture();
    let provider = provider.with_firmware_lookup(Arc::new(|serial, tracker| {
        assert_eq!(serial, "rx");
        let mut info = firmware(1);
        if let Some(tracker) = tracker {
            assert_eq!(tracker, (PAIR.slot, PAIR.rf_addr));
            info.board_target = "miro_uf2/nrf52833".into();
        }
        Some(info)
    }));
    let snapshot = provider.inspect().unwrap();
    assert_eq!(snapshot.receivers[0].channel.online_trackers, 1);
    assert_eq!(
        snapshot.receivers[0].capabilities.firmware_update,
        ReceiverUpdateSupport::SelfOta {
            app: true,
            uf2_bootloader: true
        }
    );
    let row = &snapshot.trackers[0];
    assert_eq!(&*row.persistent_id, "hid:010203040506");
    assert_eq!(row.target, Some(wireless_target("rx", PAIR)));
    assert_eq!(row.battery_pct, Some(64));
    assert_eq!(row.firmware_version.as_deref(), Some("1.2.3"));
    assert_eq!(
        row.capabilities.calibrations.mag_toggle,
        Availability::Available
    );
    assert!(
        row.capabilities.firmware_update.esb_app && row.capabilities.firmware_update.esb_bootloader
    );
}

#[test]
fn inventory_does_not_offer_esb_without_compatible_cached_firmware() {
    let (_, provider) = fixture();
    let initial = provider.inspect().unwrap();
    assert_eq!(
        initial.receivers[0].capabilities.firmware_update,
        ReceiverUpdateSupport::None
    );
    for loader in [1, 2] {
        let (_, provider) = fixture();
        let provider = provider.with_firmware_lookup(Arc::new(move |_, tracker| {
            let mut info = firmware(loader);
            if tracker.is_some() {
                info.board_target = "miro_uf2/nrf52833".into();
            }
            if loader == 1 {
                info.ota_protocol_version = 2;
            }
            Some(info)
        }));
        let snapshot = provider.inspect().unwrap();
        let support = &snapshot.receivers[0].capabilities.firmware_update;
        if loader == 2 {
            assert!(matches!(
                support,
                ReceiverUpdateSupport::WiredOnly {
                    kind: BootloaderDeviceKind::OpenDfu,
                    ..
                }
            ));
        } else {
            assert_eq!(*support, ReceiverUpdateSupport::None);
        }
        let tracker = &snapshot.trackers[0];
        assert_eq!(tracker.firmware_version.as_deref(), Some("1.2.3"));
        let update = &tracker.capabilities.firmware_update;
        assert!(!update.esb_app && !update.esb_bootloader);
    }
}

#[derive(Default)]
struct Usb(Mutex<Vec<String>>);
impl DirectConsole for Usb {
    fn trackers(&self) -> Vec<DirectTracker> {
        ["rx", "other"]
            .into_iter()
            .enumerate()
            .map(|(i, identity)| DirectTracker {
                identity: identity.into(),
                port_gen: 5,
                port_id: format!("COM{i}").into(),
                has_mag: true,
            })
            .collect()
    }
    fn send_line(
        &self,
        tracker: &DirectTracker,
        line: &str,
    ) -> Result<mpsc::Receiver<String>, Error> {
        self.0
            .lock()
            .unwrap()
            .push(format!("{}:{line}", tracker.port_id));
        Ok(mpsc::channel().1)
    }
}

#[test]
fn direct_hid_is_not_a_receiver_and_cdc_generation_is_frozen() {
    let (radio, provider) = fixture();
    {
        let mut live = radio.live.lock().unwrap();
        live[0].usb_ids = Some((0x1209, 0x7692));
        live[0].input_only = true;
    }
    let hid_only = provider.inspect().unwrap();
    assert!(hid_only.receivers.is_empty());
    let row = &hid_only.trackers[0];
    assert_eq!(row.capabilities.family, ProtocolFamily::SlimeNrfUsbDirect);
    assert!(row.target.is_none() && !row.capabilities.identify && !row.capabilities.unpair);
    assert_eq!(row.capabilities.debug, TrackerDebugSupport::default());
    assert!(row.capabilities.extensions.is_empty());
    assert_eq!(
        row.capabilities.firmware_update.uf2,
        Availability::Available
    );
    let usb = Arc::new(Usb::default());
    let provider = provider.with_direct_console(usb.clone());
    let inventory = provider.inspect().unwrap();
    let row = &inventory.trackers[0];
    assert_eq!(
        row.capabilities.link,
        TrackerLinkKind::DirectUsb {
            port_id: "COM0".into()
        }
    );
    assert_eq!(
        row.capabilities.debug,
        TrackerDebugSupport {
            test_mode: true,
            tdma: true,
            meow: true,
        }
    );
    assert_eq!(
        row.capabilities.extensions.get("slimenrf"),
        Some(&serde_json::json!({
            "family": "slimeNrfUsbDirect",
            "commands": ["capabilities", "meow", "setTdma", "setTestMode", "setTcal"],
            "meow": true,
            "setTdma": true,
            "setTestMode": true,
            "setTestModeTps": false,
            "setTcal": true,
        }))
    );
    assert_eq!(
        row.capabilities.calibrations.accel_18pose,
        Availability::Available
    );
    assert!(
        matches!(&inventory.untracked_devices[..], [UntrackedDeviceSnapshot::WiredUsbTracker { identity, port_gen: 5, .. }] if &**identity == "other")
    );
    let mut hub = DeviceManagementHub::new();
    hub.register_provider(Box::new(provider));
    let direct = |port_gen, action| DeviceAction::Tracker {
        target: FrozenTrackerTarget::DirectSerial {
            port_id: "COM1".into(),
            identity: "other".into(),
            port_gen,
        },
        action,
    };
    let sens = TrackerAction::SetGyroSensitivity {
        x_cdeg: 5,
        y_cdeg: -273,
        z_cdeg: 100,
    };
    assert_eq!(
        hub.execute(direct(4, sens.clone())),
        Err(Error::TargetChanged)
    );
    assert_eq!(hub.execute(direct(5, sens)), Ok(Outcome::Dispatched));
    assert_eq!(
        hub.execute(direct(
            5,
            TrackerAction::SetTestMode {
                enabled: true,
                tps: None,
            }
        )),
        Ok(Outcome::Dispatched)
    );
    assert_eq!(
        hub.execute(direct(
            5,
            TrackerAction::SetTestMode {
                enabled: true,
                tps: Some(0),
            }
        )),
        Ok(Outcome::Dispatched)
    );
    assert!(matches!(
        hub.execute(direct(
            5,
            TrackerAction::SetTestMode {
                enabled: true,
                tps: Some(200),
            }
        )),
        Err(Error::InvalidArgument { .. })
    ));
    assert_eq!(
        hub.execute(direct(
            5,
            TrackerAction::SetTestMode {
                enabled: false,
                tps: None,
            }
        )),
        Ok(Outcome::Dispatched)
    );
    assert_eq!(
        hub.execute(direct(5, TrackerAction::SetTdma { enabled: true })),
        Ok(Outcome::Dispatched)
    );
    assert_eq!(
        hub.execute(direct(5, TrackerAction::SetTdma { enabled: false })),
        Ok(Outcome::Dispatched)
    );
    assert_eq!(
        hub.execute(direct(5, TrackerAction::Meow)),
        Ok(Outcome::Dispatched)
    );
    assert_eq!(
        *usb.0.lock().unwrap(),
        [
            "COM1:sens 0.05,-2.73,1.00",
            "COM1:test on",
            "COM1:test on",
            "COM1:test off",
            "COM1:tdma on",
            "COM1:tdma off",
            "COM1:meow",
        ]
    );
    assert!(radio.writes.lock().unwrap().is_empty());
}

#[test]
fn waking_a_flash_paired_tracker_does_not_count_as_a_new_pairing() {
    let (radio, mut provider) = fixture();
    let awake = std::mem::replace(&mut provider.overview, Arc::new(|| overview([])));
    let offline = provider.inspect().unwrap();
    assert_eq!(offline.receivers[0].channel.online_trackers, 0);
    assert_eq!(offline.trackers.len(), 1);
    assert!(!offline.trackers[0].online);
    assert_eq!(&*offline.trackers[0].persistent_id, "hid:010203040506");

    let coordinator = DeviceOperationCoordinator::new();
    provider
        .execute(
            &coordinator,
            receiver(ReceiverAction::StartPairing {
                target_count: Some(1),
            }),
        )
        .unwrap();
    provider.overview = awake;
    let active = provider.inspect().unwrap();
    assert_eq!(active.trackers.len(), 1);
    assert!(active.trackers[0].online);
    assert_eq!(active.receivers[0].channel.online_trackers, 1);
    assert!(matches!(
        &active.receivers[0].pairing,
        PairingSessionSnapshot::Active { newly_paired, .. } if newly_paired.is_empty()
    ));

    radio.live.lock().unwrap()[0].paired_trackers.push(SECOND);
    let added = provider.inspect().unwrap();
    assert_eq!(added.receivers[0].channel.online_trackers, 1);
    assert!(matches!(
        &added.receivers[0].pairing,
        PairingSessionSnapshot::Active { newly_paired, .. }
            if newly_paired.len() == 1 && newly_paired[0].rf_addr == SECOND.rf_addr
    ));
    provider
        .execute(&coordinator, receiver(ReceiverAction::StopPairing))
        .unwrap();
}

#[test]
fn pairing_counts_new_slot_address_pairs_once_and_excludes_other_operations() {
    let (radio, provider) = fixture();
    let coordinator = DeviceOperationCoordinator::new();
    let execute = |action| provider.execute(&coordinator, receiver(action));
    for count in [0, 17] {
        assert!(matches!(
            execute(ReceiverAction::StartPairing {
                target_count: Some(count)
            }),
            Err(Error::InvalidArgument { .. })
        ));
    }
    assert_eq!(
        execute(ReceiverAction::StartPairing {
            target_count: Some(2)
        }),
        Ok(Outcome::Accepted)
    );
    assert_eq!(
        execute(ReceiverAction::StartRssiScan),
        Err(Error::Busy {
            operation: DeviceOperation::Pairing
        })
    );
    assert_eq!(
        provider.execute(&coordinator, tracker(TrackerAction::Reboot)),
        Err(Error::Busy {
            operation: DeviceOperation::Pairing
        })
    );
    radio.live.lock().unwrap()[0].paired_trackers.push(SECOND);
    let progress = || provider.inspect().unwrap().receivers.remove(0).pairing;
    let first = progress();
    assert_eq!(first, progress());
    let PairingSessionSnapshot::Active {
        newly_paired,
        target_count,
        ..
    } = first
    else {
        panic!("pairing inactive")
    };
    assert_eq!(target_count, Some(2));
    assert_eq!(newly_paired.len(), 1);
    assert_eq!(newly_paired[0].slot, SECOND.slot);
    assert_eq!(newly_paired[0].rf_addr, SECOND.rf_addr);
    assert_eq!(&*newly_paired[0].persistent_id, "hid:070707070707");
    radio.live.lock().unwrap()[0].paired_trackers[0].rf_addr = [8; 6];
    assert!(
        matches!(progress(), PairingSessionSnapshot::Active { newly_paired, .. } if newly_paired.len() == 2)
    );
    execute(ReceiverAction::StopPairing).unwrap();
    assert_eq!(progress(), PairingSessionSnapshot::Completed);
    assert!(
        coordinator
            .try_acquire_receiver("rx", DeviceOperation::WirelessOta)
            .is_ok()
    );
    let writes = radio.writes.lock().unwrap();
    assert_eq!(&writes[0][2..5], &[201, 0, 2]);
    assert_eq!(writes[1][2], 202);
}

#[test]
fn stopping_keeps_progress_and_lease_until_terminal_ack_and_records_final_arrival() {
    let (radio, provider) = fixture();
    let coordinator = DeviceOperationCoordinator::new();
    let execute = |action| provider.execute(&coordinator, receiver(action));
    let start = || execute(ReceiverAction::StartPairing { target_count: None });
    let stop = || execute(ReceiverAction::StopPairing);
    let inspect = || provider.inspect().unwrap().receivers.remove(0);
    let busy = Err(Error::Busy {
        operation: DeviceOperation::Pairing,
    });
    start().unwrap();
    radio.live.lock().unwrap()[0].paired_trackers.push(SECOND);
    let active = inspect().pairing;
    assert!(
        matches!(&active, PairingSessionSnapshot::Active { newly_paired, .. } if newly_paired.len() == 1)
    );

    let rejection = Error::Rejected {
        reason: "exit rejected".into(),
    };
    for (status, expected) in [
        (Err(rejection.clone()), Err(rejection)),
        (Err(Error::TimedOut), Err(Error::TimedOut)),
        (Ok(HidCmdStatus::Queued), Ok(Outcome::Accepted)),
        (Ok(HidCmdStatus::Ok), Ok(Outcome::Complete)),
    ] {
        let (tx, rx) = mpsc::channel();
        *radio.exit.lock().unwrap() = Some(tx);
        std::thread::scope(|scope| {
            let pending = scope.spawn(stop);
            let reply = rx.recv_timeout(std::time::Duration::from_secs(5)).unwrap();
            assert_eq!(inspect().pairing, active);
            assert_eq!(stop(), busy);
            assert_eq!(execute(ReceiverAction::StartRssiScan), busy);
            if expected == Ok(Outcome::Complete) {
                radio.live.lock().unwrap()[0].paired_trackers[0].rf_addr = [8; 6];
            }
            reply.send(status).unwrap();
            assert_eq!(pending.join().unwrap(), expected);
        });
        if expected != Ok(Outcome::Complete) {
            assert_eq!(inspect().pairing, active);
            assert_eq!(execute(ReceiverAction::StartRssiScan), busy);
        }
    }
    let completed = inspect();
    assert_eq!(completed.pairing, PairingSessionSnapshot::Completed);
    assert_eq!(completed.last_paired.len(), 2);
    assert_eq!(completed.last_paired[0].rf_addr, SECOND.rf_addr);
    assert_eq!(completed.last_paired[1].rf_addr, [8; 6]);
    assert_eq!(inspect().last_paired, completed.last_paired);
    start().unwrap();
    assert!(inspect().last_paired.is_empty());
    stop().unwrap();
}

#[test]
fn stale_exit_ack_cannot_complete_the_replacement_session() {
    let (radio, provider) = fixture();
    let coordinator = DeviceOperationCoordinator::new();
    let execute = |action| provider.execute(&coordinator, receiver(action));
    let start = || execute(ReceiverAction::StartPairing { target_count: None });
    start().unwrap();
    let (tx, rx) = mpsc::channel();
    *radio.exit.lock().unwrap() = Some(tx);
    std::thread::scope(|scope| {
        let pending = scope.spawn(|| execute(ReceiverAction::StopPairing));
        let reply = rx.recv_timeout(std::time::Duration::from_secs(5)).unwrap();
        radio.live.lock().unwrap()[0] = route();
        start().unwrap();
        reply.send(Ok(HidCmdStatus::Ok)).unwrap();
        assert_eq!(pending.join().unwrap(), Err(Error::TargetChanged));
    });
    assert!(matches!(
        provider.inspect().unwrap().receivers[0].pairing,
        PairingSessionSnapshot::Active { .. }
    ));
    execute(ReceiverAction::StopPairing).unwrap();
}

#[test]
fn disconnect_releases_pairing_without_sending_exit_to_the_replacement() {
    let (radio, provider) = fixture();
    let coordinator = DeviceOperationCoordinator::new();
    for reconnect in [true, false] {
        provider
            .execute(
                &coordinator,
                receiver(ReceiverAction::StartPairing { target_count: None }),
            )
            .unwrap();
        if reconnect {
            radio.live.lock().unwrap()[0] = route();
        } else {
            radio.live.lock().unwrap().clear();
        }
        let inventory = provider.inspect().unwrap();
        assert!(
            inventory
                .receivers
                .iter()
                .all(|r| r.pairing == PairingSessionSnapshot::Idle)
        );
        assert!(
            coordinator
                .try_acquire_receiver("rx", DeviceOperation::RssiScan)
                .is_ok()
        );
    }
    assert!(
        radio
            .writes
            .lock()
            .unwrap()
            .iter()
            .all(|report| report[2] == 201 && report[4] == 0)
    );
}

#[test]
fn immediate_remove_after_add_requires_the_acknowledged_slot() {
    let (radio, provider) = fixture();
    let coordinator = DeviceOperationCoordinator::new();
    let execute = |action| provider.execute(&coordinator, receiver(action));
    let rf_addr = [0x01, 0x23, 0x45, 0x67, 0x89, 0xab];
    assert_eq!(
        execute(ReceiverAction::AddPairing { rf_addr }),
        Ok(Outcome::Complete)
    );
    assert!(matches!(
        execute(ReceiverAction::RemovePairing {
            slot: PAIR.slot,
            rf_addr: PAIR.rf_addr
        }),
        Err(Error::BlockedByPolicy { .. })
    ));
    assert_eq!(
        execute(ReceiverAction::RemovePairing {
            slot: PAIR.slot + 1,
            rf_addr
        }),
        Ok(Outcome::Complete)
    );
    assert_eq!(radio.snapshot("rx").unwrap().paired_trackers, [PAIR]);
    assert_eq!(radio.writes.lock().unwrap().len(), 2);
}

#[test]
fn remove_prunes_only_the_matching_notice_and_clear_ends_completed_pairing() {
    let (radio, provider) = fixture();
    let coordinator = DeviceOperationCoordinator::new();
    let execute = |action| provider.execute(&coordinator, receiver(action));
    let inspect = || provider.inspect().unwrap().receivers.remove(0);
    radio.live.lock().unwrap()[0].paired_trackers.clear();
    execute(ReceiverAction::StartPairing { target_count: None }).unwrap();
    radio.live.lock().unwrap()[0]
        .paired_trackers
        .extend([PAIR, SECOND]);
    assert!(matches!(
        inspect().pairing,
        PairingSessionSnapshot::Active { .. }
    ));
    let replaced = PairedSlotInfo {
        rf_addr: [8; 6],
        ..SECOND
    };
    radio.live.lock().unwrap()[0].paired_trackers[1] = replaced;
    execute(ReceiverAction::StopPairing).unwrap();
    let completed = inspect().last_paired;
    assert_eq!(completed.len(), 3);
    assert_eq!(
        execute(ReceiverAction::RemovePairing {
            slot: SECOND.slot,
            rf_addr: SECOND.rf_addr
        }),
        Err(Error::TargetChanged)
    );
    assert_eq!(inspect().last_paired, completed);
    execute(ReceiverAction::RemovePairing {
        slot: replaced.slot,
        rf_addr: replaced.rf_addr,
    })
    .unwrap();
    assert_eq!(inspect().last_paired, completed[..2]);
    execute(ReceiverAction::ClearAllPairings).unwrap();
    let cleared = inspect();
    assert!(cleared.last_paired.is_empty());
    assert_eq!(cleared.pairing, PairingSessionSnapshot::Idle);
}

#[cfg(feature = "serial")]
#[test]
fn v3_console_pairing_counts_live_receiver_ids_once_including_the_last_arrival() {
    struct Console;
    impl super::ReceiverConsole for Console {
        fn available(&self, serial: &str) -> bool {
            serial == "rx"
        }
        fn send_line(
            &self,
            serial: &str,
            line: &str,
        ) -> Result<Box<dyn Iterator<Item = std::io::Result<String>> + Send>, Error> {
            assert_eq!(serial, "rx");
            assert!(matches!(line, "pair 2" | "exit" | "clear"));
            Ok(Box::new(std::iter::empty()))
        }
    }
    let (radio, mut provider) = fixture();
    {
        let mut routes = radio.live.lock().unwrap();
        routes[0].protocol_version = Some(3);
        routes[0].paired_trackers.clear();
    }
    let arrivals = Arc::new(Mutex::new(0));
    let count = arrivals.clone();
    provider.overview = Arc::new(move || {
        let n = *count.lock().unwrap();
        let mut snapshot = overview((0..=n).map(|i| {
            TrackerIdentity::Persistent(HardwareTrackerId::HidRadioV3 {
                hardware_id: [0xab, i, 1, 2, 3, 4, 5, 6],
            })
        }));
        for (i, row) in snapshot.trackers.iter_mut().enumerate() {
            row.status = if i == 3 {
                TrackerStatus::Disconnected
            } else {
                TrackerStatus::Active(ActiveStatus::Ok)
            };
            row.dongle_id = Some(DongleId(if i == 2 { "other" } else { "rx" }.into()));
            row.hardware = Some(Arc::new(TrackerHardwareMeta {
                pairing_id: Some(i as u8),
                ..Default::default()
            }));
        }
        snapshot
    });
    let provider = provider.with_serial_console(Arc::new(Console));
    let coordinator = DeviceOperationCoordinator::new();
    let execute = |action| provider.execute(&coordinator, receiver(action));
    let inspect = || provider.inspect().unwrap().receivers.remove(0);
    execute(ReceiverAction::StartPairing {
        target_count: Some(2),
    })
    .unwrap();
    *arrivals.lock().unwrap() = 3;
    let active = inspect().pairing;
    assert_eq!(inspect().pairing, active);
    let PairingSessionSnapshot::Active { newly_paired, .. } = active else {
        panic!("expected active console pairing");
    };
    assert_eq!(newly_paired.len(), 1);
    assert_eq!(&*newly_paired[0].persistent_id, "hid:AB01010203040506");
    assert_eq!(newly_paired[0].slot, 1);
    assert_eq!(newly_paired[0].rf_addr, [1, 2, 3, 4, 5, 6]);
    *arrivals.lock().unwrap() = 4;
    assert_eq!(
        execute(ReceiverAction::StopPairing),
        Ok(Outcome::Dispatched)
    );
    let completed = inspect().last_paired;
    assert_eq!(completed.len(), 2);
    assert_eq!(&*completed[1].persistent_id, "hid:AB04010203040506");
    assert_eq!(
        execute(ReceiverAction::ClearAllPairings),
        Ok(Outcome::Dispatched)
    );
    assert!(inspect().last_paired.is_empty());
}

#[test]
fn acknowledged_remove_and_clear_change_the_next_live_slot_check() {
    let (radio, provider) = fixture();
    let coordinator = DeviceOperationCoordinator::new();
    let first = PairedSlotInfo { slot: 0, ..PAIR };
    let last = PairedSlotInfo { slot: 1, ..SECOND };
    radio.live.lock().unwrap()[0].paired_trackers = vec![first, last];
    let execute = |action| provider.execute(&coordinator, receiver(action));
    let remove = |pair: PairedSlotInfo| {
        execute(ReceiverAction::RemovePairing {
            slot: pair.slot,
            rf_addr: pair.rf_addr,
        })
    };
    let count = || provider.inspect().unwrap().receivers[0].paired_slot_count;
    assert_eq!(count(), Some(2));
    assert_eq!(remove(last), Ok(Outcome::Complete));
    assert_eq!(count(), Some(1));
    assert_eq!(remove(last), Err(Error::TargetChanged));
    assert_eq!(remove(first), Ok(Outcome::Complete));
    assert_eq!(count(), Some(0));
    radio.live.lock().unwrap()[0].paired_trackers.push(first);
    assert_eq!(
        execute(ReceiverAction::ClearAllPairings),
        Ok(Outcome::Complete)
    );
    assert_eq!(count(), Some(0));
    assert_eq!(remove(first), Err(Error::TargetChanged));
    assert_eq!(radio.writes.lock().unwrap().len(), 3);
}

#[test]
fn receiver_commands_keep_channel_zero_distinct_and_cannot_remove_another_slot() {
    let (radio, provider) = fixture();
    let coordinator = DeviceOperationCoordinator::new();
    let execute = |action| provider.execute(&coordinator, receiver(action));
    radio.live.lock().unwrap()[0].paired_trackers.push(SECOND);
    let remove = |pair: PairedSlotInfo| {
        execute(ReceiverAction::RemovePairing {
            slot: pair.slot,
            rf_addr: pair.rf_addr,
        })
    };
    let inventory = provider.inspect().unwrap();
    assert_eq!(inventory.receivers[0].channel.online_trackers, 1);
    assert!(
        inventory
            .trackers
            .iter()
            .any(|row| { &*row.persistent_id == "hid:070707070707" && !row.online })
    );
    assert!(matches!(remove(PAIR), Err(Error::BlockedByPolicy { .. })));
    assert!(radio.writes.lock().unwrap().is_empty());
    assert_eq!(
        remove(PairedSlotInfo {
            rf_addr: [8; 6],
            ..SECOND
        }),
        Err(Error::TargetChanged)
    );
    for channel in [101, 255] {
        assert!(matches!(
            execute(ReceiverAction::SetChannel {
                scope: ChannelScope::Local,
                channel
            }),
            Err(Error::InvalidArgument { .. })
        ));
    }
    for rf_addr in [[0; 6], [255; 6]] {
        assert!(matches!(
            execute(ReceiverAction::AddPairing { rf_addr }),
            Err(Error::InvalidArgument { .. })
        ));
    }
    remove(SECOND).unwrap();
    execute(ReceiverAction::AddPairing {
        rf_addr: [1, 2, 3, 4, 5, 7],
    })
    .unwrap();
    for (scope, channel) in [
        (ChannelScope::Local, 0),
        (ChannelScope::CoordinatedAll, 100),
    ] {
        execute(ReceiverAction::SetChannel { scope, channel }).unwrap();
        assert_eq!(
            provider.inspect().unwrap().receivers[0]
                .channel
                .current_channel,
            Some(channel)
        );
        execute(ReceiverAction::ClearChannel { scope }).unwrap();
        assert_eq!(
            provider.inspect().unwrap().receivers[0]
                .channel
                .current_channel,
            None
        );
    }
    for action in [
        ReceiverAction::Reboot,
        ReceiverAction::EnterDfu,
        ReceiverAction::ClearAllPairings,
    ] {
        execute(action).unwrap();
    }
    let writes = radio.writes.lock().unwrap();
    assert_eq!(
        writes.iter().map(|p| p[2]).collect::<Vec<_>>(),
        [205, 204, 207, 208, 218, 219, 216, 217, 203]
    );
    assert_eq!(&writes[1][4..10], &[7, 5, 4, 3, 2, 1]);
    assert_eq!((writes[2][4], writes[4][4]), (0, 100));
}

#[test]
fn batch_keeps_selection_order_and_revalidates_each_frozen_identity() {
    let (radio, provider) = fixture();
    let coordinator = DeviceOperationCoordinator::new();
    radio.live.lock().unwrap()[0].paired_trackers.push(SECOND);
    let first = wireless_target("rx", PAIR);
    let second = wireless_target("rx", SECOND);
    let mut impostor = first.clone();
    if let FrozenTrackerTarget::Wireless { persistent_id, .. } = &mut impostor {
        *persistent_id = "hid:000000000000".into();
    }
    *radio.swap_on_send.lock().unwrap() = true;
    assert_eq!(
        provider.execute_batch(
            &coordinator,
            &[impostor, second, first],
            &TrackerAction::Identify
        ),
        [
            Err(Error::TargetChanged),
            Ok(Outcome::Dispatched),
            Err(Error::TargetChanged)
        ]
    );
    assert!(
        provider
            .execute_batch(&coordinator, &[], &TrackerAction::Reboot)
            .is_empty()
    );
    let writes = radio.writes.lock().unwrap();
    assert_eq!(writes.len(), 1);
    assert_eq!(&writes[0][2..5], &[0x11, 0, SECOND.slot]);
}

#[test]
fn scoped_resets_validate_before_writing_and_recheck_between_commands() {
    use CalibrationResetScope::*;
    let (radio, provider) = fixture();
    let coordinator = DeviceOperationCoordinator::new();
    let reset = |scopes| {
        provider.execute(
            &coordinator,
            tracker(TrackerAction::ResetCalibration { scopes }),
        )
    };
    assert!(matches!(reset(vec![]), Err(Error::InvalidArgument { .. })));
    reset(vec![Zro, Acc, Bat, Mag, Tcal, Zro]).unwrap();
    *radio.swap_on_send.lock().unwrap() = true;
    assert_eq!(reset(vec![Acc, Bat]), Err(Error::TargetChanged));
    let writes = radio.writes.lock().unwrap();
    assert_eq!(
        writes.iter().map(|p| p[2]).collect::<Vec<_>>(),
        [0x0e, 0x0f, 0x10, 6, 0x12, 0x0f]
    );
    assert!(writes.iter().all(|p| p[4] == PAIR.slot));
}

#[test]
fn tracker_actions_are_single_slot_and_wom_returns_matching_minutes() {
    use TrackerAction::*;
    let (radio, provider) = fixture();
    let coordinator = DeviceOperationCoordinator::new();
    let inspected = &provider.inspect().unwrap().trackers[0].capabilities;
    assert!(!inspected.unpair);
    assert_eq!(
        inspected.debug,
        TrackerDebugSupport {
            test_mode: true,
            tdma: true,
            meow: true,
        }
    );
    let execute = |action| provider.execute(&coordinator, tracker(action));
    for minutes in [0, 35792, u16::MAX] {
        assert!(matches!(
            execute(SetWomTimeout { minutes }),
            Err(Error::InvalidArgument { .. })
        ));
    }
    assert!(matches!(
        execute(SetTestMode {
            enabled: true,
            tps: Some(1001),
        }),
        Err(Error::InvalidArgument { .. })
    ));
    for (action, opcode, payload) in [
        (EnterWomSleep, 0x28, &[0xfe, 0xff][..]),
        (SetWomTimeout { minutes: 30 }, 0x28, &[30, 0]),
        (ResetWomTimeout, 0x28, &[255, 255]),
        (Shutdown, 1, &[]),
        (Reboot, 7, &[]),
        (SetMagnetometer { enabled: true }, 0x19, &[]),
        (SetMagnetometer { enabled: false }, 0x1a, &[]),
        (SetMagnetometerAuto { enabled: true }, 0x25, &[]),
        (SetMagnetometerAuto { enabled: false }, 0x26, &[]),
        (ClearMagnetometerCalibration, 6, &[]),
        (
            SetGyroSensitivity {
                x_cdeg: -1,
                y_cdeg: 2,
                z_cdeg: 3,
            },
            0x0c,
            &[255, 255, 2, 0, 3, 0],
        ),
        (ResetGyroSensitivity, 0x0d, &[]),
        (ScanImu, 5, &[]),
        (FusionReset, 0x15, &[]),
        (
            SetTcal {
                setting: TcalSetting::Compensation,
                enabled: true,
            },
            0x1b,
            &[],
        ),
        (
            SetTcal {
                setting: TcalSetting::Compensation,
                enabled: false,
            },
            0x1c,
            &[],
        ),
        (
            SetTcal {
                setting: TcalSetting::AutoSampling,
                enabled: true,
            },
            0x13,
            &[],
        ),
        (
            SetTcal {
                setting: TcalSetting::AutoSampling,
                enabled: false,
            },
            0x14,
            &[],
        ),
        (
            SetTcal {
                setting: TcalSetting::OnBoot,
                enabled: true,
            },
            0x16,
            &[],
        ),
        (
            SetTcal {
                setting: TcalSetting::OnBoot,
                enabled: false,
            },
            0x17,
            &[],
        ),
        (
            EnterDfu {
                mode: TrackerDfuMode::Uf2,
            },
            9,
            &[],
        ),
        (
            EnterDfu {
                mode: TrackerDfuMode::Ble,
            },
            0x21,
            &[],
        ),
        (
            SetTestMode {
                enabled: true,
                tps: None,
            },
            0x1f,
            &[0, 0],
        ),
        (
            SetTestMode {
                enabled: true,
                tps: Some(200),
            },
            0x1f,
            &[200, 0],
        ),
        (
            SetTestMode {
                enabled: true,
                tps: Some(1000),
            },
            0x1f,
            &[0xe8, 3],
        ),
        (
            SetTestMode {
                enabled: false,
                tps: None,
            },
            0x20,
            &[],
        ),
        (SetTdma { enabled: true }, 0x1d, &[]),
        (SetTdma { enabled: false }, 0x1e, &[]),
        (Meow, 0x04, &[]),
    ] {
        execute(action).unwrap();
        let wire = radio.writes.lock().unwrap().pop().unwrap();
        assert_eq!((wire[2], wire[4]), (opcode, PAIR.slot));
        assert_eq!(&wire[5..5 + payload.len()], payload);
    }
    assert_eq!(
        execute(QueryWomTimeout),
        Ok(Outcome::WomTimeout { minutes: 42 })
    );
    assert_eq!(execute(Unpair), Err(Error::Unsupported));
    assert_eq!(execute(FactoryReset), Err(Error::Unsupported));
    assert_eq!(execute(Forget), Err(Error::Unsupported));
    radio.live.lock().unwrap()[0].binary_cmd_supported = Some(false);
    assert_eq!(execute(Identify), Err(Error::Unsupported));
    assert_eq!(radio.writes.lock().unwrap().len(), 1);
}

#[test]
fn receiver_all_test_mode_targets_broadcast_wire_id_and_validates_tps() {
    let (radio, provider) = fixture();
    let coordinator = DeviceOperationCoordinator::new();
    let execute = |action| provider.execute(&coordinator, receiver(action));

    assert!(matches!(
        execute(ReceiverAction::SetAllTestMode {
            enabled: true,
            tps: Some(1001),
        }),
        Err(Error::InvalidArgument { .. })
    ));
    assert!(radio.writes.lock().unwrap().is_empty());

    for (action, opcode, payload) in [
        (
            ReceiverAction::SetAllTestMode {
                enabled: true,
                tps: None,
            },
            0x1f,
            &[0, 0][..],
        ),
        (
            ReceiverAction::SetAllTestMode {
                enabled: true,
                tps: Some(250),
            },
            0x1f,
            &[250, 0],
        ),
        (
            ReceiverAction::SetAllTestMode {
                enabled: true,
                tps: Some(1000),
            },
            0x1f,
            &[0xe8, 3],
        ),
        (
            ReceiverAction::SetAllTestMode {
                enabled: false,
                tps: None,
            },
            0x20,
            &[],
        ),
    ] {
        assert_eq!(execute(action), Ok(Outcome::Complete));
        let wire = radio.writes.lock().unwrap().pop().unwrap();
        assert_eq!((wire[2], wire[4]), (opcode, 0xff));
        assert_eq!(&wire[5..5 + payload.len()], payload);
    }

    radio.live.lock().unwrap()[0].binary_cmd_supported = Some(false);
    assert_eq!(
        execute(ReceiverAction::SetAllTestMode {
            enabled: true,
            tps: None,
        }),
        Err(Error::Unsupported)
    );
}

#[test]
fn receiver_all_test_mode_not_found_returns_accepted_for_sticky_policy() {
    let (radio, provider) = fixture();
    let coordinator = DeviceOperationCoordinator::new();
    *radio.reply_status.lock().unwrap() = Some(HidCmdStatus::NotFound);

    for action in [
        ReceiverAction::SetAllTestMode {
            enabled: true,
            tps: None,
        },
        ReceiverAction::SetAllTestMode {
            enabled: true,
            tps: Some(250),
        },
        ReceiverAction::SetAllTestMode {
            enabled: false,
            tps: None,
        },
    ] {
        assert_eq!(
            provider.execute(&coordinator, receiver(action)),
            Ok(Outcome::Accepted)
        );
    }

    for action in [
        TrackerAction::SetTestMode {
            enabled: true,
            tps: None,
        },
        TrackerAction::SetTestMode {
            enabled: false,
            tps: None,
        },
    ] {
        assert!(matches!(
            provider.execute(&coordinator, tracker(action)),
            Err(Error::Rejected { .. })
        ));
    }
}

#[test]
fn legacy_receiver_rejects_wireless_and_maintenance_commands_even_with_consoles() {
    struct RecordingHidTransport {
        input: mpsc::Receiver<[u8; 64]>,
        commands: mpsc::Sender<String>,
        ack: Option<[u8; 64]>,
    }
    impl HidConsoleTransport for RecordingHidTransport {
        fn serial_number(&self) -> Option<&str> {
            Some("rx")
        }
        fn read_report(
            &mut self,
            buf: &mut [u8; 64],
            timeout: std::time::Duration,
        ) -> std::io::Result<usize> {
            if let Some(frame) = self
                .ack
                .take()
                .or_else(|| self.input.recv_timeout(timeout).ok())
            {
                *buf = frame;
                Ok(64)
            } else {
                Ok(0)
            }
        }
        fn write_report(&mut self, buf: &[u8; 64]) -> std::io::Result<usize> {
            let mut ack = [0; 64];
            match buf[0] {
                0x11 => {
                    ack[..12]
                        .copy_from_slice(&[0x11, buf[1], 0, 24, 0x11, buf[4], 1, 2, 15, 0, 127, 0]);
                    ack[12..14].copy_from_slice(&15_000u16.to_le_bytes());
                    ack[16] = 1;
                }
                0x12 => {
                    let line = std::str::from_utf8(&buf[4..4 + usize::from(buf[3])]).unwrap();
                    self.commands.send(line.into()).unwrap();
                    ack[..8].copy_from_slice(&[0x11, buf[1], 0, 4, 0x12, 0, buf[3], 0]);
                }
                _ => panic!("unexpected console frame"),
            }
            self.ack = Some(ack);
            Ok(64)
        }
    }

    #[cfg(feature = "serial")]
    #[derive(Default)]
    struct RecordingSerialConsole {
        lines: Mutex<Vec<String>>,
    }
    #[cfg(feature = "serial")]
    impl super::ReceiverConsole for RecordingSerialConsole {
        fn available(&self, serial: &str) -> bool {
            serial == "rx"
        }
        fn send_line(
            &self,
            serial: &str,
            line: &str,
        ) -> Result<Box<dyn Iterator<Item = std::io::Result<String>> + Send>, Error> {
            assert_eq!(serial, "rx");
            self.lines.lock().unwrap().push(line.to_owned());
            Ok(Box::new(std::iter::empty()))
        }
    }

    let (_hid_input_tx, hid_input_rx) = mpsc::channel();
    let (hid_cmd_tx, hid_cmd_rx) = mpsc::channel();
    let mut hid_manager = HidConsoleManager::new();
    hid_manager
        .open_transport(
            RecordingHidTransport {
                input: hid_input_rx,
                commands: hid_cmd_tx,
                ack: None,
            },
            HidConsoleLogLevel::All,
            None,
        )
        .unwrap();
    let hid_manager = Arc::new(hid_manager);

    let (radio, provider) = fixture();
    let provider = provider.with_hid_console(hid_manager);
    #[cfg(feature = "serial")]
    let serial_console = Arc::new(RecordingSerialConsole::default());
    #[cfg(feature = "serial")]
    let provider = provider.with_serial_console(serial_console.clone());
    let coordinator = DeviceOperationCoordinator::new();
    let exec_tracker = |action| provider.execute(&coordinator, tracker(action));
    let exec_receiver = |action| provider.execute(&coordinator, receiver(action));

    use CalibrationResetScope::*;
    use TrackerAction::*;

    for binary_cmd_supported in [Some(false), None] {
        radio.live.lock().unwrap()[0].binary_cmd_supported = binary_cmd_supported;

        let inv = provider.inspect().unwrap();
        let rx = &inv.receivers[0];
        assert_eq!(rx.capabilities.family, ProtocolFamily::SlimeNrfLegacy);
        assert!(rx.capabilities.channels.hid_console);
        #[cfg(feature = "serial")]
        assert!(rx.capabilities.channels.cdc_serial);
        assert_eq!(rx.capabilities.pairing, PairingCapability::ConsoleOnly);
        assert_eq!(rx.capabilities.actions, ReceiverActions::default());
        assert_eq!(
            rx.capabilities.remote_tracker_commands,
            RemoteTrackerCommands::default()
        );

        let tr = &inv.trackers[0];
        assert_eq!(tr.target, None);
        assert!(!tr.capabilities.identify && !tr.capabilities.unpair && !tr.capabilities.scan_imu);
        assert_eq!(tr.capabilities.power, TrackerPower::default());
        assert_eq!(tr.capabilities.resets, TrackerResets::default());
        assert_eq!(tr.capabilities.debug, TrackerDebugSupport::default());
        assert!(!tr.capabilities.enter_dfu.uf2 && !tr.capabilities.enter_dfu.ble);

        for action in [
            ReceiverAction::SetAllTestMode {
                enabled: true,
                tps: None,
            },
            ReceiverAction::SetAllTestMode {
                enabled: true,
                tps: Some(250),
            },
            ReceiverAction::SetAllTestMode {
                enabled: false,
                tps: None,
            },
            ReceiverAction::Reboot,
            ReceiverAction::EnterDfu,
        ] {
            assert_eq!(exec_receiver(action), Err(Error::Unsupported));
        }

        for action in [
            Shutdown,
            EnterWomSleep,
            Reboot,
            Identify,
            SetTestMode {
                enabled: true,
                tps: None,
            },
            SetTestMode {
                enabled: true,
                tps: Some(200),
            },
            SetTestMode {
                enabled: false,
                tps: None,
            },
            SetTdma { enabled: true },
            SetTdma { enabled: false },
            Meow,
            ResetCalibration {
                scopes: vec![Zro, Acc, Bat, Mag, Tcal],
            },
            EnterDfu {
                mode: TrackerDfuMode::Uf2,
            },
            EnterDfu {
                mode: TrackerDfuMode::Ble,
            },
            Unpair,
        ] {
            assert_eq!(exec_tracker(action), Err(Error::Unsupported));
        }

        assert!(radio.writes.lock().unwrap().is_empty());
        assert!(hid_cmd_rx.try_recv().is_err());
        #[cfg(feature = "serial")]
        assert!(serial_console.lines.lock().unwrap().is_empty());
    }
}

#[test]
fn hub_merges_provider_inventories_and_keeps_session_routes_after_disconnect() {
    let (radio, provider) = fixture();
    let coordinator = DeviceOperationCoordinator::new();
    let mut hub = DeviceManagementHub::with_coordinator(coordinator.clone());
    for _ in 0..2 {
        hub.register_provider(Box::new(EspWifiProvider::new(
            Arc::new(|| overview([TrackerIdentity::Persistent("driver:head".parse().unwrap())])),
            Default::default,
            |_| panic!("misrouted host command"),
        )));
    }
    hub.register_provider(Box::new(
        provider.with_direct_console(Arc::new(Usb::default())),
    ));
    let inventory = hub.inspect_all();
    assert_eq!(inventory.receivers.len(), 1);
    assert_eq!(inventory.trackers.len(), 2);
    assert_eq!(inventory.untracked_devices.len(), 2);
    assert_eq!(
        hub.execute(tracker(TrackerAction::Identify)),
        Ok(Outcome::Dispatched)
    );
    let start = hub
        .start_calibration(wireless_target("rx", PAIR), SensorCalibrationKind::GyroZro)
        .unwrap();
    assert_eq!(
        hub.calibration_session(start.session_id).unwrap().stage,
        CalibrationStage::Dispatched
    );
    assert_eq!(
        hub.execute(receiver(ReceiverAction::StartPairing {
            target_count: None
        })),
        Err(Error::Busy {
            operation: DeviceOperation::WirelessCalibration
        })
    );
    assert_eq!(
        hub.stop_observation(start.session_id).unwrap().stage,
        CalibrationStage::ObservingStopped
    );
    assert!(
        coordinator
            .try_acquire_receiver("rx", DeviceOperation::Pairing)
            .is_ok()
    );
    radio.live.lock().unwrap().clear();
    assert!(
        hub.calibration_session(start.session_id)
            .unwrap()
            .evidence
            .write_receipt
    );
    assert!(hub.calibration_session(0).is_err());
}

#[test]
fn receiver_custom_slimenrf_commands_enforce_leases_validation_and_wire_parity() {
    use serde_json::json;

    let (radio, provider) = fixture();
    let coordinator = DeviceOperationCoordinator::new();
    let exec = |namespace: &str, command: &str, lease, payload| {
        provider.execute(
            &coordinator,
            receiver(ReceiverAction::Custom {
                namespace: namespace.into(),
                command: command.into(),
                lease,
                payload,
            }),
        )
    };

    // Foreign namespace, relayDiagnostics, and unknown slimenrf commands are Unsupported.
    assert_eq!(
        exec(
            "other",
            "capabilities",
            CustomCommandLease::SharedRead,
            json!(null)
        ),
        Err(Error::Unsupported)
    );
    assert_eq!(
        exec(
            "slimenrf",
            "relayDiagnostics",
            CustomCommandLease::ExclusiveControl,
            json!({})
        ),
        Err(Error::Unsupported)
    );
    assert_eq!(
        exec(
            "slimenrf",
            "unknownCmd",
            CustomCommandLease::SharedRead,
            json!({})
        ),
        Err(Error::Unsupported)
    );

    // capabilities accepts null or empty object, coexists with SharedRead, rejects non-empty payload.
    let expected_caps = json!({
        "family": "slimeNrfCustom",
        "commands": ["capabilities", "setAllTestMode"],
        "setAllTestMode": true,
        "relayDiagnostics": false,
    });
    let shared_hold = coordinator
        .try_acquire_receiver_custom("rx", CustomCommandLease::SharedRead)
        .unwrap();
    for payload in [json!(null), json!({})] {
        assert_eq!(
            exec(
                "slimenrf",
                "capabilities",
                CustomCommandLease::SharedRead,
                payload
            ),
            Ok(Outcome::CustomPayload {
                namespace: "slimenrf".into(),
                data: expected_caps.clone(),
            })
        );
    }
    assert!(matches!(
        exec(
            "slimenrf",
            "capabilities",
            CustomCommandLease::SharedRead,
            json!({"unexpected": 1})
        ),
        Err(Error::InvalidArgument { .. })
    ));
    // Exclusive mutating command is blocked while SharedRead is held.
    assert_eq!(
        exec(
            "slimenrf",
            "setAllTestMode",
            CustomCommandLease::ExclusiveControl,
            json!({"enabled": true})
        ),
        Err(Error::Busy {
            operation: DeviceOperation::DeviceAction,
        })
    );
    drop(shared_hold);

    // Active OTA or calibration blocks both SharedRead and ExclusiveControl with its operation.
    for op in [
        DeviceOperation::WirelessOta,
        DeviceOperation::WirelessCalibration,
    ] {
        let held = coordinator.try_acquire_receiver("rx", op).unwrap();
        assert_eq!(
            exec(
                "slimenrf",
                "capabilities",
                CustomCommandLease::SharedRead,
                json!(null)
            ),
            Err(Error::Busy { operation: op })
        );
        assert_eq!(
            exec(
                "slimenrf",
                "setAllTestMode",
                CustomCommandLease::ExclusiveControl,
                json!({"enabled": true})
            ),
            Err(Error::Busy { operation: op })
        );
        // Lease exclusion precedes range validation (matching typed SetAllTestMode).
        assert_eq!(
            exec(
                "slimenrf",
                "setAllTestMode",
                CustomCommandLease::ExclusiveControl,
                json!({"enabled": true, "tps": 1001})
            ),
            Err(Error::Busy { operation: op })
        );
        drop(held);
    }

    // Mutating setAllTestMode rejects SharedRead and malformed payloads without writing to radio.
    assert!(matches!(
        exec(
            "slimenrf",
            "setAllTestMode",
            CustomCommandLease::SharedRead,
            json!({"enabled": true})
        ),
        Err(Error::InvalidArgument { .. })
    ));
    for bad in [
        json!(null),
        json!([]),
        json!([true]),
        json!([true, 250]),
        json!([false]),
        json!({}),
        json!({"enabled": "yes"}),
        json!({"enabled": true, "extra": 1}),
        json!({"enabled": true, "tps": "250"}),
        json!({"enabled": true, "tps": 1001}),
    ] {
        assert!(matches!(
            exec(
                "slimenrf",
                "setAllTestMode",
                CustomCommandLease::ExclusiveControl,
                bad
            ),
            Err(Error::InvalidArgument { .. })
        ));
    }
    assert!(radio.writes.lock().unwrap().is_empty());

    // Valid setAllTestMode matches ReceiverAction::SetAllTestMode wire format and outcomes.
    for (lease, payload, opcode, expected_payload) in [
        (
            CustomCommandLease::ExclusiveControl,
            json!({"enabled": true}),
            0x1f,
            &[0, 0][..],
        ),
        (
            CustomCommandLease::ExclusiveControl,
            json!({"enabled": true, "tps": 250}),
            0x1f,
            &[250, 0],
        ),
        (
            CustomCommandLease::ExclusiveSession,
            json!({"enabled": true, "tps": 1000}),
            0x1f,
            &[0xe8, 3],
        ),
        (
            CustomCommandLease::ExclusiveControl,
            json!({"enabled": false}),
            0x20,
            &[],
        ),
    ] {
        assert_eq!(
            exec("slimenrf", "setAllTestMode", lease, payload),
            Ok(Outcome::Complete)
        );
        let wire = radio.writes.lock().unwrap().pop().unwrap();
        assert_eq!((wire[2], wire[4]), (opcode, 0xff));
        assert_eq!(&wire[5..5 + expected_payload.len()], expected_payload);
    }

    *radio.reply_status.lock().unwrap() = Some(HidCmdStatus::NotFound);
    assert_eq!(
        exec(
            "slimenrf",
            "setAllTestMode",
            CustomCommandLease::ExclusiveControl,
            json!({"enabled": true, "tps": 200})
        ),
        Ok(Outcome::Accepted)
    );
    *radio.reply_status.lock().unwrap() = None;

    // Legacy receiver reports read-only capabilities and rejects setAllTestMode.
    radio.live.lock().unwrap()[0].binary_cmd_supported = Some(false);
    assert_eq!(
        exec(
            "slimenrf",
            "capabilities",
            CustomCommandLease::SharedRead,
            json!({})
        ),
        Ok(Outcome::CustomPayload {
            namespace: "slimenrf".into(),
            data: json!({
                "family": "slimeNrfLegacy",
                "commands": ["capabilities"],
                "setAllTestMode": false,
                "relayDiagnostics": false,
            }),
        })
    );
    assert_eq!(
        exec(
            "slimenrf",
            "setAllTestMode",
            CustomCommandLease::ExclusiveControl,
            json!({"enabled": true})
        ),
        Err(Error::Unsupported)
    );
    // Capability check precedes range validation on legacy receivers (matching typed SetAllTestMode).
    assert_eq!(
        exec(
            "slimenrf",
            "setAllTestMode",
            CustomCommandLease::ExclusiveControl,
            json!({"enabled": true, "tps": 1001})
        ),
        Err(Error::Unsupported)
    );

    // Disconnected receiver reports NotConnected.
    radio.live.lock().unwrap().clear();
    assert_eq!(
        exec(
            "slimenrf",
            "capabilities",
            CustomCommandLease::SharedRead,
            json!(null)
        ),
        Err(Error::NotConnected)
    );
}

#[test]
fn tracker_custom_slimenrf_commands_work_on_wireless_and_enforce_leases() {
    use serde_json::json;

    let (radio, provider) = fixture();
    let coordinator = DeviceOperationCoordinator::new();
    let exec = |namespace: &str, command: &str, lease, payload| {
        provider.execute(
            &coordinator,
            tracker(TrackerAction::Custom {
                namespace: namespace.into(),
                command: command.into(),
                lease,
                payload,
            }),
        )
    };

    assert_eq!(
        exec(
            "foreign",
            "capabilities",
            CustomCommandLease::SharedRead,
            json!(null)
        ),
        Err(Error::Unsupported)
    );
    assert_eq!(
        exec(
            "slimenrf",
            "noSuchCommand",
            CustomCommandLease::SharedRead,
            json!({})
        ),
        Err(Error::Unsupported)
    );

    // SharedRead coexistence on wireless tracker capabilities.
    let shared_rx = coordinator
        .try_acquire_receiver_custom("rx", CustomCommandLease::SharedRead)
        .unwrap();
    assert_eq!(
        exec(
            "slimenrf",
            "capabilities",
            CustomCommandLease::SharedRead,
            json!(null)
        ),
        Ok(Outcome::CustomPayload {
            namespace: "slimenrf".into(),
            data: json!({
                "family": "slimeNrfCustom",
                "commands": ["capabilities", "meow", "setTdma", "setTestMode", "setTcal"],
                "meow": true,
                "setTdma": true,
                "setTestMode": true,
                "setTestModeTps": true,
                "setTcal": true,
            }),
        })
    );
    assert_eq!(
        exec(
            "slimenrf",
            "meow",
            CustomCommandLease::ExclusiveControl,
            json!({})
        ),
        Err(Error::Busy {
            operation: DeviceOperation::DeviceAction,
        })
    );
    drop(shared_rx);

    // Active OTA / calibration blocks both SharedRead and ExclusiveControl.
    for op in [
        DeviceOperation::WirelessOta,
        DeviceOperation::WirelessCalibration,
    ] {
        let held = coordinator
            .try_acquire_tracker(&wireless_target("rx", PAIR), op)
            .unwrap();
        assert_eq!(
            exec(
                "slimenrf",
                "capabilities",
                CustomCommandLease::SharedRead,
                json!({})
            ),
            Err(Error::Busy { operation: op })
        );
        assert_eq!(
            exec(
                "slimenrf",
                "setTdma",
                CustomCommandLease::ExclusiveControl,
                json!({"enabled": true})
            ),
            Err(Error::Busy { operation: op })
        );
        assert_eq!(
            exec(
                "slimenrf",
                "setTestMode",
                CustomCommandLease::ExclusiveControl,
                json!({"enabled": true, "tps": 1001})
            ),
            Err(Error::Busy { operation: op })
        );
        drop(held);
    }

    // Mutating commands reject SharedRead and malformed payloads without touching radio.
    for (cmd, valid_payload) in [
        ("meow", json!({})),
        ("setTdma", json!({"enabled": true})),
        ("setTestMode", json!({"enabled": true, "tps": 200})),
        (
            "setTcal",
            json!({"setting": "compensation", "enabled": true}),
        ),
    ] {
        assert!(matches!(
            exec(
                "slimenrf",
                cmd,
                CustomCommandLease::SharedRead,
                valid_payload
            ),
            Err(Error::InvalidArgument { .. })
        ));
    }
    for (cmd, bad_payload) in [
        ("meow", json!({"extra": 1})),
        ("meow", json!(123)),
        ("setTdma", json!({})),
        ("setTdma", json!([true])),
        ("setTdma", json!([false])),
        ("setTdma", json!({"enabled": true, "extra": 1})),
        ("setTestMode", json!([true, 250])),
        ("setTestMode", json!([true])),
        ("setTestMode", json!({"enabled": true, "extra": 1})),
        ("setTestMode", json!({"enabled": true, "tps": 1001})),
        ("setTcal", json!(["onBoot", true])),
        ("setTcal", json!(["compensation", false])),
        ("setTcal", json!({"setting": "unknown", "enabled": true})),
        (
            "setTcal",
            json!({"setting": "onBoot", "enabled": true, "extra": false}),
        ),
    ] {
        assert!(matches!(
            exec(
                "slimenrf",
                cmd,
                CustomCommandLease::ExclusiveControl,
                bad_payload
            ),
            Err(Error::InvalidArgument { .. })
        ));
    }
    assert!(radio.writes.lock().unwrap().is_empty());

    // Valid mutating custom commands emit the exact same HID packets as typed TrackerAction.
    for (cmd, lease, payload, opcode, expected_payload) in [
        (
            "meow",
            CustomCommandLease::ExclusiveControl,
            json!(null),
            0x04,
            &[][..],
        ),
        (
            "meow",
            CustomCommandLease::ExclusiveSession,
            json!({}),
            0x04,
            &[],
        ),
        (
            "setTdma",
            CustomCommandLease::ExclusiveControl,
            json!({"enabled": true}),
            0x1d,
            &[],
        ),
        (
            "setTdma",
            CustomCommandLease::ExclusiveControl,
            json!({"enabled": false}),
            0x1e,
            &[],
        ),
        (
            "setTestMode",
            CustomCommandLease::ExclusiveControl,
            json!({"enabled": true}),
            0x1f,
            &[0, 0],
        ),
        (
            "setTestMode",
            CustomCommandLease::ExclusiveControl,
            json!({"enabled": true, "tps": 200}),
            0x1f,
            &[200, 0],
        ),
        (
            "setTestMode",
            CustomCommandLease::ExclusiveControl,
            json!({"enabled": false}),
            0x20,
            &[],
        ),
        (
            "setTcal",
            CustomCommandLease::ExclusiveControl,
            json!({"setting": "compensation", "enabled": true}),
            0x1b,
            &[],
        ),
        (
            "setTcal",
            CustomCommandLease::ExclusiveControl,
            json!({"setting": "compensation", "enabled": false}),
            0x1c,
            &[],
        ),
        (
            "setTcal",
            CustomCommandLease::ExclusiveControl,
            json!({"setting": "autoSampling", "enabled": true}),
            0x13,
            &[],
        ),
        (
            "setTcal",
            CustomCommandLease::ExclusiveControl,
            json!({"setting": "autoSampling", "enabled": false}),
            0x14,
            &[],
        ),
        (
            "setTcal",
            CustomCommandLease::ExclusiveControl,
            json!({"setting": "onBoot", "enabled": true}),
            0x16,
            &[],
        ),
        (
            "setTcal",
            CustomCommandLease::ExclusiveControl,
            json!({"setting": "onBoot", "enabled": false}),
            0x17,
            &[],
        ),
    ] {
        assert_eq!(
            exec("slimenrf", cmd, lease, payload),
            Ok(Outcome::Dispatched)
        );
        let wire = radio.writes.lock().unwrap().pop().unwrap();
        assert_eq!((wire[2], wire[4]), (opcode, PAIR.slot));
        assert_eq!(&wire[5..5 + expected_payload.len()], expected_payload);
    }

    // Legacy receiver reports capabilities-only and rejects mutating commands.
    radio.live.lock().unwrap()[0].binary_cmd_supported = Some(false);
    assert_eq!(
        exec(
            "slimenrf",
            "capabilities",
            CustomCommandLease::SharedRead,
            json!({})
        ),
        Ok(Outcome::CustomPayload {
            namespace: "slimenrf".into(),
            data: json!({
                "family": "slimeNrfLegacy",
                "commands": ["capabilities"],
                "meow": false,
                "setTdma": false,
                "setTestMode": false,
                "setTestModeTps": false,
                "setTcal": false,
            }),
        })
    );
    assert_eq!(
        exec(
            "slimenrf",
            "meow",
            CustomCommandLease::ExclusiveControl,
            json!({})
        ),
        Err(Error::Unsupported)
    );
    assert_eq!(
        exec(
            "slimenrf",
            "setTestMode",
            CustomCommandLease::ExclusiveControl,
            json!({"enabled": true, "tps": 1001})
        ),
        Err(Error::Unsupported)
    );

    // Reused radio slot invalidates target even for capabilities.
    radio.live.lock().unwrap()[0].paired_trackers[0].rf_addr = [9; 6];
    assert_eq!(
        exec(
            "slimenrf",
            "capabilities",
            CustomCommandLease::SharedRead,
            json!(null)
        ),
        Err(Error::TargetChanged)
    );
}

#[test]
fn direct_serial_custom_slimenrf_commands_dispatch_and_enforce_leases() {
    use serde_json::json;

    let (radio, provider) = fixture();
    let usb = Arc::new(Usb::default());
    let coordinator = DeviceOperationCoordinator::new();
    let mut hub = DeviceManagementHub::with_coordinator(coordinator.clone());
    hub.register_provider(Box::new(provider.with_direct_console(usb.clone())));

    let target = FrozenTrackerTarget::DirectSerial {
        port_id: "COM1".into(),
        identity: "other".into(),
        port_gen: 5,
    };
    let exec_for = |target: FrozenTrackerTarget, namespace: &str, command: &str, lease, payload| {
        hub.execute(DeviceAction::Tracker {
            target,
            action: TrackerAction::Custom {
                namespace: namespace.into(),
                command: command.into(),
                lease,
                payload,
            },
        })
    };

    // SharedRead capabilities query works without opening serial and coexists with SharedRead.
    let shared_hold = coordinator
        .try_acquire_tracker_custom(&target, CustomCommandLease::SharedRead)
        .unwrap();
    assert_eq!(
        exec_for(
            target.clone(),
            "slimenrf",
            "capabilities",
            CustomCommandLease::SharedRead,
            json!(null),
        ),
        Ok(Outcome::CustomPayload {
            namespace: "slimenrf".into(),
            data: json!({
                "family": "slimeNrfUsbDirect",
                "commands": ["capabilities", "meow", "setTdma", "setTestMode", "setTcal"],
                "meow": true,
                "setTdma": true,
                "setTestMode": true,
                "setTestModeTps": false,
                "setTcal": true,
            }),
        })
    );
    assert!(usb.0.lock().unwrap().is_empty());
    drop(shared_hold);

    // Active WiredCalibration blocks both SharedRead capabilities and ExclusiveControl mutations.
    let cal_hold = coordinator
        .try_acquire_tracker(&target, DeviceOperation::WiredCalibration)
        .unwrap();
    assert_eq!(
        exec_for(
            target.clone(),
            "slimenrf",
            "capabilities",
            CustomCommandLease::SharedRead,
            json!({}),
        ),
        Err(Error::Busy {
            operation: DeviceOperation::WiredCalibration,
        })
    );
    assert_eq!(
        exec_for(
            target.clone(),
            "slimenrf",
            "meow",
            CustomCommandLease::ExclusiveControl,
            json!({}),
        ),
        Err(Error::Busy {
            operation: DeviceOperation::WiredCalibration,
        })
    );
    drop(cal_hold);

    // Validation & foreign namespace checks.
    assert_eq!(
        exec_for(
            target.clone(),
            "foreign",
            "capabilities",
            CustomCommandLease::SharedRead,
            json!({}),
        ),
        Err(Error::Unsupported)
    );
    assert!(matches!(
        exec_for(
            target.clone(),
            "slimenrf",
            "meow",
            CustomCommandLease::SharedRead,
            json!({}),
        ),
        Err(Error::InvalidArgument { .. })
    ));
    assert!(matches!(
        exec_for(
            target.clone(),
            "slimenrf",
            "setTestMode",
            CustomCommandLease::ExclusiveControl,
            json!({"enabled": true, "tps": 200}),
        ),
        Err(Error::InvalidArgument { .. })
    ));
    assert!(matches!(
        exec_for(
            target.clone(),
            "slimenrf",
            "setTdma",
            CustomCommandLease::ExclusiveControl,
            json!({"enabled": true, "extra": 1}),
        ),
        Err(Error::InvalidArgument { .. })
    ));
    for (cmd, bad_array) in [
        ("setTdma", json!([true])),
        ("setTestMode", json!([true, 0])),
        ("setTcal", json!(["onBoot", true])),
    ] {
        assert!(matches!(
            exec_for(
                target.clone(),
                "slimenrf",
                cmd,
                CustomCommandLease::ExclusiveControl,
                bad_array,
            ),
            Err(Error::InvalidArgument { .. })
        ));
    }

    // Stale port generation fails with TargetChanged.
    let stale = FrozenTrackerTarget::DirectSerial {
        port_id: "COM1".into(),
        identity: "other".into(),
        port_gen: 4,
    };
    assert_eq!(
        exec_for(
            stale,
            "slimenrf",
            "capabilities",
            CustomCommandLease::SharedRead,
            json!(null),
        ),
        Err(Error::TargetChanged)
    );

    // Mutating commands dispatch identical serial lines to typed TrackerAction.
    for (cmd, lease, payload) in [
        ("meow", CustomCommandLease::ExclusiveControl, json!(null)),
        (
            "setTdma",
            CustomCommandLease::ExclusiveControl,
            json!({"enabled": true}),
        ),
        (
            "setTdma",
            CustomCommandLease::ExclusiveControl,
            json!({"enabled": false}),
        ),
        (
            "setTestMode",
            CustomCommandLease::ExclusiveControl,
            json!({"enabled": true}),
        ),
        (
            "setTestMode",
            CustomCommandLease::ExclusiveSession,
            json!({"enabled": true, "tps": 0}),
        ),
        (
            "setTestMode",
            CustomCommandLease::ExclusiveControl,
            json!({"enabled": false}),
        ),
        (
            "setTcal",
            CustomCommandLease::ExclusiveControl,
            json!({"setting": "compensation", "enabled": true}),
        ),
        (
            "setTcal",
            CustomCommandLease::ExclusiveControl,
            json!({"setting": "autoSampling", "enabled": false}),
        ),
        (
            "setTcal",
            CustomCommandLease::ExclusiveControl,
            json!({"setting": "onBoot", "enabled": true}),
        ),
    ] {
        assert_eq!(
            exec_for(target.clone(), "slimenrf", cmd, lease, payload),
            Ok(Outcome::Dispatched)
        );
    }

    assert_eq!(
        *usb.0.lock().unwrap(),
        [
            "COM1:meow",
            "COM1:tdma on",
            "COM1:tdma off",
            "COM1:test on",
            "COM1:test on",
            "COM1:test off",
            "COM1:tcal on",
            "COM1:tcal auto off",
            "COM1:tcal boot on",
        ]
    );
    assert!(radio.writes.lock().unwrap().is_empty());
}

#[test]
fn direct_usb_capabilities_and_cross_route_leases_track_physical_tracker() {
    use serde_json::json;

    struct LiveUsb(Mutex<Vec<DirectTracker>>);
    impl DirectConsole for LiveUsb {
        fn trackers(&self) -> Vec<DirectTracker> {
            self.0.lock().unwrap().clone()
        }
        fn send_line(&self, _: &DirectTracker, _: &str) -> Result<mpsc::Receiver<String>, Error> {
            Ok(mpsc::channel().1)
        }
    }

    let (_, provider) = fixture();
    let physical_id = "hid:010203040506";
    let usb = Arc::new(LiveUsb(Mutex::new(vec![DirectTracker {
        port_id: "COM9".into(),
        port_gen: 1,
        identity: physical_id.into(),
        has_mag: true,
    }])));
    let provider = provider.with_direct_console(usb.clone());
    let coordinator = DeviceOperationCoordinator::new();
    let radio_target = wireless_target("rx", PAIR);
    let direct_target = FrozenTrackerTarget::DirectSerial {
        port_id: "COM9".into(),
        port_gen: 1,
        identity: physical_id.into(),
    };
    let custom = |target: FrozenTrackerTarget, command: &str, lease| {
        provider.execute(
            &coordinator,
            DeviceAction::Tracker {
                target,
                action: TrackerAction::Custom {
                    namespace: "slimenrf".into(),
                    command: command.into(),
                    lease,
                    payload: json!(null),
                },
            },
        )
    };

    // Wireless calibration / OTA blocks direct USB custom and typed actions for the same tracker.
    for op in [
        DeviceOperation::WirelessCalibration,
        DeviceOperation::WirelessOta,
    ] {
        let held = coordinator.try_acquire_tracker(&radio_target, op).unwrap();
        assert_eq!(
            custom(
                direct_target.clone(),
                "capabilities",
                CustomCommandLease::SharedRead
            ),
            Err(Error::Busy { operation: op })
        );
        assert_eq!(
            custom(
                direct_target.clone(),
                "meow",
                CustomCommandLease::ExclusiveControl
            ),
            Err(Error::Busy { operation: op })
        );
        assert_eq!(
            provider.execute(
                &coordinator,
                DeviceAction::Tracker {
                    target: direct_target.clone(),
                    action: TrackerAction::Meow,
                },
            ),
            Err(Error::Busy { operation: op })
        );
        drop(held);
    }

    // Direct USB calibration blocks wireless custom and typed actions for the same tracker.
    let wired = coordinator
        .try_acquire_tracker(&direct_target, DeviceOperation::WiredCalibration)
        .unwrap();
    assert_eq!(
        custom(
            radio_target.clone(),
            "capabilities",
            CustomCommandLease::SharedRead
        ),
        Err(Error::Busy {
            operation: DeviceOperation::WiredCalibration,
        })
    );
    assert_eq!(
        custom(
            radio_target.clone(),
            "meow",
            CustomCommandLease::ExclusiveControl
        ),
        Err(Error::Busy {
            operation: DeviceOperation::WiredCalibration,
        })
    );
    assert_eq!(
        provider.execute(&coordinator, tracker(TrackerAction::Meow)),
        Err(Error::Busy {
            operation: DeviceOperation::WiredCalibration,
        })
    );
    drop(wired);

    // Direct USB capabilities succeeds while connected, then catches disconnect and replacement.
    assert!(matches!(
        custom(
            direct_target.clone(),
            "capabilities",
            CustomCommandLease::SharedRead
        ),
        Ok(Outcome::CustomPayload { .. })
    ));
    usb.0.lock().unwrap().clear();
    assert_eq!(
        custom(
            direct_target.clone(),
            "capabilities",
            CustomCommandLease::SharedRead
        ),
        Err(Error::NotConnected)
    );
    *usb.0.lock().unwrap() = vec![DirectTracker {
        port_id: "COM9".into(),
        port_gen: 2,
        identity: physical_id.into(),
        has_mag: true,
    }];
    assert_eq!(
        custom(
            direct_target.clone(),
            "capabilities",
            CustomCommandLease::SharedRead
        ),
        Err(Error::TargetChanged)
    );
    *usb.0.lock().unwrap() = vec![DirectTracker {
        port_id: "COM9".into(),
        port_gen: 1,
        identity: "hid:070707070707".into(),
        has_mag: true,
    }];
    assert_eq!(
        custom(
            direct_target,
            "capabilities",
            CustomCommandLease::SharedRead
        ),
        Err(Error::TargetChanged)
    );
}

#[test]
fn custom_commands_prioritize_lease_and_target_checks_over_validation_and_namespace() {
    use serde_json::json;

    struct LiveUsb(Mutex<Vec<DirectTracker>>);
    impl DirectConsole for LiveUsb {
        fn trackers(&self) -> Vec<DirectTracker> {
            self.0.lock().unwrap().clone()
        }
        fn send_line(&self, _: &DirectTracker, _: &str) -> Result<mpsc::Receiver<String>, Error> {
            Ok(mpsc::channel().1)
        }
    }

    let (_, provider) = fixture();
    let usb = Arc::new(LiveUsb(Mutex::new(Vec::new())));
    let provider = provider.with_direct_console(usb.clone());
    let coordinator = DeviceOperationCoordinator::new();

    // Receiver: malformed setAllTestMode payload, SharedRead, and unknown namespace all return
    // Busy during active WirelessOta instead of InvalidArgument / Unsupported.
    let ota = coordinator
        .try_acquire_receiver("rx", DeviceOperation::WirelessOta)
        .unwrap();
    for (namespace, command, lease, payload) in [
        (
            "slimenrf",
            "setAllTestMode",
            CustomCommandLease::ExclusiveControl,
            json!({"enabled": "not-a-bool"}),
        ),
        (
            "slimenrf",
            "setAllTestMode",
            CustomCommandLease::SharedRead,
            json!({"enabled": true}),
        ),
        (
            "unknown",
            "anything",
            CustomCommandLease::SharedRead,
            json!({"bad": 1}),
        ),
    ] {
        assert_eq!(
            provider.execute(
                &coordinator,
                receiver(ReceiverAction::Custom {
                    namespace: namespace.into(),
                    command: command.into(),
                    lease,
                    payload,
                }),
            ),
            Err(Error::Busy {
                operation: DeviceOperation::WirelessOta,
            })
        );
    }
    drop(ota);

    // Direct USB tracker: disconnected tracker returns NotConnected even with malformed payloads
    // or unknown namespace, and returns Busy during active WirelessCalibration on the same tracker.
    let radio_target = wireless_target("rx", PAIR);
    let direct_target = FrozenTrackerTarget::DirectSerial {
        port_id: "COM7".into(),
        port_gen: 1,
        identity: "010203040506".into(),
    };
    let exec_direct = |namespace: &str, command: &str, lease, payload| {
        provider.execute(
            &coordinator,
            DeviceAction::Tracker {
                target: direct_target.clone(),
                action: TrackerAction::Custom {
                    namespace: namespace.into(),
                    command: command.into(),
                    lease,
                    payload,
                },
            },
        )
    };

    for (namespace, command, lease, payload) in [
        (
            "slimenrf",
            "setTdma",
            CustomCommandLease::ExclusiveControl,
            json!({"enabled": "bad"}),
        ),
        (
            "slimenrf",
            "setTestMode",
            CustomCommandLease::ExclusiveControl,
            json!({"enabled": true, "tps": 200}),
        ),
        (
            "slimenrf",
            "setTdma",
            CustomCommandLease::SharedRead,
            json!({"enabled": true}),
        ),
        (
            "foreign",
            "capabilities",
            CustomCommandLease::SharedRead,
            json!({"extra": 1}),
        ),
    ] {
        assert_eq!(
            exec_direct(namespace, command, lease, payload),
            Err(Error::NotConnected)
        );
    }
    // Typed SetTestMode with unsupported TPS also checks connection before InvalidArgument.
    assert_eq!(
        provider.execute(
            &coordinator,
            DeviceAction::Tracker {
                target: direct_target.clone(),
                action: TrackerAction::SetTestMode {
                    enabled: true,
                    tps: Some(200),
                },
            },
        ),
        Err(Error::NotConnected)
    );

    // Active WirelessCalibration on hid:010203040506 blocks direct USB 010203040506 BEFORE
    // disconnection, namespace, or payload validation.
    let cal = coordinator
        .try_acquire_tracker(&radio_target, DeviceOperation::WirelessCalibration)
        .unwrap();
    for (namespace, command, lease, payload) in [
        (
            "slimenrf",
            "setTdma",
            CustomCommandLease::ExclusiveControl,
            json!({"enabled": "bad"}),
        ),
        (
            "slimenrf",
            "setTestMode",
            CustomCommandLease::SharedRead,
            json!(123),
        ),
        (
            "foreign",
            "anything",
            CustomCommandLease::SharedRead,
            json!(null),
        ),
    ] {
        assert_eq!(
            exec_direct(namespace, command, lease, payload),
            Err(Error::Busy {
                operation: DeviceOperation::WirelessCalibration,
            })
        );
    }
    drop(cal);
}

#[test]
fn direct_usb_port_move_reports_target_changed_and_bare_or_aliased_cross_route_leases_block() {
    use serde_json::json;

    struct LiveUsb(Mutex<Vec<DirectTracker>>);
    impl DirectConsole for LiveUsb {
        fn trackers(&self) -> Vec<DirectTracker> {
            self.0.lock().unwrap().clone()
        }
        fn send_line(&self, _: &DirectTracker, _: &str) -> Result<mpsc::Receiver<String>, Error> {
            Ok(mpsc::channel().1)
        }
    }

    let (radio, provider) = fixture();
    let usb = Arc::new(LiveUsb(Mutex::new(vec![
        DirectTracker {
            port_id: "COM7".into(),
            port_gen: 1,
            identity: "010203040506".into(),
            has_mag: true,
        },
        DirectTracker {
            port_id: "COM9".into(),
            port_gen: 1,
            identity: "USB-HID-SER-99".into(),
            has_mag: true,
        },
    ])));
    let provider = provider.with_direct_console(usb.clone());
    let coordinator = DeviceOperationCoordinator::new();

    let radio_target = wireless_target("rx", PAIR);
    let com7_target = FrozenTrackerTarget::DirectSerial {
        port_id: "COM7".into(),
        port_gen: 1,
        identity: "010203040506".into(),
    };
    let custom = |target: &FrozenTrackerTarget, command: &str, lease| {
        provider.execute(
            &coordinator,
            DeviceAction::Tracker {
                target: target.clone(),
                action: TrackerAction::Custom {
                    namespace: "slimenrf".into(),
                    command: command.into(),
                    lease,
                    payload: json!(null),
                },
            },
        )
    };

    // Wireless hid:010203040506 <-> Direct USB 010203040506 cross-route exclusion.
    for op in [
        DeviceOperation::WirelessCalibration,
        DeviceOperation::WirelessOta,
    ] {
        let held = coordinator.try_acquire_tracker(&radio_target, op).unwrap();
        assert_eq!(
            custom(&com7_target, "capabilities", CustomCommandLease::SharedRead),
            Err(Error::Busy { operation: op })
        );
        assert_eq!(
            custom(&com7_target, "meow", CustomCommandLease::ExclusiveControl),
            Err(Error::Busy { operation: op })
        );
        drop(held);
    }
    let wired = coordinator
        .try_acquire_tracker(&com7_target, DeviceOperation::WiredCalibration)
        .unwrap();
    assert_eq!(
        custom(
            &radio_target,
            "capabilities",
            CustomCommandLease::SharedRead
        ),
        Err(Error::Busy {
            operation: DeviceOperation::WiredCalibration,
        })
    );
    assert_eq!(
        custom(&radio_target, "meow", CustomCommandLease::ExclusiveControl),
        Err(Error::Busy {
            operation: DeviceOperation::WiredCalibration,
        })
    );
    drop(wired);

    // Arbitrary USB serial mapped via direct-HID route excludes wireless in both directions.
    radio.live.lock().unwrap().push(ReceiverControlSnapshot {
        serial: "USB-HID-SER-99".into(),
        protocol_version: Some(2),
        input_only: true,
        usb_ids: Some((0x1209, 0x7692)),
        product: None,
        remote_forwarded: false,
        binary_cmd_supported: None,
        tracker_events_supported: false,
        paired_trackers: vec![PAIR],
    });
    let com9_target = FrozenTrackerTarget::DirectSerial {
        port_id: "COM9".into(),
        port_gen: 1,
        identity: "USB-HID-SER-99".into(),
    };
    let wireless_ota = coordinator
        .try_acquire_tracker(&radio_target, DeviceOperation::WirelessOta)
        .unwrap();
    assert_eq!(
        custom(&com9_target, "capabilities", CustomCommandLease::SharedRead),
        Err(Error::Busy {
            operation: DeviceOperation::WirelessOta,
        })
    );
    drop(wireless_ota);

    let wired_assoc = coordinator
        .try_acquire_tracker(&com9_target, DeviceOperation::WiredCalibration)
        .unwrap();
    assert_eq!(
        custom(&radio_target, "meow", CustomCommandLease::ExclusiveControl),
        Err(Error::Busy {
            operation: DeviceOperation::WiredCalibration,
        })
    );
    drop(wired_assoc);

    // Moving the same USB tracker from COM7 to COM8 reports TargetChanged instead of NotConnected.
    assert!(matches!(
        custom(&com7_target, "capabilities", CustomCommandLease::SharedRead),
        Ok(Outcome::CustomPayload { .. })
    ));
    *usb.0.lock().unwrap() = vec![DirectTracker {
        port_id: "COM8".into(),
        port_gen: 2,
        identity: "010203040506".to_ascii_lowercase().into(),
        has_mag: true,
    }];
    assert_eq!(
        custom(&com7_target, "capabilities", CustomCommandLease::SharedRead),
        Err(Error::TargetChanged)
    );
}

#[test]
fn transient_discovery_error_does_not_abort_active_wired_calibration() {
    use std::time::Duration;

    use dangofbt_host_core::SensorCalibrationProvider;

    struct FlakyDiscoveryConsole {
        fail_discovery: Arc<Mutex<bool>>,
        lines: Mutex<Option<mpsc::Receiver<String>>>,
    }

    impl DirectConsole for FlakyDiscoveryConsole {
        fn trackers(&self) -> Vec<DirectTracker> {
            vec![DirectTracker {
                port_id: "COM7".into(),
                port_gen: 1,
                identity: "010203040506".into(),
                has_mag: true,
            }]
        }

        fn try_trackers(&self) -> Result<Vec<DirectTracker>, Error> {
            if *self.fail_discovery.lock().unwrap() {
                return Err(Error::Transport {
                    reason: "udev busy".into(),
                });
            }
            Ok(self.trackers())
        }

        fn send_line(&self, _: &DirectTracker, _: &str) -> Result<mpsc::Receiver<String>, Error> {
            Ok(self.lines.lock().unwrap().take().unwrap())
        }
    }

    let fail_discovery = Arc::new(Mutex::new(false));
    let (tx, rx) = mpsc::channel();
    let console = Arc::new(FlakyDiscoveryConsole {
        fail_discovery: Arc::clone(&fail_discovery),
        lines: Mutex::new(Some(rx)),
    });
    let (_, provider) = fixture();
    let provider = provider.with_direct_console(console);
    let coordinator = DeviceOperationCoordinator::new();
    let target = FrozenTrackerTarget::DirectSerial {
        port_id: "COM7".into(),
        port_gen: 1,
        identity: "010203040506".into(),
    };

    let session = provider
        .calibration()
        .start_calibration(
            &coordinator,
            target,
            SensorCalibrationKind::MagnetometerManual,
        )
        .unwrap();

    // Inject transient discovery failure while calibration is actively observing.
    *fail_discovery.lock().unwrap() = true;
    tx.send("cal_mag: Mag cal requested".into()).unwrap();
    std::thread::sleep(Duration::from_millis(80));
    let mid = provider
        .calibration()
        .calibration_session(session.session_id)
        .unwrap();
    assert!(mid.observing);
    assert!(mid.evidence.tracker_accepted);

    // Complete calibration while discovery recovers; must reach Applied, not Uncertain/TargetChanged.
    tx.send("cal_mag: Finished calibration".into()).unwrap();
    *fail_discovery.lock().unwrap() = false;
    let mut final_stage = None;
    for _ in 0..40 {
        let snap = provider
            .calibration()
            .calibration_session(session.session_id)
            .unwrap();
        if snap.stage == CalibrationStage::Applied {
            final_stage = Some(snap.stage);
            break;
        }
        std::thread::sleep(Duration::from_millis(25));
    }
    assert_eq!(final_stage, Some(CalibrationStage::Applied));
    let _ = provider
        .calibration()
        .stop_observation(session.session_id)
        .unwrap();
}
