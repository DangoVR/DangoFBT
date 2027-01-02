use std::slice::from_ref;
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
use std::sync::{Arc, Condvar, Mutex, mpsc};
use std::time::Duration;

use super::discovery::probe_targets;
use super::esb_ota::{
    EsbTarget, EsbUpdate, Inspection, Radio, Report, Tracker, receiver_update_support,
    supports_tracker_esb_ota, tests as esb,
};
use super::{
    BoardCatalog, DeviceActionError, DeviceOperationCoordinator, FirmwareCandidateSnapshot,
    FirmwareJobState, FirmwareMethod, FirmwareTarget, FirmwareUpdateKind, FirmwareUpdateProvider,
    FrozenTrackerTarget, Inventory, UnifiedFirmwareHub,
};
use dangofbt_domain::{
    ActiveStatus, DongleId, HardwareTrackerId, Revision, TrackerHardwareMeta, TrackerIdentity,
    TrackerStatus,
};
use dangofbt_host_core::{BootloaderDeviceKind, ProtocolFamily, ReceiverUpdateSupport};
use dangofbt_protocol::FirmwareInfo;
use dangofbt_protocol::hid::RECEIVER_OTA_ID;
use dangofbt_state::{TrackerRegistry, TrackerSummary};
use dangofbt_transport_slimenrf::{PairedSlotInfo, ReceiverControlSnapshot};
use serde_json::json;

const PAIR: PairedSlotInfo = PairedSlotInfo {
    slot: 5,
    rf_addr: [1, 2, 3, 4, 5, 6],
};
const TRACKER: Tracker = Some((PAIR.slot, PAIR.rf_addr));

fn receiver(serial: &str) -> ReceiverControlSnapshot {
    ReceiverControlSnapshot {
        serial: serial.into(),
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

fn paired_row(pair: PairedSlotInfo) -> TrackerSummary {
    let mut registry = TrackerRegistry::default();
    let key = registry.register(
        TrackerIdentity::Persistent(HardwareTrackerId::HidRadio {
            wireless_addr: pair.rf_addr,
        }),
        Revision(1),
    );
    let mut row = registry.remove(key).unwrap();
    row.dongle_id = Some(DongleId("rx1".into()));
    row.hardware = Some(
        TrackerHardwareMeta {
            pairing_id: Some(pair.slot),
            ..Default::default()
        }
        .into(),
    );
    row
}

#[test]
fn receiver_is_always_probed_but_only_live_radio_routes_follow_it() {
    let pair = PAIR;
    let receiver = receiver("rx1");
    let both = [None, TRACKER];
    assert!(probe_targets(&receiver, None).eq(both));
    assert!(probe_targets(&receiver, Some(&[])).eq([None]));

    let mut row = paired_row(pair);
    for status in [
        TrackerStatus::Active(ActiveStatus::Sleeping),
        TrackerStatus::Active(ActiveStatus::TimedOut),
        TrackerStatus::Disconnected,
    ] {
        row.status = status;
        assert!(probe_targets(&receiver, Some(from_ref(&row))).eq([None]));
    }
    row.status = TrackerStatus::Active(ActiveStatus::Ok);
    let live = Some(from_ref(&row));
    assert!(probe_targets(&receiver, live).eq(both));
    let mut other = receiver;
    other.serial = "rx2".into();
    assert!(probe_targets(&other, live).eq([None]));
    other.serial = "rx1".into();
    other.paired_trackers[0].slot += 1;
    assert!(probe_targets(&other, live).eq([None]));
    other.paired_trackers[0] = PairedSlotInfo {
        rf_addr: [7; 6],
        ..pair
    };
    assert!(probe_targets(&other, live).eq([None]));
}

#[test]
fn radio_build_metadata_survives_selection_for_both_update_kinds() {
    let device = EsbTarget {
        serial: "rx1".into(),
        tracker: None,
        info: FirmwareInfo {
            firmware_version: "1.2.3".into(),
            firmware_date: "2026-12-06".into(),
            build_time: "12:34:56".into(),
            firmware_size: 131072,
            bootloader_type: 1,
            bootloader_version: Some([0, 11, 4]),
            ota_protocol_version: 1,
            board_target: "promicro_uf2/nrf52840".into(),
            flash_base: 0x1000,
        },
    };
    let mut inventory = Inventory::default();
    inventory.radio(
        &BoardCatalog::load().unwrap(),
        device,
        ProtocolFamily::SlimeNrfCustom,
    );
    let candidates = inventory.snapshots();
    for (kind, current) in [
        (FirmwareUpdateKind::Application, "1.2.3"),
        (FirmwareUpdateKind::Bootloader, "0.11.4"),
    ] {
        let candidate = candidates.iter().find(|c| c.kind == kind).unwrap();
        let wire = json!(candidate);
        assert_eq!(wire["currentVersion"], current);
        assert_eq!(wire["firmwareDate"], "2026-12-06");
        assert_eq!(wire["buildTime"], "12:34:56");
        assert_eq!(wire["firmwareSize"], 131072);
        assert_eq!(wire["bootloaderType"], "UF2");
        assert_eq!(wire["bootloaderVersion"], "0.11.4");
        let selected: FirmwareCandidateSnapshot = serde_json::from_value(wire).unwrap();
        inventory.endpoint(&selected).unwrap();
    }
}

#[derive(Debug)]
struct TransferGate {
    started: mpsc::Sender<()>,
    finish: mpsc::Receiver<FirmwareJobState>,
}

#[derive(Debug, Default)]
struct TestRadio {
    receivers: Mutex<Vec<ReceiverControlSnapshot>>,
    batches: Mutex<Vec<(String, Vec<Tracker>)>>,
    wait_for_peer: AtomicBool,
    arrived: Condvar,
    unavailable: AtomicBool,
    silent_slot: Mutex<Option<u8>>,
    version: AtomicU8,
    transfer: Mutex<Option<TransferGate>>,
    scenario: Option<(esb::Scenario, mpsc::Sender<()>)>,
}

impl TestRadio {
    fn device(&self, serial: &str, tracker: Tracker) -> EsbTarget {
        let mut device = esb::target(tracker.map_or(RECEIVER_OTA_ID, |(slot, _)| slot));
        device.serial = serial.into();
        device.tracker = tracker;
        if self.scenario.is_none() {
            device.info.firmware_version = format!("1.0.{}", self.version.load(Ordering::Relaxed));
        }
        device
    }

    fn take_batches(&self) -> Vec<(String, Vec<Tracker>)> {
        let mut batches = std::mem::take(&mut *self.batches.lock().unwrap());
        batches.sort_by(|a, b| a.0.cmp(&b.0));
        batches
    }

    fn start_update(
        &self,
        hub: &UnifiedFirmwareHub,
        candidate: &FirmwareCandidateSnapshot,
    ) -> (u64, mpsc::Sender<FirmwareJobState>) {
        let (started, ready) = mpsc::channel();
        let (finish, outcome) = mpsc::channel();
        *self.transfer.lock().unwrap() = Some(TransferGate {
            started,
            finish: outcome,
        });
        let image = hub
            .stage_image(candidate, "explicit.uf2", esb::application_image().to_vec())
            .unwrap();
        let id = hub
            .start_firmware_update(&DeviceOperationCoordinator::new(), candidate, &image)
            .unwrap();
        ready.recv_timeout(Duration::from_secs(5)).unwrap();
        (id, finish)
    }
}

impl Radio for TestRadio {
    fn snapshots(&self) -> Vec<ReceiverControlSnapshot> {
        self.receivers.lock().unwrap().clone()
    }

    fn inspect_many(
        &self,
        serial: &str,
        targets: &[Tracker],
    ) -> Result<Vec<Inspection>, DeviceActionError> {
        let mut batches = self.batches.lock().unwrap();
        batches.push((serial.into(), targets.to_vec()));
        if self.unavailable.load(Ordering::Relaxed) {
            return Err(DeviceActionError::NotConnected);
        }
        if self.wait_for_peer.load(Ordering::Relaxed) {
            self.arrived.notify_all();
            let (seen, _) = self
                .arrived
                .wait_timeout_while(batches, Duration::from_secs(5), |seen| seen.len() < 2)
                .unwrap();
            assert_eq!(seen.len(), 2, "receiver probes must overlap");
        }
        let silent = *self.silent_slot.lock().unwrap();
        Ok(targets
            .iter()
            .map(|&tracker| {
                let result = if tracker.is_some_and(|(slot, _)| Some(slot) == silent) {
                    Err(DeviceActionError::TimedOut)
                } else {
                    Ok(self.device(serial, tracker))
                };
                (tracker, result)
            })
            .collect())
    }

    fn inspect_receiver(&self, serial: &str) -> Result<EsbTarget, DeviceActionError> {
        Ok(self.device(serial, None))
    }

    fn execute(
        &self,
        coordinator: &DeviceOperationCoordinator,
        updates: &[EsbUpdate],
        cancel: &AtomicBool,
        report: &mut Report<'_>,
    ) -> Result<(), DeviceActionError> {
        if let Some((scenario, done)) = &self.scenario {
            let result = esb::execute_scenario(*scenario, coordinator, updates, cancel, report);
            done.send(()).unwrap();
            return result;
        }
        assert_eq!(updates.len(), 1);
        let gate = self.transfer.lock().unwrap().take().unwrap();
        gate.started.send(()).unwrap();
        report(0, gate.finish.recv_timeout(Duration::from_secs(5)).unwrap());
        Ok(())
    }
}

fn fixture() -> (UnifiedFirmwareHub, Arc<TestRadio>) {
    let mut hub = UnifiedFirmwareHub::new().unwrap();
    let radio = Arc::new(TestRadio::default());
    radio.receivers.lock().unwrap().push(receiver("rx1"));
    hub.receivers = Some(radio.clone());
    (hub, radio)
}

fn applications(mut candidates: Vec<FirmwareCandidateSnapshot>) -> Vec<FirmwareCandidateSnapshot> {
    candidates.retain(|candidate| {
        candidate.method == FirmwareMethod::EsbOta
            && candidate.kind == FirmwareUpdateKind::Application
    });
    candidates
}

fn expire(hub: &UnifiedFirmwareHub, tracker: Tracker) {
    let mut cache = hub.esb_cache.lock().unwrap();
    cache.get_mut(&("rx1".into(), tracker)).unwrap().queried_at -= Duration::from_secs(30);
}

#[test]
fn cached_firmware_lookup_tracks_discovery_refresh_and_pair_changes() {
    let (hub, radio) = fixture();
    let lookup = hub.cached_firmware_lookup();
    assert_eq!(lookup("rx1", None), None);
    hub.discover().unwrap();
    for tracker in [None, TRACKER] {
        assert_eq!(
            lookup("rx1", tracker),
            Some(radio.device("rx1", tracker).info)
        );
    }
    assert_eq!(lookup("rx2", None), None);
    assert_eq!(lookup("rx1", Some((PAIR.slot + 1, PAIR.rf_addr))), None);
    assert_eq!(radio.take_batches(), [("rx1".into(), vec![None, TRACKER])]);

    radio.version.store(1, Ordering::Relaxed);
    radio.receivers.lock().unwrap()[0].paired_trackers[0].rf_addr = [9; 6];
    hub.refresh_discover(Some("rx1")).unwrap();
    assert_eq!(lookup("rx1", TRACKER), None);
    let paired = Some((PAIR.slot, [9; 6]));
    assert_eq!(
        lookup("rx1", paired),
        Some(radio.device("rx1", paired).info)
    );
    assert_eq!(lookup("rx1", None).unwrap().firmware_version, "1.0.1");
}

#[test]
fn firmware_capabilities_match_discovered_kinds_for_each_role_and_layout() {
    use FirmwareUpdateKind::{Application, Bootloader};
    use ReceiverUpdateSupport::{SelfOta, WiredOnly};

    let catalog = BoardCatalog::load().unwrap();
    let discovered = |device: EsbTarget| {
        let mut inventory = Inventory::default();
        inventory.radio(&catalog, device, ProtocolFamily::SlimeNrfCustom);
        let candidates = inventory.snapshots();
        let has = |kind| candidates.iter().any(|candidate| candidate.kind == kind);
        (has(Application), has(Bootloader))
    };
    assert_eq!(receiver_update_support(None), ReceiverUpdateSupport::None);
    for slot in [PAIR.slot, RECEIVER_OTA_ID] {
        let device = esb::target(slot);
        for (protocol, loader, base, expected) in [
            (1, 1, 0x1000, (true, true)),
            (1, 0, 0x1000, (true, false)),
            (1, 3, 0, (true, false)),
            (1, 3, 0x1000, (false, false)),
            (1, 1, 0x1001, (false, false)),
            (1, 1, 0x100000, (false, false)),
            (1, 2, 0x1000, (false, false)),
            (2, 1, 0x1000, (false, false)),
        ] {
            let mut target = device.clone();
            let info = &mut target.info;
            info.ota_protocol_version = protocol;
            info.bootloader_type = loader;
            info.flash_base = base;
            if slot == RECEIVER_OTA_ID {
                let support = match expected {
                    (false, false) if loader == 2 => WiredOnly {
                        kind: BootloaderDeviceKind::OpenDfu,
                        reason: None,
                    },
                    (false, false) => ReceiverUpdateSupport::None,
                    (app, uf2_bootloader) => SelfOta {
                        app,
                        uf2_bootloader,
                    },
                };
                assert_eq!(receiver_update_support(Some(info)), support);
            } else {
                assert_eq!(supports_tracker_esb_ota(info), expected);
            }
            assert_eq!(discovered(target), expected);
        }
    }
    let mut tracker = esb::target(PAIR.slot);
    tracker.info.board_target = esb::target(RECEIVER_OTA_ID).info.board_target;
    assert_eq!(supports_tracker_esb_ota(&tracker.info), (false, false));
    assert_eq!(discovered(tracker), (false, false));
}

#[test]
fn incremental_discovery_queries_only_woken_or_expired_targets() {
    let (hub, radio) = fixture();
    let mut row = paired_row(PAIR);
    let discover_live = |row: &TrackerSummary| {
        let mut inventory = Inventory::default();
        assert_eq!(
            hub.discover_radios(radio.as_ref(), Some(from_ref(row)), &mut inventory),
            None
        );
        applications(inventory.snapshots())
    };
    row.status = TrackerStatus::Active(ActiveStatus::Sleeping);
    assert_eq!(discover_live(&row).len(), 1);
    assert_eq!(radio.take_batches(), [("rx1".into(), vec![None])]);

    row.status = TrackerStatus::Active(ActiveStatus::Ok);
    let live = discover_live(&row);
    assert_eq!(live.len(), 2);
    assert_eq!(radio.take_batches(), [("rx1".into(), vec![TRACKER])]);
    assert_eq!(applications(hub.discover().unwrap()), live);
    assert!(radio.take_batches().is_empty());

    expire(&hub, None);
    radio.version.store(1, Ordering::Relaxed);
    let refreshed = applications(hub.discover().unwrap());
    assert_eq!(radio.take_batches(), [("rx1".into(), vec![None])]);
    assert_eq!(refreshed[0].current_version.as_deref(), Some("1.0.1"));
    assert_eq!(refreshed[1], live[1]);
}

#[test]
fn discovery_discards_reassigned_unpaired_and_disconnected_cache_entries() {
    let (hub, radio) = fixture();
    let original = applications(hub.discover().unwrap());
    let full = [("rx1".into(), vec![None, TRACKER])];
    assert_eq!(radio.take_batches(), full);
    radio.receivers.lock().unwrap()[0].paired_trackers[0].rf_addr = [9; 6];
    let changed = applications(hub.discover().unwrap());
    assert!(matches!(
        changed[1].target,
        FirmwareTarget::Tracker(FrozenTrackerTarget::Wireless { rf_addr, .. }) if rf_addr == [9; 6]
    ));
    assert_eq!(
        radio.take_batches(),
        [("rx1".into(), vec![Some((5, [9; 6]))])]
    );
    assert_eq!(
        hub.stage_image(
            &original[1],
            "explicit.uf2",
            esb::application_image().to_vec()
        ),
        Err(DeviceActionError::TargetChanged)
    );
    radio.receivers.lock().unwrap()[0] = receiver("rx1");
    hub.discover().unwrap();
    assert_eq!(radio.take_batches(), [("rx1".into(), vec![TRACKER])]);

    radio.receivers.lock().unwrap()[0].paired_trackers.clear();
    assert_eq!(applications(hub.discover().unwrap()).len(), 1);
    radio.receivers.lock().unwrap()[0] = receiver("rx1");
    hub.discover().unwrap();
    assert_eq!(radio.take_batches(), [("rx1".into(), vec![TRACKER])]);

    radio.receivers.lock().unwrap().clear();
    assert!(applications(hub.discover().unwrap()).is_empty());
    radio.receivers.lock().unwrap().push(receiver("rx1"));
    assert_eq!(applications(hub.discover().unwrap()), original);
    assert_eq!(radio.take_batches(), full);
}

#[test]
fn refresh_scopes_queries_but_returns_all_receivers_in_snapshot_order() {
    let (hub, radio) = fixture();
    radio.receivers.lock().unwrap().push(receiver("rx2"));
    radio.wait_for_peer.store(true, Ordering::Relaxed);
    let original = applications(hub.discover().unwrap());
    radio.wait_for_peer.store(false, Ordering::Relaxed);
    let both = [
        ("rx1".into(), vec![None, TRACKER]),
        ("rx2".into(), vec![None, TRACKER]),
    ];
    assert_eq!(radio.take_batches(), both);
    assert_eq!(original.len(), 4);

    radio.version.store(1, Ordering::Relaxed);
    let one = applications(hub.refresh_discover(Some("rx2")).unwrap());
    assert_eq!(radio.take_batches(), &both[1..]);
    assert_eq!(one[..2], original[..2]);
    assert_eq!(one.len(), 4);
    assert!(
        one[2..]
            .iter()
            .all(|c| c.current_version.as_deref() == Some("1.0.1"))
    );

    let all = applications(hub.refresh_discover(None).unwrap());
    assert_eq!(radio.take_batches(), both);
    assert_eq!(all.len(), 4);
    assert!(
        all.iter()
            .all(|c| c.current_version.as_deref() == Some("1.0.1"))
    );
}

#[test]
fn successful_probes_survive_a_timeout_and_only_the_missing_slot_retries() {
    let (hub, radio) = fixture();
    radio.receivers.lock().unwrap()[0]
        .paired_trackers
        .push(PairedSlotInfo {
            slot: 6,
            rf_addr: [6; 6],
        });
    *radio.silent_slot.lock().unwrap() = Some(5);
    let partial = applications(hub.discover().unwrap());
    assert_eq!(partial.len(), 2);
    assert!(matches!(
        partial[1].target,
        FirmwareTarget::Tracker(FrozenTrackerTarget::Wireless { slot: 6, .. })
    ));
    assert_eq!(
        radio.take_batches(),
        [("rx1".into(), vec![None, TRACKER, Some((6, [6; 6]))])]
    );
    *radio.silent_slot.lock().unwrap() = None;
    let all = applications(hub.discover().unwrap());
    assert_eq!(radio.take_batches(), [("rx1".into(), vec![TRACKER])]);
    assert_eq!(all[0], partial[0]);
    assert_eq!(all[2], partial[1]);
}

#[test]
fn failed_reprobes_evict_expired_capabilities_for_each_failed_target() {
    let (hub, radio) = fixture();
    let lookup = hub.cached_firmware_lookup();
    hub.discover().unwrap();
    radio.take_batches();
    expire(&hub, TRACKER);
    *radio.silent_slot.lock().unwrap() = Some(PAIR.slot);
    hub.discover().unwrap();
    assert_eq!(radio.take_batches(), [("rx1".into(), vec![TRACKER])]);
    assert_eq!(lookup("rx1", TRACKER), None);
    assert_eq!(lookup("rx1", None), Some(radio.device("rx1", None).info));

    expire(&hub, None);
    radio.unavailable.store(true, Ordering::Relaxed);
    assert_eq!(
        hub.discover_radios(radio.as_ref(), None, &mut Inventory::default()),
        Some(DeviceActionError::NotConnected)
    );
    assert_eq!(radio.take_batches(), [("rx1".into(), vec![None, TRACKER])]);
    assert_eq!(lookup("rx1", None), None);
}

#[test]
fn queued_tracker_activation_keeps_each_slots_outcome_after_worker_join() {
    for scenario in [esb::Scenario::LostComplete, esb::Scenario::PeerFlashError] {
        let mut hub = UnifiedFirmwareHub::new().unwrap();
        let (done, finished) = mpsc::channel();
        let mut rx = receiver("rx");
        rx.paired_trackers = [1, 2]
            .map(|slot| PairedSlotInfo {
                slot,
                rf_addr: [slot; 6],
            })
            .into();
        hub.receivers = Some(Arc::new(TestRadio {
            receivers: Mutex::new(vec![rx]),
            scenario: Some((scenario, done)),
            ..TestRadio::default()
        }));
        let candidates = applications(hub.discover().unwrap());
        let stage = |candidate| {
            hub.stage_image(candidate, "explicit.uf2", esb::application_image().to_vec())
                .unwrap()
        };
        let a = stage(&candidates[1]);
        let b = stage(&candidates[2]);
        let coordinator = DeviceOperationCoordinator::new();
        let ids = hub
            .enqueue(&coordinator, &[(&candidates[1], &a), (&candidates[2], &b)])
            .unwrap();
        finished.recv_timeout(Duration::from_secs(5)).unwrap();
        hub.shutdown();

        assert_eq!(
            hub.firmware_job(ids[0]),
            Ok(FirmwareJobState::ActivationUnconfirmed)
        );
        let peer = hub.firmware_job(ids[1]).unwrap();
        if scenario == esb::Scenario::LostComplete {
            assert_eq!(peer, FirmwareJobState::Complete);
            assert!(coordinator.abort_cooldown_until("rx").is_some());
        } else {
            assert!(matches!(peer, FirmwareJobState::Failed { reason }
                if reason.contains("target 2 returned FlashError")));
        }
    }
}

#[test]
fn active_tracker_update_reuses_expired_info_and_keeps_other_slots_cached() {
    let (hub, radio) = fixture();
    radio.receivers.lock().unwrap()[0]
        .paired_trackers
        .push(PairedSlotInfo {
            slot: 6,
            rf_addr: [6; 6],
        });
    let original = applications(hub.discover().unwrap());
    radio.take_batches();
    let (id, finish) = radio.start_update(&hub, &original[1]);
    expire(&hub, None);
    radio.version.store(1, Ordering::Relaxed);
    assert_eq!(applications(hub.discover().unwrap()), original);
    assert!(radio.take_batches().is_empty());
    assert_eq!(
        hub.cached_firmware_lookup()("rx1", None)
            .unwrap()
            .firmware_version,
        "1.0.0"
    );

    finish.send(FirmwareJobState::Complete).unwrap();
    hub.shutdown();
    assert_eq!(hub.firmware_job(id), Ok(FirmwareJobState::Complete));
    let after = applications(hub.discover().unwrap());
    assert_eq!(radio.take_batches(), [("rx1".into(), vec![None, TRACKER])]);
    assert_eq!(after[1].current_version.as_deref(), Some("1.0.1"));
    assert_eq!(after[2], original[2]);
}

#[test]
fn fresh_discovery_after_join_can_confirm_a_receiver_reboot() {
    let (hub, radio) = fixture();
    let original = applications(hub.discover().unwrap());
    radio.take_batches();
    let (id, finish) = radio.start_update(&hub, &original[0]);
    // Refreshing while an update is active marks cached entries stale for post-update
    // re-probing without blanking the live device list or issuing radio queries.
    assert_eq!(applications(hub.refresh_discover(None).unwrap()), original);
    assert!(radio.take_batches().is_empty());
    // A transient disconnect during receiver reboot preserves cached info until reconnected.
    let saved_receivers = std::mem::take(&mut *radio.receivers.lock().unwrap());
    assert!(applications(hub.discover().unwrap()).is_empty());
    *radio.receivers.lock().unwrap() = saved_receivers;
    assert_eq!(applications(hub.discover().unwrap()), original);
    assert!(radio.take_batches().is_empty());
    finish
        .send(FirmwareJobState::ActivationUnconfirmed)
        .unwrap();
    hub.shutdown();

    radio.version.store(1, Ordering::Relaxed);
    let after = applications(hub.discover().unwrap());
    assert_eq!(radio.take_batches(), [("rx1".into(), vec![None, TRACKER])]);
    assert_eq!(hub.firmware_job(id), Ok(FirmwareJobState::Complete));
    assert_eq!(after[0].current_version.as_deref(), Some("1.0.1"));
    assert_eq!(
        hub.cached_firmware_lookup()("rx1", None),
        Some(radio.device("rx1", None).info)
    );
    assert_eq!(applications(hub.discover().unwrap()), after);
    assert!(radio.take_batches().is_empty());
}

#[test]
fn explicit_reconciliation_replaces_the_cached_unconfirmed_reply() {
    let (hub, radio) = fixture();
    let original = applications(hub.discover().unwrap());
    radio.take_batches();
    let (id, finish) = radio.start_update(&hub, &original[0]);
    finish
        .send(FirmwareJobState::ActivationUnconfirmed)
        .unwrap();
    hub.shutdown();

    assert_eq!(applications(hub.discover().unwrap()), original);
    assert_eq!(radio.take_batches(), [("rx1".into(), vec![None])]);
    radio.version.store(1, Ordering::Relaxed);
    assert_eq!(applications(hub.discover().unwrap()), original);
    assert!(radio.take_batches().is_empty());
    assert_eq!(
        hub.firmware_job(id),
        Ok(FirmwareJobState::ActivationUnconfirmed)
    );

    assert_eq!(hub.reconcile_activation(id), Ok(FirmwareJobState::Complete));
    assert_eq!(
        hub.cached_firmware_lookup()("rx1", None),
        Some(radio.device("rx1", None).info)
    );
    let after = applications(hub.discover().unwrap());
    assert!(radio.take_batches().is_empty());
    assert_eq!(after[0].current_version.as_deref(), Some("1.0.1"));
    assert_eq!(after[1], original[1]);
}
