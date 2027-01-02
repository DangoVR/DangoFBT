use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;

use super::*;
use FirmwareJobState::{ActivationUnconfirmed, Cancelled, Complete};
use FirmwareUpdateKind::{Application, Bootloader};
use dangofbt_protocol::hid_ota::OTA_DATA_MAX_PAYLOAD as PAYLOAD;

const APP_BOARD: &str = "xiao_ble/nrf52840";
const RECEIVER: &str = "foxdongleneo_uf2/nrf52840";
const CHIP: Nrf52Chip = Nrf52Chip::Nrf52840;

fn info_packets(slot: u8, board: &str, app_patch: u8, loader_patch: u8) -> [[u8; 16]; 6] {
    let mut data = [0u8; 80];
    data[..15].copy_from_slice(&[
        0x22, slot, 1, 4, app_patch, 8, 0x5d, 0xbf, 0x7d, 0x45, 0x23, 5, 0, UF2, 1,
    ]);
    data[15..15 + board.len()].copy_from_slice(board.as_bytes());
    data[64] = 1;
    let mut crc = 0u8;
    for byte in &data[..65] {
        crc ^= byte;
        for _ in 0..8 {
            crc = (crc << 1) ^ if crc & 128 == 0 { 0 } else { 7 };
        }
    }
    data[65] = crc;
    data[67..71].copy_from_slice(&[0xb1, 0, 11, loader_patch]);
    std::array::from_fn(|index| {
        let mut packet = [0; 16];
        packet[..3].copy_from_slice(&[0xf1, slot, index as u8]);
        packet[3..].copy_from_slice(&data[2 + 13 * index..15 + 13 * index]);
        packet
    })
}

fn board_name(slot: u8) -> &'static str {
    if slot == RECEIVER_OTA_ID {
        RECEIVER
    } else {
        APP_BOARD
    }
}

pub(in crate::firmware) fn target(slot: u8) -> EsbTarget {
    let mut assembler = FirmwareInfoAssembler::new(slot);
    for chunk in info_packets(slot, board_name(slot), 9, 1) {
        assembler.push(&chunk);
    }
    EsbTarget {
        serial: "rx".into(),
        tracker: (slot != RECEIVER_OTA_ID).then_some((slot, [slot; 6])),
        info: assembler.finish().unwrap(),
    }
}

fn word(bytes: &mut [u8], offset: usize, value: u32) {
    bytes[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
}

fn block(address: u32, index: u32, count: u32, family: u32) -> [u8; 512] {
    let mut bytes = [0; 512];
    for (offset, value) in [
        (0, 0x0a324655),
        (4, 0x9e5d5157),
        (8, 0x2000),
        (12, address),
        (16, 256),
        (20, index),
        (24, count),
        (28, family),
        (508, 0x0ab16f30),
    ] {
        word(&mut bytes, offset, value);
    }
    bytes
}

pub(in crate::firmware) fn application_image() -> [u8; 512] {
    block(0x1000, 0, 1, CHIP.application_family())
}

#[test]
fn dangofbt_uf2_catalog_round_trips_through_info_batch_and_ota_begin() {
    use crate::firmware::UnifiedFirmwareHub;
    use dangofbt_host_core::ProtocolFamily;

    let hub = UnifiedFirmwareHub::new().unwrap();
    let catalog = hub.catalog();
    let mut trackers = 0;
    let mut receivers = 0;
    for board in catalog.targets() {
        let Some(identity) = board.board_target.strip_prefix("dangofbt_") else {
            continue;
        };
        let (name, _) = identity.split_once('/').unwrap();
        let (slot, role, other) = match board.esb_ota_kind.unwrap() {
            EsbOtaKind::Tracker => {
                trackers += 1;
                (1, "tracker", EsbOtaKind::Receiver)
            }
            EsbOtaKind::Receiver => {
                receivers += 1;
                (RECEIVER_OTA_ID, "receiver", EsbOtaKind::Tracker)
            }
        };
        let id = board.board_target.as_str();
        assert!(catalog.by_esb(id, other).is_none());
        let mut assembler = FirmwareInfoAssembler::new(slot);
        for chunk in info_packets(slot, id, 9, 1) {
            assembler.push(&chunk);
        }
        let mut device = target(slot);
        device.info = assembler.finish().unwrap();
        assert_eq!(device.info.board_target, id);
        assert!(!device.supports(catalog, Bootloader));
        let filename = format!("dangofbt-{role}-{name}.uf2");
        assert_eq!(catalog.matching_board_targets(&filename, Application), [id]);
        let bytes = block(0x1000, 0, 1, board.mcu().unwrap().application_family());
        let matched = catalog
            .match_local_files(&[(&filename, &bytes)], Application)
            .unwrap();
        assert_eq!(matched, [board]);

        let mut inventory = crate::firmware::Inventory::default();
        inventory.radio(catalog, device, ProtocolFamily::SlimeNrfCustom);
        let candidate = inventory.snapshots().pop().unwrap();
        *hub.inventory.lock().unwrap() = inventory;
        assert_eq!(candidate.board_id.as_deref(), Some(id));
        let staged = hub
            .stage_image(&candidate, &filename, bytes.to_vec())
            .unwrap();
        assert!(hub.discard_image(&staged));
    }
    assert_eq!((trackers, receivers), (32, 16));
}

#[test]
fn dangofbt_radio_staging_keeps_wiring_role_and_open_dfu_distinct() {
    let catalog = BoardCatalog::load().unwrap();
    let mut tracker = target(1);
    tracker.info.board_target = "dangofbt_promicro_spi/nrf52840/uf2".into();
    let bytes = application_image();
    for name in [
        "dangofbt-tracker-promicro_i2c.uf2",
        "dangofbt-tracker-promicro_default_spi.uf2",
        "dangofbt-receiver-promicro_spi.uf2",
        "dangofbt-tracker-promicro_spi-pro.uf2",
        "SlimeNRF_ProMicro_StackedSmol_Tracker_SPI.uf2",
    ] {
        assert!(prepare(&catalog, tracker.clone(), Application, name, &bytes).is_err());
    }
    for (loader, base) in [(OPEN_DFU, 0x1000), (UF2, 0x2000), (MCU_BOOT, 0)] {
        let mut wrong = tracker.clone();
        wrong.info.bootloader_type = loader;
        wrong.info.flash_base = base;
        assert!(!wrong.supports(&catalog, Application));
    }
    let mut receiver = target(RECEIVER_OTA_ID);
    let hex = b":03100000616263C7\n:00000001FF\n";
    for name in [
        "dangofbt-receiver-holyiot_21017.hex",
        "SlimeNRF_Holyiot_Dongle_Receiver-261230 (2).hex",
    ] {
        assert!(prepare(&catalog, receiver.clone(), Application, name, hex).is_err());
        assert!(
            catalog
                .match_local_files(&[(name, hex)], Application)
                .is_err()
        );
    }
    receiver.info.board_target = "dangofbt_holyiot_21017/nrf52840/opendfu".into();
    receiver.info.bootloader_type = OPEN_DFU;
    assert!(matches!(
        receiver_update_support(Some(&receiver.info)),
        ReceiverUpdateSupport::WiredOnly {
            kind: BootloaderDeviceKind::OpenDfu,
            ..
        }
    ));
    assert!(!receiver.supports(&catalog, Application));
    receiver.info.bootloader_type = UF2;
    for suffix in ["opendfu", "uf2"] {
        receiver.info.board_target = format!("dangofbt_holyiot_21017/nrf52840/{suffix}");
        assert!(!receiver.supports(&catalog, Application));
    }
}

fn application(slot: u8) -> EsbUpdate {
    let bytes = application_image();
    prepare(
        &BoardCatalog::load().unwrap(),
        target(slot),
        Application,
        "explicit.uf2",
        &bytes,
    )
    .unwrap()
}

fn bootloader(board: &str) -> Vec<u8> {
    let mut payload = vec![0xff; 0x9900];
    let start = CHIP.bootloader_start();
    word(&mut payload, 0, 0x2000_0000 + CHIP.ram_bytes());
    word(&mut payload, 4, start + 0x101);
    word(&mut payload, 0x100, 0xbf00_bf00);
    let text = format!("Board-ID: {board}\r\n");
    payload[512..512 + text.len()].copy_from_slice(text.as_bytes());
    for (i, value) in [
        0x1e9e10f1,
        0x20227a79,
        5,
        100,
        204,
        CHIP.flash_bytes(),
        205,
        CHIP.ram_bytes(),
        208,
        0x12097693,
        209,
        CHIP.application_family(),
        210,
        0x20,
    ]
    .into_iter()
    .enumerate()
    {
        word(&mut payload, 0x9800 + 4 * i, value);
    }
    let count = payload.len() as u32 / 256 + 2;
    let mut bytes = block(0, 0, count, 0xd663823c).to_vec();
    for (i, data) in payload.as_chunks::<256>().0.iter().enumerate() {
        let mut part = block(start + i as u32 * 256, i as u32 + 1, count, 0xd663823c);
        part[32..288].copy_from_slice(data);
        bytes.extend(part);
    }
    let mut uicr = block(0x10001000, count - 1, count, 0xd663823c);
    word(&mut uicr, 32 + 0x14, start);
    word(&mut uicr, 32 + 0x18, CHIP.mbr_params_page());
    bytes.extend(uicr);
    bytes
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::firmware) enum Scenario {
    Success,
    Direct,
    Error,
    Reassigned,
    ChangedInfo(u8),
    Silent(u8),
    BaseOnly,
    BadVerify,
    NoAck,
    UnchangedInfo,
    DelayedApp,
    SlowRebootApp,
    DelayedLoader,
    MissingLoader,
    EarlyComplete,
    LostAck,
    CancelBegin,
    LateComplete,
    LostComplete,
    CancelActivating,
    CancelOnActivationStatus(u8),
    ActivationError,
    PeerFlashError,
    PeerSeqError,
    ActivationReadTimeout,
    SilentPeer,
    SecondSlotChanged,
    Gap,
}

#[derive(Debug)]
struct Trace {
    time: Instant,
    writes: Vec<(u8, u8)>,
    queries: Vec<Instant>,
    longest_poll: Duration,
    states: Vec<(usize, FirmwareJobState)>,
    paused: Duration,
    sessions: usize,
}

struct Radio<'a> {
    scenario: Scenario,
    cancel: &'a AtomicBool,
    trace: Rc<RefCell<Trace>>,
    replies: VecDeque<[u8; 16]>,
    active: Vec<u8>,
    size: usize,
    sent: usize,
    gap: bool,
    activated_at: Option<Instant>,
}

fn status(id: u8, code: u8, bytes: usize) -> [u8; 16] {
    let mut packet = [0; 16];
    packet[..3].copy_from_slice(&[0xf4, id, code]);
    packet[3..5].copy_from_slice(&(bytes.div_ceil(PAYLOAD) as u16).to_be_bytes());
    packet[5..9].copy_from_slice(&(bytes as u32).to_le_bytes());
    packet
}

impl OtaChannel for Radio<'_> {
    fn now(&self) -> Instant {
        self.trace.borrow().time
    }
    fn sleep(&mut self, duration: Duration) {
        let mut trace = self.trace.borrow_mut();
        trace.paused += duration;
        trace.time += duration;
    }
    fn matches(&self, tracker: Tracker) -> bool {
        tracker.is_none_or(|(slot, addr)| {
            addr == [slot; 6]
                && !(self.scenario == Scenario::Reassigned && slot == 2 && self.active.len() == 2)
                && !(self.scenario == Scenario::SecondSlotChanged
                    && slot == 2
                    && self.active.len() == 1)
        })
    }
    fn send(
        &mut self,
        to: OtaTarget,
        command: OtaCommand<'_>,
        timeout: Duration,
    ) -> Result<(), DeviceActionError> {
        let [op, slot, ..] = command.encode(to).unwrap();
        self.trace.borrow_mut().writes.push((op, slot));
        match command {
            OtaCommand::QueryInfo => {
                let now = self.now();
                self.trace.borrow_mut().queries.push(now);
                if self.scenario == Scenario::Silent(slot) {
                    return Ok(());
                }
                let board = if self.scenario == Scenario::ChangedInfo(slot) {
                    "different"
                } else {
                    board_name(slot)
                };
                let rebooted = self
                    .activated_at
                    .is_some_and(|at| now - at >= Duration::from_secs(1));
                let slow_rebooted = self
                    .activated_at
                    .is_some_and(|at| now - at >= Duration::from_secs(4));
                let app_patch = if (rebooted && self.scenario == Scenario::DelayedApp)
                    || (slow_rebooted && self.scenario == Scenario::SlowRebootApp)
                {
                    10
                } else {
                    9
                };
                let loader_patch = if rebooted && self.scenario == Scenario::DelayedLoader {
                    2
                } else {
                    1
                };
                self.replies
                    .extend(info_packets(slot, board, app_patch, loader_patch));
                if self.scenario == Scenario::BaseOnly
                    || (self.scenario == Scenario::MissingLoader && self.activated_at.is_some())
                {
                    self.replies.pop_back();
                }
            }
            OtaCommand::Begin { image_size, .. } => {
                if self.sent != 0 {
                    self.sent = 0;
                    self.active.clear();
                }
                self.size = image_size as usize;
                self.active.push(slot);
                if self.scenario == Scenario::CancelBegin {
                    self.cancel.store(true, Ordering::Relaxed);
                }
                let mut reply = status(slot, 1, 0);
                if matches!(
                    self.scenario,
                    Scenario::Direct | Scenario::Error | Scenario::Reassigned
                ) {
                    reply[2] = 0x10;
                    reply[11] = u8::from(self.scenario == Scenario::Direct);
                }
                self.replies.push_back(reply);
            }
            OtaCommand::Data { seq, payload } => {
                if self.scenario == Scenario::Gap && !self.gap && seq == 1 {
                    self.gap = true;
                    self.replies.push_back(status(slot, 0x14, self.sent));
                    return Ok(());
                }
                if usize::from(seq) * PAYLOAD != self.sent {
                    return Ok(());
                }
                self.sent += payload.len();
                if self.sent == self.size {
                    for &participant in self.active.iter().rev() {
                        self.replies.push_back(status(participant, 2, self.sent));
                    }
                }
            }
            OtaCommand::Verify => {
                assert_eq!(self.sent, self.size);
                self.replies.push_back(status(
                    slot,
                    3,
                    self.sent - usize::from(self.scenario == Scenario::BadVerify),
                ));
            }
            OtaCommand::Activate => match self.scenario {
                Scenario::CancelOnActivationStatus(code) => {
                    self.replies.push_back(status(slot, code, self.sent));
                }
                Scenario::SilentPeer if slot == 2 => (),
                Scenario::PeerFlashError if slot == 2 => {
                    self.replies.push_back(status(slot, 0x12, self.sent));
                }
                Scenario::PeerSeqError if slot == 2 => {
                    self.replies.push_back(status(slot, 0x14, self.sent));
                }
                Scenario::LateComplete
                | Scenario::LostComplete
                | Scenario::CancelActivating
                | Scenario::ActivationError
                | Scenario::PeerFlashError
                | Scenario::PeerSeqError
                | Scenario::ActivationReadTimeout
                | Scenario::SilentPeer
                    if slot == 1 =>
                {
                    self.activated_at = Some(self.now());
                    self.replies.push_back(status(slot, 5, self.sent));
                    if self.scenario == Scenario::ActivationError {
                        self.replies.push_back(status(slot, 0x12, self.sent));
                    }
                }
                Scenario::UnchangedInfo
                | Scenario::DelayedApp
                | Scenario::SlowRebootApp
                | Scenario::DelayedLoader
                | Scenario::MissingLoader => {
                    self.activated_at = Some(self.now());
                    self.replies.push_back(status(slot, 5, self.sent));
                }
                Scenario::NoAck => (),
                Scenario::LostAck => return Err(DeviceActionError::NotConnected),
                Scenario::EarlyComplete => self.replies.push_back(status(slot, 6, self.sent - 1)),
                _ => self.replies.push_back(status(slot, 6, self.sent)),
            },
            OtaCommand::Abort if self.scenario == Scenario::LostComplete => {
                assert!(self.now() - self.activated_at.unwrap() >= Duration::from_secs(20));
                assert!(timeout <= WRITE_TIMEOUT);
                self.sleep(timeout);
                return Err(DeviceActionError::TimedOut);
            }
            OtaCommand::Abort => (),
        }
        Ok(())
    }
    fn recv(&mut self, timeout: Duration) -> Result<Option<[u8; 16]>, DeviceActionError> {
        let packet = self.replies.pop_front();
        if let Scenario::CancelOnActivationStatus(code) = self.scenario
            && matches!(packet, Some([0xf4, _, received, ..]) if received == code)
        {
            self.cancel.store(true, Ordering::Relaxed);
        }
        if packet.is_none() {
            if let Some(at) = self.activated_at {
                match self.scenario {
                    Scenario::LateComplete if self.now() - at >= Duration::from_secs(4) => {
                        return Ok(Some(status(1, 6, self.sent)));
                    }
                    Scenario::CancelActivating => self.cancel.store(true, Ordering::Relaxed),
                    Scenario::ActivationReadTimeout => return Err(DeviceActionError::TimedOut),
                    _ => (),
                }
            }
            let mut trace = self.trace.borrow_mut();
            trace.longest_poll = trace.longest_poll.max(timeout);
            trace.time += timeout;
        }
        Ok(packet)
    }
}

struct Outcome {
    result: Result<(), DeviceActionError>,
    trace: Trace,
    elapsed: Duration,
    coordinator: DeviceOperationCoordinator,
}

fn new_trace(start: Instant) -> Rc<RefCell<Trace>> {
    Rc::new(RefCell::new(Trace {
        time: start,
        writes: vec![],
        queries: vec![],
        longest_poll: Duration::ZERO,
        states: vec![],
        paused: Duration::ZERO,
        sessions: 0,
    }))
}

fn open_radio<'a>(
    scenario: Scenario,
    cancel: &'a AtomicBool,
    trace: &Rc<RefCell<Trace>>,
) -> Radio<'a> {
    trace.borrow_mut().sessions += 1;
    Radio {
        scenario,
        cancel,
        trace: trace.clone(),
        replies: VecDeque::new(),
        active: vec![],
        size: 0,
        sent: 0,
        gap: false,
        activated_at: None,
    }
}

pub(in crate::firmware) fn execute_scenario(
    scenario: Scenario,
    coordinator: &DeviceOperationCoordinator,
    updates: &[EsbUpdate],
    cancel: &AtomicBool,
    report: &mut Report<'_>,
) -> Result<(), DeviceActionError> {
    let trace = new_trace(Instant::now());
    execute_with(
        |_| Ok(open_radio(scenario, cancel, &trace)),
        coordinator,
        updates,
        cancel,
        report,
    )
}

fn run(updates: &[EsbUpdate], scenario: Scenario) -> Outcome {
    let coordinator = DeviceOperationCoordinator::new();
    let cancel = AtomicBool::new(false);
    let start = Instant::now();
    let trace = new_trace(start);
    let result = execute_with(
        |_| Ok(open_radio(scenario, &cancel, &trace)),
        &coordinator,
        updates,
        &cancel,
        &mut |index, state| trace.borrow_mut().states.push((index, state)),
    );
    let trace = Rc::try_unwrap(trace).unwrap().into_inner();
    Outcome {
        result,
        elapsed: trace.time.duration_since(start),
        trace,
        coordinator,
    }
}

#[test]
fn discovery_keeps_one_session_and_continues_after_a_silent_tracker() {
    let start = Instant::now();
    let trace = new_trace(start);
    let cancel = AtomicBool::new(false);
    let targets = [None, Some((1, [1; 6])), Some((2, [2; 6]))];
    let results = inspect_many_with(
        || Ok(open_radio(Scenario::Silent(1), &cancel, &trace)),
        "rx",
        &targets,
    )
    .unwrap();

    assert!(results.iter().map(|r| r.0).eq(targets));
    assert_eq!(results[0].1.as_ref().unwrap().info.board_target, RECEIVER);
    assert!(matches!(results[1].1, Err(DeviceActionError::TimedOut)));
    assert_eq!(results[2].1.as_ref().unwrap().tracker, targets[2]);
    let trace = trace.borrow();
    assert_eq!(trace.sessions, 1);
    assert_eq!(trace.time - start, Duration::from_millis(3500));
    assert_eq!(trace.longest_poll, Duration::from_millis(40));
    assert_eq!(trace.queries.len(), 8);
    for (i, &sent) in trace.queries[1..7].iter().enumerate() {
        assert_eq!(sent - start, Duration::from_millis(i as u64 * 600));
    }
}

#[test]
fn discovery_bounds_receiver_wait_and_finishes_without_optional_fragment() {
    let cancel = AtomicBool::new(false);
    for (scenario, millis) in [
        (Scenario::Silent(RECEIVER_OTA_ID), 2000),
        (Scenario::BaseOnly, 80),
    ] {
        let start = Instant::now();
        let trace = new_trace(start);
        let results =
            inspect_many_with(|| Ok(open_radio(scenario, &cancel, &trace)), "rx", &[None]).unwrap();
        assert_eq!(results[0].1.is_ok(), scenario == Scenario::BaseOnly);
        assert_eq!(trace.borrow().time - start, Duration::from_millis(millis));
    }
}

#[test]
fn empty_discovery_needs_no_connected_receiver() {
    assert!(
        inspect_many(&ReceiverControlRoutes::new(), "offline", &[])
            .unwrap()
            .is_empty()
    );
}

#[test]
fn trackers_share_one_stream_before_other_receivers_and_report_original_indices() {
    let mut other = application(3);
    other.target.serial = "other".into();
    let updates = [
        application(RECEIVER_OTA_ID),
        application(1),
        other,
        application(2),
    ];
    let outcome = run(&updates, Scenario::Success);
    outcome.result.unwrap();
    assert_eq!(
        outcome
            .trace
            .writes
            .iter()
            .filter(|&&(op, _)| op == 0xf2)
            .copied()
            .collect::<Vec<_>>(),
        [(0xf2, 1), (0xf2, 2), (0xf2, 3), (0xf2, RECEIVER_OTA_ID)]
    );
    assert_eq!(
        outcome
            .trace
            .writes
            .iter()
            .filter(|&&(op, _)| op == 0xf3)
            .count(),
        15
    );
    assert_eq!(outcome.trace.paused, Duration::from_secs(4));
    for index in 0..updates.len() {
        assert!(outcome.trace.states.contains(&(index, progress(256, 256))));
        assert!(outcome.trace.states.contains(&(index, Complete)));
    }
}

#[test]
fn batch_plan_separates_chip_image_and_duplicate_slots() {
    let mut updates = [application(1), application(2), application(3)];
    assert_eq!(plan(&updates).unwrap(), [vec![0, 1], vec![2]]);
    updates[0].image.data[0] ^= 1;
    assert_eq!(plan(&updates).unwrap(), [vec![0], vec![1, 2]]);
    for update in &mut updates {
        update.chip = Nrf52Chip::Nrf52833;
    }
    assert_eq!(plan(&updates).unwrap(), [vec![0], vec![1], vec![2]]);
    assert!(plan(&[application(1), application(1)]).is_err());
}

#[test]
fn changed_preflight_prevents_every_begin_and_direct_refusal_has_no_abort() {
    let changed = run(&[application(1), application(2)], Scenario::ChangedInfo(2));
    assert!(matches!(
        changed.result,
        Err(DeviceActionError::TargetChanged)
    ));
    assert_eq!(changed.trace.writes, [(0xf0, 1), (0xf0, 2)]);
    let direct = run(&[application(1)], Scenario::Direct);
    assert!(
        direct
            .result
            .unwrap_err()
            .to_string()
            .contains("direct link")
    );
    assert_eq!(direct.trace.writes, [(0xf0, 1), (0xf2, 1)]);
    assert!(direct.coordinator.abort_cooldown_until("rx").is_none());
}

#[test]
fn disconnected_receiver_is_distinct_from_a_transport_failure() {
    assert!(matches!(
        inspect(&ReceiverControlRoutes::new(), "offline", None),
        Err(DeviceActionError::NotConnected)
    ));
}

#[test]
fn preflight_covers_later_batches_in_one_session_before_any_begin() {
    let updates = [application(1), application(2), application(3)];
    let stale = run(&updates, Scenario::ChangedInfo(3));
    assert!(matches!(
        stale.result,
        Err(DeviceActionError::TargetChanged)
    ));
    assert_eq!(stale.trace.writes, [(0xf0, 1), (0xf0, 2), (0xf0, 3)]);
    let valid = run(&updates, Scenario::Success);
    valid.result.unwrap();
    assert_eq!(valid.trace.sessions, 1);
    assert_eq!(valid.trace.paused, BATCH_RECOVERY);
    assert_eq!(
        &valid.trace.writes[..4],
        &[(0xf0, 1), (0xf0, 2), (0xf0, 3), (0xf2, 1)]
    );
    assert!(valid.trace.states.contains(&(2, Complete)));
}

#[test]
fn explicit_images_reject_known_other_boards_and_roles_but_allow_both_xiao_wirings() {
    let catalog = BoardCatalog::load().unwrap();
    let bytes = block(0x1000, 0, 1, CHIP.application_family());
    let app = |name: &str| prepare(&catalog, target(1), Application, name, &bytes);
    assert!(app("SlimeNRF_XIAO_Receiver (2).uf2").is_err());
    assert!(app("SlimeNRF_ProMicro_Tracker_SPI.uf2").is_err());
    for name in [
        "SlimeNRF_XIAO_Tracker.uf2",
        "SlimeNRF_XIAO_New_Tracker.uf2",
        "custom.uf2",
    ] {
        app(name).unwrap();
    }
}

#[test]
fn abort_only_submitted_unchanged_slots_and_reserve_receiver_for_ten_seconds() {
    for scenario in [
        Scenario::Error,
        Scenario::Reassigned,
        Scenario::SecondSlotChanged,
        Scenario::CancelBegin,
    ] {
        let before = Instant::now();
        let outcome = run(&[application(1), application(2), application(3)], scenario);
        let aborted = outcome
            .trace
            .writes
            .iter()
            .filter_map(|&(op, slot)| (op == 0xf7).then_some(slot))
            .collect::<Vec<_>>();
        if scenario == Scenario::Error {
            assert_eq!(aborted, [1, 2]);
        } else {
            assert_eq!(aborted, [1]);
        }
        if scenario == Scenario::CancelBegin {
            outcome.result.unwrap();
            assert_eq!(
                outcome.trace.states,
                [(0, Cancelled), (1, Cancelled), (2, Cancelled)]
            );
        } else {
            assert!(outcome.result.is_err());
        }
        assert!(
            outcome.coordinator.abort_cooldown_until("rx").unwrap()
                >= before + Duration::from_secs(10)
        );
        assert!(matches!(
            outcome
                .coordinator
                .try_acquire_receiver("rx", DeviceOperation::ReceiverSelfOta),
            Err(DeviceActionError::AbortCooldown { .. })
        ));
    }
}

#[test]
fn data_gap_replays_only_the_missing_window_and_invalid_verify_never_activates() {
    let recovered = run(&[application(1)], Scenario::Gap);
    recovered.result.unwrap();
    assert_eq!(
        recovered
            .trace
            .writes
            .iter()
            .filter(|&&(op, _)| op == 0xf3)
            .count(),
        9
    );
    let failure = run(&[application(1)], Scenario::BadVerify);
    assert!(failure.result.is_err());
    assert!(!failure.trace.writes.contains(&(0xf6, 1)));
    assert!(failure.trace.writes.contains(&(0xf7, 1)));
}

#[test]
fn tracker_activating_waits_for_late_completion_or_explicit_failure_without_retry() {
    let updates = [application(1)];
    for scenario in [Scenario::LateComplete, Scenario::ActivationError] {
        let outcome = run(&updates, scenario);
        let writes = &outcome.trace.writes;
        assert_eq!(
            writes.iter().filter(|&&write| write == (0xf6, 1)).count(),
            1
        );
        assert!(!writes.contains(&(0xf7, 1)));
        if scenario == Scenario::LateComplete {
            outcome.result.unwrap();
            assert!(outcome.elapsed >= Duration::from_secs(4));
            assert_eq!(outcome.trace.states.last(), Some(&(0, Complete)));
        } else {
            assert!(
                outcome
                    .result
                    .unwrap_err()
                    .to_string()
                    .contains("FlashError")
            );
            assert!(!outcome.trace.states.contains(&(0, Complete)));
            assert!(!outcome.trace.states.contains(&(0, ActivationUnconfirmed)));
        }
    }
}

#[test]
fn tracker_activation_status_takes_precedence_over_cancellation_during_receive() {
    let updates = [application(1)];
    for (code, expected) in [(5, ActivationUnconfirmed), (6, Complete)] {
        let outcome = run(&updates, Scenario::CancelOnActivationStatus(code));
        outcome.result.unwrap();
        assert_eq!(outcome.trace.states.last(), Some(&(0, expected)));
        assert!(!outcome.trace.writes.contains(&(0xf7, 1)));
        assert!(outcome.elapsed < Duration::from_secs(3));
    }
    let failed = run(&updates, Scenario::CancelOnActivationStatus(0x12));
    assert!(
        failed
            .result
            .unwrap_err()
            .to_string()
            .contains("FlashError")
    );
    assert!(!failed.trace.states.contains(&(0, Cancelled)));
}

#[test]
fn tracker_missing_completion_preserves_unconfirmed_and_completed_slots() {
    let updates = [application(1), application(2)];
    for scenario in [
        Scenario::LostComplete,
        Scenario::CancelActivating,
        Scenario::ActivationReadTimeout,
    ] {
        let outcome = run(&updates, scenario);
        outcome.result.unwrap();
        assert!(
            outcome
                .trace
                .states
                .ends_with(&[(1, Complete), (0, ActivationUnconfirmed)])
        );
        assert!(!outcome.trace.states.contains(&(0, Complete)));
        assert_eq!(
            outcome
                .trace
                .writes
                .iter()
                .filter(|&&(op, _)| op == 0xf6)
                .count(),
            2
        );
        let mut aborted = outcome.trace.writes.iter().filter(|&&(op, _)| op == 0xf7);
        if scenario == Scenario::LostComplete {
            assert_eq!(aborted.next(), Some(&(0xf7, 1)));
            assert!(outcome.coordinator.abort_cooldown_until("rx").is_some());
            assert!(outcome.elapsed <= Duration::from_secs(20) + POLL + WRITE_TIMEOUT);
        } else {
            assert!(outcome.coordinator.abort_cooldown_until("rx").is_none());
            assert!(outcome.elapsed < Duration::from_secs(3));
        }
        assert_eq!(aborted.next(), None);
    }
}

#[test]
fn peer_status_error_does_not_fail_or_abort_the_activating_tracker() {
    let updates = [application(1), application(2)];
    for (scenario, code) in [
        (Scenario::PeerFlashError, "FlashError"),
        (Scenario::PeerSeqError, "SeqError"),
    ] {
        let outcome = run(&updates, scenario);
        let reason = outcome.result.unwrap_err().to_string();
        assert!(reason.contains("target 2") && reason.contains(code));
        assert!(outcome.trace.states.ends_with(&[
            (0, ActivationUnconfirmed),
            (
                1,
                FirmwareJobState::Failed {
                    reason: reason.into()
                }
            ),
        ]));
        assert!(!outcome.trace.writes.contains(&(0xf7, 1)));
        assert!(outcome.trace.writes.contains(&(0xf7, 2)));
    }
}

#[test]
fn only_the_silent_tracker_retries_activation_but_both_slots_need_deadline_cleanup() {
    let outcome = run(&[application(1), application(2)], Scenario::SilentPeer);
    assert!(matches!(outcome.result, Err(DeviceActionError::TimedOut)));
    assert_eq!(
        outcome.trace.states.last(),
        Some(&(0, ActivationUnconfirmed))
    );
    assert!(!outcome.trace.states.contains(&(1, ActivationUnconfirmed)));
    let count = |command| {
        outcome
            .trace
            .writes
            .iter()
            .filter(|&&write| write == command)
            .count()
    };
    assert_eq!(count((0xf6, 1)), 1);
    assert_eq!(count((0xf7, 1)), 1);
    assert!(count((0xf6, 2)) > 1);
    assert_eq!(count((0xf7, 2)), 1);
}

#[test]
fn receiver_activation_requires_verified_status_or_fresh_info_and_never_aborts() {
    let updates = [application(RECEIVER_OTA_ID)];
    for scenario in [
        Scenario::Success,
        Scenario::UnchangedInfo,
        Scenario::NoAck,
        Scenario::LostAck,
        Scenario::EarlyComplete,
    ] {
        let outcome = run(&updates, scenario);
        assert!(!outcome.trace.writes.contains(&(0xf7, RECEIVER_OTA_ID)));
        assert_eq!(
            outcome
                .trace
                .writes
                .iter()
                .filter(|&&(op, _)| op == 0xf6)
                .count(),
            1
        );
        if scenario == Scenario::EarlyComplete {
            assert!(outcome.result.is_err());
            continue;
        }
        outcome.result.unwrap();
        let expected = if matches!(
            scenario,
            Scenario::NoAck | Scenario::LostAck | Scenario::UnchangedInfo
        ) {
            assert_eq!(outcome.elapsed, Duration::from_secs(8));
            ActivationUnconfirmed
        } else {
            Complete
        };
        assert_eq!(outcome.trace.states.last(), Some(&(0, expected)));
    }
    let mut fresh = target(RECEIVER_OTA_ID);
    let receipt = updates[0].receipt();
    assert!(!receipt.compatible(&fresh));
    fresh.info.firmware_version = "2.0.0".into();
    assert!(receipt.compatible(&fresh));
    fresh.serial = "another".into();
    assert!(!receipt.compatible(&fresh));
    fresh.serial = "rx".into();
    fresh.info.flash_base += 4096;
    assert!(!receipt.compatible(&fresh));
}

#[test]
fn receiver_activation_reprobes_until_the_application_build_changes() {
    let outcome = run(&[application(RECEIVER_OTA_ID)], Scenario::DelayedApp);
    outcome.result.unwrap();
    assert_eq!(outcome.trace.states.last(), Some(&(0, Complete)));
    assert!((Duration::from_secs(1)..Duration::from_secs(3)).contains(&outcome.elapsed));
    let probes = &outcome.trace.queries[1..];
    assert!(probes.len() > 1);
    assert!(
        probes
            .windows(2)
            .all(|pair| pair[1] - pair[0] >= Duration::from_millis(100))
    );

    let slow = run(&[application(RECEIVER_OTA_ID)], Scenario::SlowRebootApp);
    slow.result.unwrap();
    assert_eq!(slow.trace.states.last(), Some(&(0, Complete)));
    assert!((Duration::from_secs(4)..Duration::from_secs(8)).contains(&slow.elapsed));
}

#[test]
fn receiver_bootloader_activation_requires_a_changed_version_in_the_sixth_fragment() {
    let updates = [prepare(
        &BoardCatalog::load().unwrap(),
        target(RECEIVER_OTA_ID),
        Bootloader,
        "nosd.uf2",
        &bootloader("FoxDongleNEO-v1"),
    )
    .unwrap()];
    for scenario in [
        Scenario::MissingLoader,
        Scenario::UnchangedInfo,
        Scenario::DelayedApp,
    ] {
        let outcome = run(&updates, scenario);
        outcome.result.unwrap();
        assert_eq!(
            outcome.trace.states.last(),
            Some(&(0, ActivationUnconfirmed))
        );
        assert!((Duration::from_secs(8)..Duration::from_secs(9)).contains(&outcome.elapsed));
    }
    let outcome = run(&updates, Scenario::DelayedLoader);
    outcome.result.unwrap();
    assert_eq!(outcome.trace.states.last(), Some(&(0, Complete)));
    assert!((Duration::from_secs(1)..Duration::from_secs(8)).contains(&outcome.elapsed));
}

#[test]
fn application_requires_matching_family_base_protocol_and_loader() {
    let catalog = BoardCatalog::load().unwrap();
    let mut receiver = target(RECEIVER_OTA_ID);
    let bytes = block(0x1000, 0, 1, CHIP.application_family());
    let app = |target, data: &[u8]| prepare(&catalog, target, Application, "explicit.uf2", data);
    assert!(app(receiver.clone(), &block(0x1000, 0, 1, 0x621e937a)).is_err());
    assert!(
        app(
            receiver.clone(),
            &block(0x2000, 0, 1, CHIP.application_family())
        )
        .is_err()
    );
    receiver.info.ota_protocol_version = 2;
    assert!(!receiver.supports(&catalog, Application));
    receiver.info.ota_protocol_version = 1;
    receiver.info.bootloader_type = OPEN_DFU;
    assert!(
        app(receiver.clone(), &bytes)
            .unwrap_err()
            .to_string()
            .contains("serial OpenDFU")
    );
    receiver.info.bootloader_type = MCU_BOOT;
    receiver.info.flash_base = 0;
    assert!(receiver.supports(&catalog, Application));
    assert!(app(receiver, &bytes).is_err());
}

#[test]
fn bootloader_hex_uses_the_same_cf2_and_board_checks_as_uf2() {
    use std::fmt::Write;

    fn record(text: &mut String, kind: u8, address: u16, bytes: &[u8]) {
        let [hi, lo] = address.to_be_bytes();
        let mut sum = 0u8;
        text.push(':');
        for byte in [bytes.len() as u8, hi, lo, kind]
            .into_iter()
            .chain(bytes.iter().copied())
        {
            write!(text, "{byte:02X}").unwrap();
            sum = sum.wrapping_add(byte);
        }
        writeln!(text, "{:02X}", sum.wrapping_neg()).unwrap();
    }

    let catalog = BoardCatalog::load().unwrap();
    let mut hex = String::new();
    let uf2 = bootloader("FoxDongleNEO-v1");
    for block in uf2.as_chunks::<512>().0 {
        let address = u32::from_le_bytes(block[12..16].try_into().unwrap());
        record(&mut hex, 4, 0, &((address >> 16) as u16).to_be_bytes());
        for (index, chunk) in block[32..288].as_chunks::<16>().0.iter().enumerate() {
            record(&mut hex, 0, address as u16 + (index * 16) as u16, chunk);
        }
    }
    record(&mut hex, 1, 0, &[]);
    let parse = |device| prepare(&catalog, device, Bootloader, "update.hex", hex.as_bytes());
    let update = parse(target(RECEIVER_OTA_ID)).unwrap();
    let expected = prepare(
        &catalog,
        target(RECEIVER_OTA_ID),
        Bootloader,
        "update.uf2",
        &uf2,
    )
    .unwrap();
    assert_eq!(update.image.base_address, CHIP.bootloader_start());
    assert_eq!(update.image.data, expected.image.data);
    assert!(parse(target(1)).is_err());
}

#[test]
fn bootloader_is_explicit_board_bound_single_target_with_eight_second_window() {
    let catalog = BoardCatalog::load().unwrap();
    let bytes = bootloader("FoxDongleNEO-v1");
    let prepare_rx =
        |kind, data: &[u8]| prepare(&catalog, target(RECEIVER_OTA_ID), kind, "nosd.uf2", data);
    assert!(prepare_rx(Application, &bytes).is_err());
    assert!(prepare_rx(Bootloader, &bootloader("other-board")).is_err());
    assert!(prepare_rx(Bootloader, &block(0x1000, 0, 1, CHIP.application_family())).is_err());
    let update = prepare_rx(Bootloader, &bytes).unwrap();
    let outcome = run(std::slice::from_ref(&update), Scenario::NoAck);
    outcome.result.unwrap();
    assert_eq!(
        outcome.trace.states.last(),
        Some(&(0, ActivationUnconfirmed))
    );
    assert!((Duration::from_secs(8)..Duration::from_secs(9)).contains(&outcome.elapsed));
    let mixed = run(&[application(1), update], Scenario::Success);
    assert!(mixed.result.is_err());
    assert!(mixed.trace.writes.is_empty());
}
