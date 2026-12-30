//! SlimeNRF OTA over the receiver's existing exclusive HID session.

use std::borrow::Cow;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use dangofbt_firmware_image::image::{self, FirmwareImage, Nrf52Chip};
use dangofbt_host_core::{
    BootloaderDeviceKind, DeviceActionError, DeviceOperation, DeviceOperationCoordinator,
    FirmwareJobState, FirmwareUpdateKind, ReceiverUpdateSupport,
};
use dangofbt_protocol::FirmwareInfo;
use dangofbt_protocol::hid::{FirmwareInfoAssembler, RECEIVER_OTA_ID};
use dangofbt_protocol::hid_cmd::TrackerSlot;
use dangofbt_protocol::hid_ota::{OtaCommand, OtaTarget};
use dangofbt_transport_slimenrf::{
    OtaLease, ReceiverControlError, ReceiverControlRoutes, ReceiverControlSnapshot,
};

use super::board_catalog::{BoardCatalog, BoardTarget, EsbOtaKind};
use super::{invalid, progress, transport};

#[cfg(test)]
pub(super) mod tests;
mod transfer;

const UF2: u8 = 1;
const OPEN_DFU: u8 = 2;
const MCU_BOOT: u8 = 3;
const POLL: Duration = Duration::from_millis(100);
const BATCH_RECOVERY: Duration = Duration::from_secs(2);
const DISCOVERY_POLL: Duration = Duration::from_millis(40);
const DISCOVERY_RECEIVER_TIMEOUT: Duration = Duration::from_secs(2);
const DISCOVERY_TRACKER_TIMEOUT: Duration = Duration::from_millis(3500);
const DISCOVERY_RESEND: Duration = Duration::from_millis(600);
const DISCOVERY_FRAGMENT_FINISH: Duration = Duration::from_millis(80);

pub(super) type Tracker = Option<(u8, [u8; 6])>;
pub type Inspection = (Tracker, Result<EsbTarget, DeviceActionError>);
pub(super) type Report<'a> = dyn FnMut(usize, FirmwareJobState) + 'a;

pub(super) trait Radio: std::fmt::Debug + Send + Sync {
    fn snapshots(&self) -> Vec<ReceiverControlSnapshot>;
    fn inspect_many(
        &self,
        serial: &str,
        targets: &[Tracker],
    ) -> Result<Vec<Inspection>, DeviceActionError>;
    fn inspect_receiver(&self, serial: &str) -> Result<EsbTarget, DeviceActionError>;
    fn execute(
        &self,
        coordinator: &DeviceOperationCoordinator,
        updates: &[EsbUpdate],
        cancel: &AtomicBool,
        report: &mut Report<'_>,
    ) -> Result<(), DeviceActionError>;
}

impl Radio for ReceiverControlRoutes {
    fn snapshots(&self) -> Vec<ReceiverControlSnapshot> {
        self.snapshots()
    }

    fn inspect_many(
        &self,
        serial: &str,
        targets: &[Tracker],
    ) -> Result<Vec<Inspection>, DeviceActionError> {
        inspect_many(self, serial, targets)
    }

    fn inspect_receiver(&self, serial: &str) -> Result<EsbTarget, DeviceActionError> {
        inspect(self, serial, None)
    }

    fn execute(
        &self,
        coordinator: &DeviceOperationCoordinator,
        updates: &[EsbUpdate],
        cancel: &AtomicBool,
        report: &mut Report<'_>,
    ) -> Result<(), DeviceActionError> {
        execute(self, coordinator, updates, cancel, report)
    }
}

#[derive(Clone, Debug)]
pub struct EsbTarget {
    pub serial: String,
    pub tracker: Tracker,
    pub info: FirmwareInfo,
}

impl EsbTarget {
    #[must_use]
    pub fn supports(&self, catalog: &BoardCatalog, kind: FirmwareUpdateKind) -> bool {
        self.board(catalog, kind).is_ok()
    }

    fn board<'a>(
        &self,
        catalog: &'a BoardCatalog,
        kind: FirmwareUpdateKind,
    ) -> Result<(&'a BoardTarget, Nrf52Chip), DeviceActionError> {
        if self.serial.is_empty() {
            return Err(invalid("ESB OTA requires a receiver serial"));
        }
        let role = match address(self.tracker)? {
            OtaTarget::Receiver => EsbOtaKind::Receiver,
            _ => EsbOtaKind::Tracker,
        };
        board_for(catalog, &self.info, role, kind).map_err(invalid)
    }
}

fn board_for<'a>(
    catalog: &'a BoardCatalog,
    info: &FirmwareInfo,
    role: EsbOtaKind,
    kind: FirmwareUpdateKind,
) -> Result<(&'a BoardTarget, Nrf52Chip), &'static str> {
    if info.ota_protocol_version != 1 {
        return Err("ESB OTA requires OTA protocol version 1");
    }
    if info.bootloader_type == OPEN_DFU {
        return Err(
            "nRF5 OpenDFU protects application flash; use serial OpenDFU instead of ESB OTA",
        );
    }
    let board =
        match kind {
            // Both XIAO wirings report this identity. Only the caller's explicit image selects one.
            FirmwareUpdateKind::Application
                if role == EsbOtaKind::Tracker && info.board_target == "xiao_ble/nrf52840" =>
            {
                catalog.esb_identity(&info.board_target, role)
            }
            FirmwareUpdateKind::Application => catalog.by_esb(&info.board_target, role),
            FirmwareUpdateKind::Bootloader => catalog
                .esb_identity(&info.board_target, role)
                .filter(|board| {
                    info.bootloader_type == UF2
                        && board.bootloader_board.is_some()
                        && board.bootloader_mcu.is_some()
                        && board.board_id.is_some()
                }),
        }
        .ok_or("No matching ESB board and role for this update")?;
    let chip = board.mcu().ok_or("Unknown nRF52 MCU")?;
    if board.board_target.starts_with("dangofbt_")
        && (info.bootloader_type != UF2 || info.flash_base != 0x1000)
    {
        return Err("DangoFBT radio updates require UF2 at application base 0x1000");
    }
    match info.bootloader_type {
        MCU_BOOT if info.flash_base == 0 => (),
        0 | UF2
            if info.flash_base.is_multiple_of(4096)
                && (0x1000..application_limit(info, chip)).contains(&info.flash_base) => {}
        _ => return Err("Unsupported bootloader or unsafe ESB application base"),
    }
    Ok((board, chip))
}

fn esb_support(info: &FirmwareInfo, role: EsbOtaKind) -> (bool, bool) {
    let Ok(catalog) = super::BOARD_CATALOG.as_ref() else {
        return (false, false);
    };
    let supports = |kind| board_for(catalog, info, role, kind).is_ok();
    (
        supports(FirmwareUpdateKind::Application),
        supports(FirmwareUpdateKind::Bootloader),
    )
}

pub(crate) fn supports_tracker_esb_ota(info: &FirmwareInfo) -> (bool, bool) {
    esb_support(info, EsbOtaKind::Tracker)
}

pub(crate) fn receiver_update_support(info: Option<&FirmwareInfo>) -> ReceiverUpdateSupport {
    let Some(info) = info else {
        return ReceiverUpdateSupport::None;
    };
    if info.bootloader_type == OPEN_DFU {
        return ReceiverUpdateSupport::WiredOnly {
            kind: BootloaderDeviceKind::OpenDfu,
            reason: None,
        };
    }
    let (app, uf2_bootloader) = esb_support(info, EsbOtaKind::Receiver);
    if app || uf2_bootloader {
        ReceiverUpdateSupport::SelfOta {
            app,
            uf2_bootloader,
        }
    } else {
        ReceiverUpdateSupport::None
    }
}

fn application_limit(info: &FirmwareInfo, chip: Nrf52Chip) -> u32 {
    if info.bootloader_type == UF2 {
        chip.bootloader_start()
    } else {
        chip.flash_bytes()
    }
}

#[derive(Debug)]
pub struct EsbUpdate {
    target: EsbTarget,
    address: OtaTarget,
    chip: Nrf52Chip,
    image: FirmwareImage,
}

impl EsbUpdate {
    #[must_use]
    pub fn target(&self) -> &EsbTarget {
        &self.target
    }

    #[must_use]
    pub fn image_len(&self) -> usize {
        self.image.data.len()
    }

    #[must_use]
    pub fn receipt(&self) -> ActivationReceipt {
        ActivationReceipt {
            original: self.target.clone(),
            bootloader: self.image.bootloader.is_some(),
        }
    }

    fn begin(&self) -> OtaCommand<'_> {
        OtaCommand::Begin {
            image_size: self.image.data.len() as u32,
            image_crc32: self.image.crc32,
            board_target: &self.target.info.board_target,
            flash_base: self.image.base_address,
        }
    }

    fn shares_ring(&self, other: &Self) -> bool {
        self.target.tracker.is_some()
            && other.target.tracker.is_some()
            && self.target.serial == other.target.serial
            && self.chip == Nrf52Chip::Nrf52840
            && self.chip == other.chip
            && self.target.info.board_target == other.target.info.board_target
            && self.image.bootloader.is_none()
            && other.image.bootloader.is_none()
            && self.image.base_address == other.image.base_address
            && self.image.data == other.image.data
    }
}

#[derive(Clone, Debug)]
pub struct ActivationReceipt {
    original: EsbTarget,
    bootloader: bool,
}

impl ActivationReceipt {
    /// The caller must obtain a new FW_INFO response after activation, not a cached snapshot.
    #[must_use]
    pub fn compatible(&self, fresh: &EsbTarget) -> bool {
        self.original.serial == fresh.serial
            && self.original.tracker == fresh.tracker
            && compatible_identity(&self.original.info, &fresh.info)
            && self.changed(&fresh.info)
    }

    fn changed(&self, fresh: &FirmwareInfo) -> bool {
        if self.bootloader {
            matches!((self.original.info.bootloader_version, fresh.bootloader_version), (Some(old), Some(new)) if old != new)
        } else {
            !same_build(&self.original.info, fresh)
        }
    }
}

fn compatible_identity(expected: &FirmwareInfo, info: &FirmwareInfo) -> bool {
    expected.board_target == info.board_target
        && expected.bootloader_type == info.bootloader_type
        && expected.flash_base == info.flash_base
        && info.ota_protocol_version == 1
}

fn same_build(expected: &FirmwareInfo, fresh: &FirmwareInfo) -> bool {
    expected.firmware_version == fresh.firmware_version
        && expected.firmware_size == fresh.firmware_size
        && expected.firmware_date == fresh.firmware_date
        && expected.build_time == fresh.build_time
}

pub fn prepare(
    catalog: &BoardCatalog,
    target: EsbTarget,
    kind: FirmwareUpdateKind,
    name: &str,
    bytes: &[u8],
) -> Result<EsbUpdate, DeviceActionError> {
    let (board, chip) = target.board(catalog, kind)?;
    let info = &target.info;
    let image = match kind {
        FirmwareUpdateKind::Application => {
            let filename = name.rsplit(['/', '\\']).next().unwrap_or(name);
            let xiao = target.tracker.is_some() && info.board_target == "xiao_ble/nrf52840";
            let mismatch = if super::board_catalog::dangofbt_filename(filename) {
                !board.matches_filename(filename)
            } else {
                catalog.targets().any(|hint| {
                    hint.matches_filename(filename)
                        && (hint.esb_ota_kind != board.esb_ota_kind
                            || (hint.board_target != board.board_target
                                && !(xiao && hint.board_id == board.board_id)))
                }) || catalog
                    .opendfu_targets
                    .iter()
                    .any(|hint| hint.matches_filename(filename))
            };
            if mismatch {
                return Err(invalid(format!(
                    "{filename} is for a different board or ESB role"
                )));
            }
            let source = board.parse_application(name, bytes)?;
            let image = match image::prepare_for_target(&source, info.flash_base)
                .map_err(|err| invalid(err.to_string()))?
            {
                Cow::Borrowed(_) => source,
                Cow::Owned(image) => image,
            };
            if image.mcuboot != (info.bootloader_type == MCU_BOOT)
                || image.base_address != info.flash_base
                || image.data.len() > (application_limit(info, chip) - info.flash_base) as usize
            {
                return Err(invalid(
                    "Application format, base or size does not match the running device",
                ));
            }
            image
        }
        FirmwareUpdateKind::Bootloader => {
            let image = image::parse_bootloader_image(name, bytes)
                .map_err(|err| invalid(err.to_string()))?;
            if !image
                .bootloader
                .as_ref()
                .is_some_and(|bl| bl.chip == chip && board.accepts_bootloader_id(&bl.board_id))
            {
                return Err(invalid(
                    "Bootloader MCU or Board-ID does not match the ESB target",
                ));
            }
            image
        }
    };
    let update = EsbUpdate {
        address: address(target.tracker)?,
        target,
        chip,
        image,
    };
    update
        .begin()
        .encode(update.address)
        .map_err(|err| invalid(err.to_string()))?;
    Ok(update)
}

fn address(tracker: Tracker) -> Result<OtaTarget, DeviceActionError> {
    match tracker {
        Some((id, _)) => TrackerSlot::new(id)
            .map(OtaTarget::Tracker)
            .ok_or_else(|| invalid("Invalid tracker slot")),
        None => Ok(OtaTarget::Receiver),
    }
}

fn id(tracker: Tracker) -> u8 {
    tracker.map_or(RECEIVER_OTA_ID, |(slot, _)| slot)
}

/// One exclusive receiver session. Simulated channels may override the monotonic
/// clock and advance it in `sleep` and `recv` instead of waiting in real time.
pub trait OtaChannel {
    fn now(&self) -> Instant {
        Instant::now()
    }
    fn sleep(&mut self, duration: Duration) {
        std::thread::sleep(duration);
    }
    fn matches(&self, tracker: Tracker) -> bool;
    /// Set `submitted` once BEGIN can reach the device, before awaiting its acknowledgement.
    fn begin(&mut self, update: &EsbUpdate, submitted: &mut bool) -> Result<(), DeviceActionError> {
        *submitted = true;
        self.send(update.address, update.begin(), WRITE_TIMEOUT)
    }
    fn send(
        &mut self,
        to: OtaTarget,
        command: OtaCommand<'_>,
        timeout: Duration,
    ) -> Result<(), DeviceActionError>;
    /// Returns `None` when no packet arrived before the timeout.
    fn recv(&mut self, timeout: Duration) -> Result<Option<[u8; 16]>, DeviceActionError>;
}

fn control_error(error: ReceiverControlError) -> DeviceActionError {
    match error {
        ReceiverControlError::NotConnected => DeviceActionError::NotConnected,
        ReceiverControlError::Timeout => DeviceActionError::TimedOut,
        other => transport(other),
    }
}

impl OtaChannel for OtaLease {
    fn matches(&self, tracker: Tracker) -> bool {
        tracker.is_none_or(|(slot, addr)| self.verify_slot_addr(slot, addr))
    }

    fn begin(&mut self, update: &EsbUpdate, submitted: &mut bool) -> Result<(), DeviceActionError> {
        let outcome = self
            .write_ota_command(update.address, update.begin())
            .map_err(control_error)?;
        *submitted = true;
        outcome
            .recv_timeout(WRITE_TIMEOUT)
            .map_err(|err| control_error(err.into()))?
            .map_err(transport)?;
        Ok(())
    }

    fn send(
        &mut self,
        to: OtaTarget,
        command: OtaCommand<'_>,
        timeout: Duration,
    ) -> Result<(), DeviceActionError> {
        self.write_ota_command(to, command)
            .map_err(control_error)?
            .recv_timeout(timeout)
            .map_err(|err| control_error(err.into()))?
            .map_err(transport)?;
        Ok(())
    }

    fn recv(&mut self, timeout: Duration) -> Result<Option<[u8; 16]>, DeviceActionError> {
        match self.recv_ota_packet(timeout) {
            Ok(packet) => Ok(Some(packet)),
            Err(ReceiverControlError::Timeout) => Ok(None),
            Err(err) => Err(control_error(err)),
        }
    }
}

const WRITE_TIMEOUT: Duration = Duration::from_secs(2);

pub fn inspect(
    routes: &ReceiverControlRoutes,
    serial: &str,
    tracker: Tracker,
) -> Result<EsbTarget, DeviceActionError> {
    let mut channel = routes.acquire_ota_lease(serial).map_err(control_error)?;
    inspect_target(
        &mut channel,
        serial,
        tracker,
        Query::Ota(&AtomicBool::new(false)),
    )
}

/// Shares one lease across a receiver's probes. Only lease acquisition fails the whole batch.
pub fn inspect_many(
    routes: &ReceiverControlRoutes,
    serial: &str,
    targets: &[Tracker],
) -> Result<Vec<Inspection>, DeviceActionError> {
    inspect_many_with(
        || routes.acquire_ota_lease(serial).map_err(control_error),
        serial,
        targets,
    )
}

fn inspect_many_with<C: OtaChannel>(
    open: impl FnOnce() -> Result<C, DeviceActionError>,
    serial: &str,
    targets: &[Tracker],
) -> Result<Vec<Inspection>, DeviceActionError> {
    if targets.is_empty() {
        return Ok(Vec::new());
    }
    let mut channel = open()?;
    Ok(targets
        .iter()
        .map(|&tracker| {
            let result = inspect_target(&mut channel, serial, tracker, Query::Discovery);
            (tracker, result)
        })
        .collect())
}

#[derive(Clone, Copy)]
enum Query<'a> {
    Discovery,
    Ota(&'a AtomicBool),
}

fn inspect_target(
    channel: &mut impl OtaChannel,
    serial: &str,
    tracker: Tracker,
    mode: Query<'_>,
) -> Result<EsbTarget, DeviceActionError> {
    let info = query(channel, tracker, mode)?.ok_or(DeviceActionError::TimedOut)?;
    Ok(EsbTarget {
        serial: serial.into(),
        tracker,
        info,
    })
}

fn query(
    channel: &mut impl OtaChannel,
    tracker: Tracker,
    mode: Query<'_>,
) -> Result<Option<FirmwareInfo>, DeviceActionError> {
    let to = address(tracker)?;
    if !channel.matches(tracker) {
        return Err(DeviceActionError::TargetChanged);
    }
    let (mut deadline, poll, resend, finish) = match mode {
        Query::Discovery => {
            let timeout = if tracker.is_some() {
                DISCOVERY_TRACKER_TIMEOUT
            } else {
                DISCOVERY_RECEIVER_TIMEOUT
            };
            let deadline = channel.now() + timeout;
            channel.send(to, OtaCommand::QueryInfo, WRITE_TIMEOUT.min(timeout))?;
            (
                deadline,
                DISCOVERY_POLL,
                DISCOVERY_RESEND,
                DISCOVERY_FRAGMENT_FINISH,
            )
        }
        Query::Ota(_) => {
            channel.send(to, OtaCommand::QueryInfo, WRITE_TIMEOUT)?;
            let timeout = Duration::from_secs(if tracker.is_some() { 10 } else { 3 });
            (
                channel.now() + timeout,
                POLL,
                Duration::from_millis(1500),
                POLL,
            )
        }
    };
    let mut assembler = FirmwareInfoAssembler::new(id(tracker));
    let mut started = false;
    let mut retry = channel.now() + resend;
    while channel.now() < deadline {
        if let Query::Ota(cancel) = mode
            && cancel.load(Ordering::Relaxed)
        {
            return Ok(None);
        }
        let wait = match mode {
            Query::Discovery => poll.min(deadline.saturating_duration_since(channel.now())),
            Query::Ota(_) => poll,
        };
        let packet = channel.recv(wait)?;
        if !channel.matches(tracker) {
            return Err(DeviceActionError::TargetChanged);
        }
        if let Some(packet) = packet
            && packet[0] == 0xf1
            && packet[1] == id(tracker)
        {
            if !started {
                if matches!(mode, Query::Ota(_)) {
                    deadline = channel.now() + Duration::from_secs(3);
                }
                started = true;
            }
            if assembler.push(&packet) {
                break;
            }
            if assembler.has_base() {
                deadline = deadline.min(channel.now() + finish);
            }
        } else if !started && tracker.is_some() && channel.now() >= retry {
            let timeout = match mode {
                Query::Discovery => {
                    WRITE_TIMEOUT.min(deadline.saturating_duration_since(channel.now()))
                }
                Query::Ota(_) => WRITE_TIMEOUT,
            };
            if timeout.is_zero() {
                break;
            }
            channel.send(to, OtaCommand::QueryInfo, timeout)?;
            retry = channel.now() + resend;
        }
    }
    assembler
        .finish()
        .map(Some)
        .ok_or(DeviceActionError::TimedOut)
}

fn plan(updates: &[EsbUpdate]) -> Result<Vec<Vec<usize>>, DeviceActionError> {
    if updates.is_empty()
        || (updates.len() > 1
            && updates
                .iter()
                .any(|update| update.image.bootloader.is_some()))
    {
        return Err(invalid("Select exactly one target for a bootloader update"));
    }
    let mut batches: Vec<Vec<usize>> = Vec::new();
    for (index, update) in updates.iter().enumerate() {
        if updates[..index].iter().any(|prev| {
            prev.target.serial == update.target.serial && prev.address == update.address
        }) {
            return Err(invalid("Duplicate ESB target"));
        }
        if let Some(batch) = batches
            .iter_mut()
            .find(|batch| batch.len() == 1 && updates[batch[0]].shares_ring(update))
        {
            batch.push(index);
        } else {
            batches.push(vec![index]);
        }
    }
    batches.sort_by_cached_key(|batch| {
        let first = updates[batch[0]].target();
        let receiver = first.tracker.is_none();
        let order = updates.iter().position(|update| {
            update.target.serial == first.serial && update.target.tracker.is_none() == receiver
        });
        (receiver, order)
    });
    Ok(batches)
}

pub fn execute(
    routes: &ReceiverControlRoutes,
    coordinator: &DeviceOperationCoordinator,
    updates: &[EsbUpdate],
    cancel: &AtomicBool,
    report: &mut Report<'_>,
) -> Result<(), DeviceActionError> {
    execute_with(
        |serial| routes.acquire_ota_lease(serial).map_err(control_error),
        coordinator,
        updates,
        cancel,
        report,
    )
}

fn preflight(
    channel: &mut impl OtaChannel,
    batches: &[Vec<usize>],
    updates: &[EsbUpdate],
    cancel: &AtomicBool,
) -> Result<(), DeviceActionError> {
    for &index in batches.iter().flatten() {
        if cancel.load(Ordering::Relaxed) {
            return Ok(());
        }
        let target = updates[index].target();
        let Some(fresh) = query(channel, target.tracker, Query::Ota(cancel))? else {
            return Ok(());
        };
        if !compatible_identity(&target.info, &fresh)
            || !same_build(&target.info, &fresh)
            || matches!((target.info.bootloader_version, fresh.bootloader_version), (Some(old), Some(new)) if old != new)
        {
            return Err(DeviceActionError::TargetChanged);
        }
    }
    if batches
        .iter()
        .flatten()
        .any(|&index| !channel.matches(updates[index].target.tracker))
    {
        return Err(DeviceActionError::TargetChanged);
    }
    Ok(())
}

/// Opens one session per receiver's tracker plan, then separate sessions for
/// self-updates. Reports use indices from `updates`, regardless of dispatch order.
pub fn execute_with<C: OtaChannel>(
    mut open: impl FnMut(&str) -> Result<C, DeviceActionError>,
    coordinator: &DeviceOperationCoordinator,
    updates: &[EsbUpdate],
    cancel: &AtomicBool,
    report: &mut Report<'_>,
) -> Result<(), DeviceActionError> {
    let batches = plan(updates)?;
    let mut completed = 0;
    let session_key = |batch: &[usize]| {
        let target = updates[batch[0]].target();
        (target.serial.as_str(), target.tracker.is_some())
    };
    'sessions: for session in batches.chunk_by(|a, b| session_key(a) == session_key(b)) {
        if cancel.load(Ordering::Relaxed) {
            break;
        }
        let first = updates[session[0][0]].target();
        let operation = if first.tracker.is_some() {
            DeviceOperation::WirelessOta
        } else {
            DeviceOperation::ReceiverSelfOta
        };
        let guard = coordinator.try_acquire_receiver(&first.serial, operation)?;
        let mut channel = open(&first.serial)?;
        preflight(&mut channel, session, updates, cancel)?;
        for batch in session {
            if cancel.load(Ordering::Relaxed) {
                break 'sessions;
            }
            transfer::run(&mut channel, &guard, batch, updates, cancel, report, || {
                open(&first.serial)
            })?;
            completed += 1;
            if completed < batches.len() {
                let until = channel.now() + BATCH_RECOVERY;
                while channel.now() < until && !cancel.load(Ordering::Relaxed) {
                    channel.sleep(POLL.min(until.saturating_duration_since(channel.now())));
                }
            }
        }
    }
    for &index in batches[completed..].iter().flatten() {
        report(index, FirmwareJobState::Cancelled);
    }
    Ok(())
}
