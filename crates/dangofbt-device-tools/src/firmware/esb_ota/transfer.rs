use dangofbt_host_core::DeviceLeaseGuard;
use dangofbt_protocol::hid_ota::{
    OTA_DATA_MAX_PAYLOAD as PAYLOAD, OtaBeginDetail, OtaStatus, OtaStatusCode as Code,
};

use super::*;

struct Slot<'a> {
    index: usize,
    update: &'a EsbUpdate,
    abortable: bool,
    ready: bool,
    next: usize,
    ring: usize,
    verified: bool,
    activating: bool,
    finished: bool,
}

struct Transfer<'a, 'report, C> {
    channel: &'a mut C,
    slots: Vec<Slot<'a>>,
    image: &'a FirmwareImage,
    cancel: &'a AtomicBool,
    report: &'a mut Report<'report>,
}

enum Stop {
    Cancelled,
    ActivationDeadline,
    ActivationFailure {
        index: usize,
        error: DeviceActionError,
    },
    Failure(DeviceActionError),
}

impl From<DeviceActionError> for Stop {
    fn from(err: DeviceActionError) -> Self {
        Self::Failure(err)
    }
}

pub(super) fn run<C: OtaChannel>(
    channel: &mut C,
    guard: &DeviceLeaseGuard,
    batch: &[usize],
    updates: &[EsbUpdate],
    cancel: &AtomicBool,
    report: &mut Report<'_>,
    reopen: impl FnMut() -> Result<C, DeviceActionError>,
) -> Result<(), DeviceActionError> {
    let slots = batch
        .iter()
        .map(|&index| Slot {
            index,
            update: &updates[index],
            abortable: false,
            ready: false,
            next: 0,
            ring: 0,
            verified: false,
            activating: false,
            finished: false,
        })
        .collect();
    let mut transfer = Transfer {
        channel,
        slots,
        image: &updates[batch[0]].image,
        cancel,
        report,
    };
    let Err(stop) = transfer.flash(reopen) else {
        return Ok(());
    };
    for slot in transfer.slots.iter().filter(|slot| !slot.finished) {
        if let Stop::ActivationFailure { index, error } = &stop
            && *index == slot.index
        {
            (transfer.report)(
                slot.index,
                FirmwareJobState::Failed {
                    reason: error.to_string().into(),
                },
            );
        } else if slot.activating
            && matches!(
                stop,
                Stop::Cancelled
                    | Stop::ActivationDeadline
                    | Stop::ActivationFailure { .. }
                    | Stop::Failure(DeviceActionError::TimedOut)
            )
        {
            (transfer.report)(slot.index, FirmwareJobState::ActivationUnconfirmed);
        }
        // Only expiry of the activation window makes relay cleanup safe after ACTIVATING.
        if slot.activating && !matches!(stop, Stop::ActivationDeadline) {
            continue;
        }
        if slot.abortable && transfer.channel.matches(slot.update.target.tracker) {
            // An uncertain write may still have reached the receiver.
            let _ = transfer
                .channel
                .send(slot.update.address, OtaCommand::Abort, WRITE_TIMEOUT);
            guard.record_abort()?;
        }
        if matches!(stop, Stop::Cancelled) {
            (transfer.report)(slot.index, FirmwareJobState::Cancelled);
        }
    }
    match stop {
        Stop::Cancelled => Ok(()),
        Stop::ActivationDeadline | Stop::Failure(DeviceActionError::TimedOut)
            if transfer
                .slots
                .iter()
                .all(|slot| slot.finished || slot.activating) =>
        {
            Ok(())
        }
        Stop::ActivationDeadline => Err(DeviceActionError::TimedOut),
        Stop::ActivationFailure { error, .. } | Stop::Failure(error) => Err(error),
    }
}

fn rejection(reason: impl Into<Box<str>>) -> DeviceActionError {
    DeviceActionError::Rejected {
        reason: reason.into(),
    }
}

fn validate(status: OtaStatus, sent: usize, size: usize) -> Result<(), DeviceActionError> {
    if status.code == Code::Error && status.begin_detail == OtaBeginDetail::DirectRequired {
        return Err(rejection(
            "ESB OTA requires a direct link to the tracker; connect it directly to the receiver",
        ));
    }
    if !matches!(
        status.code,
        Code::Ready
            | Code::Receiving
            | Code::VerifyOk
            | Code::Activating
            | Code::Complete
            | Code::SeqError
    ) {
        return Err(rejection(format!(
            "ESB OTA target {} returned {:?} ({:?})",
            status.target_id, status.code, status.begin_detail
        )));
    }
    let next = usize::from(status.next_seq);
    let bytes = status.bytes_written as usize;
    if next > sent
        || bytes > size
        || status.ring_count > 128
        || (matches!(
            status.code,
            Code::VerifyOk | Code::Activating | Code::Complete
        ) && (next != size.div_ceil(PAYLOAD) || bytes != size))
    {
        return Err(rejection("ESB OTA reported impossible image progress"));
    }
    Ok(())
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Begin,
    Data,
    Verify,
    Activate,
}

impl<C: OtaChannel> Transfer<'_, '_, C> {
    fn check(&self) -> Result<(), Stop> {
        if self.cancel.load(Ordering::Relaxed) {
            return Err(Stop::Cancelled);
        }
        self.check_targets()
    }

    fn check_targets(&self) -> Result<(), Stop> {
        if self
            .slots
            .iter()
            .any(|slot| !slot.finished && !self.channel.matches(slot.update.target.tracker))
        {
            return Err(DeviceActionError::TargetChanged.into());
        }
        Ok(())
    }

    fn flash(&mut self, reopen: impl FnMut() -> Result<C, DeviceActionError>) -> Result<(), Stop> {
        for n in 0..self.slots.len() {
            self.check()?;
            let slot = &mut self.slots[n];
            self.channel.begin(slot.update, &mut slot.abortable)?;
        }
        self.wait(Phase::Begin, 15)?;
        self.stream()?;
        self.command(Phase::Verify)?;
        self.wait(Phase::Verify, 30)?;
        for slot in &self.slots {
            (self.report)(slot.index, FirmwareJobState::Activating);
        }
        self.check()?;
        if self.slots[0].update.address == OtaTarget::Receiver {
            let slot = &mut self.slots[0];
            slot.abortable = false;
            let state = activate_receiver(self.channel, slot.update, self.cancel, reopen)?;
            (self.report)(slot.index, state);
        } else {
            self.command(Phase::Activate)?;
            self.wait(Phase::Activate, 20)?;
        }
        Ok(())
    }

    fn command(&mut self, phase: Phase) -> Result<(), Stop> {
        for slot in &self.slots {
            self.check()?;
            if slot.finished || slot.activating || (phase == Phase::Verify && slot.verified) {
                continue;
            }
            let command = if phase == Phase::Verify {
                OtaCommand::Verify
            } else {
                OtaCommand::Activate
            };
            self.channel
                .send(slot.update.address, command, WRITE_TIMEOUT)?;
        }
        Ok(())
    }

    fn wait(&mut self, phase: Phase, seconds: u64) -> Result<(), Stop> {
        let deadline = self.channel.now() + Duration::from_secs(seconds);
        let mut retry = self.channel.now() + Duration::from_secs(3);
        let sent = if phase == Phase::Begin {
            0
        } else {
            self.image.data.len().div_ceil(PAYLOAD)
        };
        while self.slots.iter().any(|s| match phase {
            Phase::Begin => !s.ready,
            Phase::Verify => !s.verified,
            Phase::Activate => !s.finished,
            Phase::Data => unreachable!(),
        }) {
            if self.channel.now() >= deadline {
                return Err(if phase == Phase::Activate {
                    Stop::ActivationDeadline
                } else {
                    DeviceActionError::TimedOut.into()
                });
            }
            self.consume(phase, sent, POLL)?;
            if phase != Phase::Begin && self.channel.now() >= retry {
                self.command(phase)?;
                retry = self.channel.now() + Duration::from_secs(3);
            }
        }
        Ok(())
    }

    fn consume(&mut self, phase: Phase, sent: usize, timeout: Duration) -> Result<bool, Stop> {
        self.check()?;
        let Some(packet) = self.channel.recv(timeout)? else {
            return Ok(false);
        };
        if phase == Phase::Activate {
            // A received activation acknowledgement can make ABORT unsafe.
            self.check_targets()?;
        } else {
            self.check()?;
        }
        let Ok(status) = OtaStatus::decode(&packet) else {
            return Ok(false);
        };
        let participants = self.slots.len();
        let Some(slot) = self
            .slots
            .iter_mut()
            .find(|slot| !slot.finished && id(slot.update.target.tracker) == status.target_id)
        else {
            return Ok(false);
        };
        if status.code == Code::Idle
            && status.begin_detail == OtaBeginDetail::Busy
            && slot.update.target.tracker.is_some()
        {
            return Ok(false);
        }
        if phase == Phase::Begin
            && status.code == Code::Error
            && status.begin_detail == OtaBeginDetail::DirectRequired
        {
            // The receiver refused this slot before adding it to the shared ring.
            slot.abortable = false;
        }
        let size = self.image.data.len();
        let status_failure = |error| {
            if phase == Phase::Activate {
                Stop::ActivationFailure {
                    index: slot.index,
                    error,
                }
            } else {
                Stop::Failure(error)
            }
        };
        validate(status, sent, size).map_err(status_failure)?;
        if slot.update.target.tracker.is_some() && usize::from(status.target_count) > participants {
            return Err(rejection("Unexpected participant in the ESB OTA ring").into());
        }
        let next = usize::from(status.next_seq);
        let advanced = next > slot.next;
        match status.code {
            Code::Ready | Code::Receiving => {
                if phase == Phase::Begin {
                    if status.bytes_written != 0 || status.ring_count != 0 {
                        return Err(rejection("ESB OTA ring is not empty at BEGIN").into());
                    }
                    slot.ready = true;
                }
            }
            Code::SeqError if phase == Phase::Data && slot.update.target.tracker.is_some() => (),
            Code::VerifyOk if phase != Phase::Begin => slot.verified = true,
            Code::Activating if phase == Phase::Activate => slot.activating = true,
            Code::Complete if phase == Phase::Activate => {
                slot.abortable = false;
                slot.finished = true;
                (self.report)(slot.index, FirmwareJobState::Complete);
            }
            _ => {
                return Err(status_failure(rejection(format!(
                    "Unexpected ESB OTA status {:?} from target {}",
                    status.code, status.target_id
                ))));
            }
        }
        if next >= slot.next {
            slot.next = next;
            slot.ring = usize::from(status.ring_count);
        }
        if (advanced || status.code == Code::VerifyOk) && phase != Phase::Activate {
            (self.report)(slot.index, progress(status.bytes_written as usize, size));
        }
        Ok(advanced)
    }

    fn stream(&mut self) -> Result<(), Stop> {
        let receiver = self.slots[0].update.address == OtaTarget::Receiver;
        let to = self.slots[0].update.address;
        let total = self.image.data.len().div_ceil(PAYLOAD);
        let deadline = self.channel.now() + Duration::from_secs(120);
        let mut last_progress = self.channel.now();
        let mut sent = 0usize;
        let mut highest = 0;
        let mut retries = 0;
        loop {
            self.check()?;
            let consumed = self.slots.iter().map(|slot| slot.next).min().unwrap();
            // Receiver status is throttled; VERIFY flushes the last writes.
            if consumed == total || (receiver && sent == total) {
                return Ok(());
            }
            if self.channel.now() >= deadline {
                return Err(DeviceActionError::TimedOut.into());
            }
            if !receiver
                && self.channel.now().duration_since(last_progress) >= Duration::from_secs(2)
            {
                if retries == 5 {
                    return Err(DeviceActionError::TimedOut.into());
                }
                sent = consumed;
                retries += 1;
                last_progress = self.channel.now();
            }
            let burst = if receiver {
                5
            } else {
                let ring = self.slots.iter().map(|slot| slot.ring).max().unwrap();
                let window = 111usize.saturating_sub(sent.saturating_sub(consumed));
                window
                    .min(127usize.saturating_sub(ring))
                    .min(if consumed == 0 { 8 } else { 48 })
            }
            .min(total - sent);
            for _ in 0..burst {
                self.check()?;
                let start = sent * PAYLOAD;
                let payload = &self.image.data[start..(start + PAYLOAD).min(self.image.data.len())];
                self.channel.send(
                    to,
                    OtaCommand::Data {
                        seq: sent as u16,
                        payload,
                    },
                    WRITE_TIMEOUT,
                )?;
                sent += 1;
            }
            highest = highest.max(sent);
            let timeout = if receiver {
                Duration::from_millis(1)
            } else if burst == 0 {
                POLL
            } else {
                Duration::from_millis(20)
            };
            if self.consume(Phase::Data, highest, timeout)? {
                last_progress = self.channel.now();
            }
        }
    }
}

fn activate_receiver<C: OtaChannel>(
    channel: &mut C,
    update: &EsbUpdate,
    cancel: &AtomicBool,
    mut reopen: impl FnMut() -> Result<C, DeviceActionError>,
) -> Result<FirmwareJobState, DeviceActionError> {
    const PROBE_INTERVAL: Duration = Duration::from_millis(300);
    const RECEIVER_ACTIVATION_WINDOW: Duration = Duration::from_secs(8);
    let receipt = update.receipt();
    let deadline = channel.now() + RECEIVER_ACTIVATION_WINDOW;
    let size = update.image.data.len();
    let mut saw_activating = false;
    // A reboot can interrupt the write acknowledgement itself. Never retry ACTIVATE or ABORT here.
    let _ = channel.send(OtaTarget::Receiver, OtaCommand::Activate, WRITE_TIMEOUT);
    let mut reconnect = false;
    let mut info = None;
    let mut next_probe = channel.now() + PROBE_INTERVAL;
    while channel.now() < deadline && !cancel.load(Ordering::Relaxed) {
        if reconnect {
            match reopen() {
                Ok(new) => {
                    *channel = new;
                    reconnect = false;
                    next_probe = channel.now();
                    info = None;
                }
                Err(_) => {
                    channel.sleep(POLL.min(deadline.saturating_duration_since(channel.now())));
                    continue;
                }
            }
        }
        let remaining = deadline.saturating_duration_since(channel.now());
        if channel.now() >= next_probe && !remaining.is_zero() {
            if channel
                .send(
                    OtaTarget::Receiver,
                    OtaCommand::QueryInfo,
                    WRITE_TIMEOUT.min(remaining),
                )
                .is_ok()
            {
                info = Some(FirmwareInfoAssembler::new(RECEIVER_OTA_ID));
            }
            next_probe = channel.now() + PROBE_INTERVAL;
        }
        let remaining = deadline.saturating_duration_since(channel.now());
        if remaining.is_zero() {
            break;
        }
        let packet = match channel.recv(POLL.min(remaining)) {
            Ok(Some(packet)) if channel.now() <= deadline => packet,
            Ok(_) => continue,
            Err(_) => {
                reconnect = true;
                continue;
            }
        };
        if packet[1] != RECEIVER_OTA_ID {
            continue;
        }
        if let Ok(status) = OtaStatus::decode(&packet) {
            validate(status, size.div_ceil(PAYLOAD), size)?;
            match status.code {
                Code::Complete => return Ok(FirmwareJobState::Complete),
                Code::Activating if !saw_activating => {
                    saw_activating = true;
                    info = None;
                    next_probe = channel.now();
                }
                Code::SeqError => return Err(rejection("Receiver rejected the OTA sequence")),
                _ => (),
            }
        } else if let Some(assembler) = &mut info {
            let all = assembler.push(&packet);
            if (all || (!receipt.bootloader && assembler.has_base()))
                && let Some(fresh) = assembler.finish()
            {
                if !compatible_identity(&update.target.info, &fresh) {
                    return Err(DeviceActionError::TargetChanged);
                }
                if receipt.changed(&fresh) {
                    return Ok(FirmwareJobState::Complete);
                }
                info = None;
            }
        }
    }
    Ok(FirmwareJobState::ActivationUnconfirmed)
}
