//! Session-scoped command and OTA routing for the receiver's existing HID handle.

use std::collections::{BTreeMap, VecDeque};
#[cfg(feature = "legacy")]
use std::sync::Weak;
use std::sync::{Arc, Mutex, mpsc};
use std::time::{Duration, Instant};
use std::{fmt, io};

#[cfg(feature = "legacy")]
use dangofbt_domain::IngressEvent;
use dangofbt_domain::MonoTime;
use dangofbt_protocol::DecodeError;
#[cfg(feature = "legacy")]
use dangofbt_protocol::hid::{
    RCV_HID_OP_TRACKER_EVENT, RCV_HID_OP_TRACKER_OBSERVATION, RCV_HID_TYPE_CMD_ACK, SlimeHidDecoder,
};
use dangofbt_protocol::hid_cmd::{AckPayload, HidCmdAck, HidCommand};
#[cfg(feature = "legacy")]
use dangofbt_protocol::hid_cmd::{HidCmdStatus, decode_ack};
use dangofbt_protocol::hid_ota::{OtaCommand, OtaTarget};

use super::{HidDeviceTransport, READ_TIMEOUT, write_full_report};

const PROBE_TIMEOUT: Duration = Duration::from_millis(1500);
const COMMAND_POLL: Duration = Duration::from_millis(5);
const OTA_POLL: Duration = Duration::from_millis(2);
const OTA_BURST: usize = 8;
const OTA_QUEUE: usize = 64;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PairedSlotInfo {
    pub slot: u8,
    pub rf_addr: [u8; 6],
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReceiverControlSnapshot {
    pub serial: Arc<str>,
    pub protocol_version: Option<u8>,
    pub input_only: bool,
    pub usb_ids: Option<(u16, u16)>,
    pub product: Option<Arc<str>>,
    pub remote_forwarded: bool,
    pub binary_cmd_supported: Option<bool>,
    pub tracker_events_supported: bool,
    /// Includes offline slots announced by the receiver's flash pairing list.
    pub paired_trackers: Vec<PairedSlotInfo>,
}

impl ReceiverControlSnapshot {
    #[must_use]
    pub fn is_slimenrf_receiver(&self) -> bool {
        self.usb_ids.is_some_and(|(vid, pid)| {
            dangofbt_protocol::hid::is_slimenrf_hid_receiver(vid, pid, self.product.as_deref())
        })
    }

    #[must_use]
    pub fn is_direct_tracker(&self) -> bool {
        self.usb_ids.is_some_and(|(vid, pid)| {
            matches!(
                dangofbt_protocol::hid::classify_slimenrf_hid_device(
                    vid,
                    pid,
                    self.product.as_deref(),
                ),
                Some(dangofbt_protocol::hid::SlimeNrfHidRole::DirectTracker)
            )
        })
    }

    /// After a console command, forget the matching pairing or all pairings for `None`.
    pub fn invalidate_legacy_pairings(&self, removed: Option<PairedSlotInfo>) {
        #[cfg(not(feature = "legacy"))]
        let _ = removed;
        #[cfg(feature = "legacy")]
        {
            let session = CONSOLE_ROUTES
                .lock()
                .expect("console routes poisoned")
                .iter()
                .find(|route| Arc::ptr_eq(&route.serial, &self.serial))
                .and_then(|route| route.session.upgrade());
            if let Some(session) = session {
                let mut state = session.lock().expect("receiver session poisoned");
                if state.snapshot.protocol_version != Some(2) {
                    return;
                }
                if let Some(target) = removed {
                    let paired = &mut state.snapshot.paired_trackers;
                    if let Some(index) = paired.iter().position(|entry| *entry == target) {
                        paired.remove(index);
                        state.console_changes.push(PairingChange::Remove(target));
                    }
                } else {
                    state.snapshot.paired_trackers.clear();
                    state.console_changes.clear();
                    state.console_changes.push(PairingChange::Clear);
                }
            }
        }
    }

    #[cfg(feature = "legacy")]
    fn refresh_pairings(&mut self, decoder: &SlimeHidDecoder) {
        self.paired_trackers.clear();
        self.paired_trackers.extend((0..16).filter_map(|slot| {
            decoder
                .legacy_paired_address(slot)
                .map(|rf_addr| PairedSlotInfo { slot, rf_addr })
        }));
    }

    fn writable_legacy(&self) -> bool {
        self.protocol_version == Some(2) && !self.input_only && self.is_slimenrf_receiver()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrackerEvent {
    pub serial: Arc<str>,
    pub slot: u8,
    pub rf_addr: Option<[u8; 6]>,
    pub record: [u8; 16],
}

#[derive(Debug, PartialEq, Eq)]
pub struct CommandReply {
    /// Includes device-side rejection statuses and the WOM summary, if present.
    pub terminal: HidCmdAck,
    pub wom_results: Vec<AckPayload>,
}

#[derive(Debug)]
pub enum ReceiverControlError {
    Busy,
    NotConnected,
    Timeout,
    Unsupported,
    InvalidReport(DecodeError),
    Write(io::Error),
}

use ReceiverControlError as Error;

impl fmt::Display for ReceiverControlError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Busy => f.write_str("receiver control is busy"),
            Self::NotConnected => f.write_str("receiver session is no longer connected"),
            Self::Timeout => f.write_str("receiver reply timed out"),
            Self::Unsupported => f.write_str("receiver does not support this operation"),
            Self::InvalidReport(error) => error.fmt(f),
            Self::Write(error) => write!(f, "receiver write failed: {error}"),
        }
    }
}

impl std::error::Error for ReceiverControlError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::InvalidReport(error) => Some(error),
            Self::Write(error) => Some(error),
            _ => None,
        }
    }
}

impl From<mpsc::RecvTimeoutError> for ReceiverControlError {
    fn from(error: mpsc::RecvTimeoutError) -> Self {
        match error {
            mpsc::RecvTimeoutError::Disconnected => Self::NotConnected,
            mpsc::RecvTimeoutError::Timeout => Self::Timeout,
        }
    }
}

#[derive(Debug)]
struct Caller {
    started: Instant,
    timeout: Duration,
    reply: mpsc::Sender<Result<CommandReply, Error>>,
}

#[cfg(feature = "legacy")]
#[derive(Debug)]
enum PairingChange {
    Remove(PairedSlotInfo),
    Clear,
}

#[cfg(feature = "legacy")]
impl PairingChange {
    fn apply(&self, decoder: &mut SlimeHidDecoder, emit: &mut impl FnMut(IngressEvent)) {
        match self {
            Self::Remove(target) => {
                decoder.invalidate_legacy_slot(target.slot, Some(target.rf_addr), emit)
            }
            Self::Clear => decoder.invalidate_all_legacy_slots(emit),
        }
    }
}

#[derive(Debug)]
struct Pending {
    report: [u8; 64],
    sent_at: Option<Duration>,
    // Only the session's capability probe has no waiting caller.
    caller: Option<Caller>,
    #[cfg(feature = "legacy")]
    wom_results: Vec<AckPayload>,
    #[cfg(feature = "legacy")]
    pairing_change: Option<PairingChange>,
}

#[derive(Debug)]
struct OtaWrite {
    report: [u8; 64],
    outcome: mpsc::Sender<io::Result<usize>>,
}

#[derive(Debug)]
struct Ota {
    writes: VecDeque<OtaWrite>,
    packets: mpsc::SyncSender<[u8; 16]>,
}

#[derive(Debug)]
struct Session {
    snapshot: ReceiverControlSnapshot,
    seq: u8,
    pending: Option<Pending>,
    ota: Option<Ota>,
    #[cfg(feature = "legacy")]
    console_changes: Vec<PairingChange>,
}

impl Session {
    #[cfg(feature = "legacy")]
    fn sync_pairings(
        &mut self,
        decoder: &mut SlimeHidDecoder,
        emit: &mut impl FnMut(IngressEvent),
    ) {
        for change in self.console_changes.drain(..) {
            change.apply(decoder, emit);
        }
        self.snapshot.refresh_pairings(decoder);
    }

    fn expire_command(&mut self) {
        if let Some(pending) = &self.pending
            && let Some(caller) = &pending.caller
            && caller.started.elapsed() >= caller.timeout
        {
            let _ = caller.reply.send(Err(Error::Timeout));
            self.pending = None;
        }
    }

    fn admit(&mut self) -> Result<(), Error> {
        self.expire_command();
        if self.snapshot.protocol_version.is_none() {
            return Err(Error::NotConnected);
        }
        if !self.snapshot.writable_legacy() {
            return Err(Error::Unsupported);
        }
        if self.ota.is_some() || self.pending.as_ref().is_some_and(|p| p.caller.is_some()) {
            return Err(Error::Busy);
        }
        Ok(())
    }

    fn queue(&mut self, command: HidCommand, caller: Option<Caller>) -> Result<(), Error> {
        let seq = self.seq.wrapping_add(1).max(1);
        self.pending = Some(Pending {
            report: command.encode(seq).map_err(Error::InvalidReport)?,
            sent_at: None,
            caller,
            #[cfg(feature = "legacy")]
            wom_results: Vec::new(),
            #[cfg(feature = "legacy")]
            pairing_change: match command {
                HidCommand::Remove => self
                    .snapshot
                    .paired_trackers
                    .last()
                    .copied()
                    .map(PairingChange::Remove),
                HidCommand::Clear => Some(PairingChange::Clear),
                _ => None,
            },
        });
        self.seq = seq;
        Ok(())
    }

    fn expire_probe(&mut self, now: Duration) {
        if let Some(pending) = &self.pending
            && pending.caller.is_none()
            && let Some(sent) = pending.sent_at
            && now.saturating_sub(sent) >= PROBE_TIMEOUT
        {
            self.snapshot.binary_cmd_supported = Some(false);
            self.pending = None;
        }
    }

    #[cfg(feature = "legacy")]
    fn acknowledge(
        &mut self,
        record: &[u8; 16],
        decoder: &mut SlimeHidDecoder,
        emit: &mut impl FnMut(IngressEvent),
    ) {
        self.expire_command();
        let Some(pending) = &mut self.pending else {
            return;
        };
        if pending.sent_at.is_none() || pending.report[1..3] != record[1..3] {
            return;
        }
        let Ok(ack) = decode_ack(record) else {
            return;
        };
        if ack.status == HidCmdStatus::Started {
            if let AckPayload::WomResult { tracker, .. } = ack.payload {
                if let Some(previous) = pending.wom_results.iter_mut().find(|payload| {
                    matches!(payload, AckPayload::WomResult { tracker: slot, .. } if *slot == tracker)
                }) {
                    *previous = ack.payload;
                } else {
                    pending.wom_results.push(ack.payload);
                }
            }
            return;
        }
        if let AckPayload::Added(slot) = ack.payload {
            // ADD sends the six address bytes least significant first, like LegacyRegister.
            let address = std::array::from_fn(|i| pending.report[9 - i]);
            decoder.pair_legacy_slot(slot.get(), address, emit);
            self.snapshot.refresh_pairings(decoder);
        } else if ack.status == HidCmdStatus::Ok
            && let Some(change) = &pending.pairing_change
        {
            change.apply(decoder, emit);
            self.snapshot.refresh_pairings(decoder);
        }
        if let Some(caller) = &pending.caller {
            let _ = caller.reply.send(Ok(CommandReply {
                terminal: ack,
                wom_results: std::mem::take(&mut pending.wom_results),
            }));
        } else {
            self.snapshot.binary_cmd_supported = match ack.status {
                HidCmdStatus::Ok => Some(true),
                HidCmdStatus::NotSupported => Some(false),
                _ => None,
            };
        }
        self.pending = None;
    }
}

type LiveSession = Arc<Mutex<Session>>;

#[cfg(feature = "legacy")]
struct ConsoleRoute {
    serial: Arc<str>,
    session: Weak<Mutex<Session>>,
}

// Snapshots share the connection's serial allocation, even when a reconnect reuses its text.
#[cfg(feature = "legacy")]
static CONSOLE_ROUTES: Mutex<Vec<ConsoleRoute>> = Mutex::new(Vec::new());

#[derive(Debug, Default)]
pub struct ReceiverControlRoutes {
    sessions: Mutex<BTreeMap<Arc<str>, LiveSession>>,
    subscribers: Mutex<Vec<mpsc::SyncSender<TrackerEvent>>>,
}

impl ReceiverControlRoutes {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    pub(super) fn register(
        &self,
        serial: &str,
        input_only: bool,
        usb_ids: Option<(u16, u16)>,
        product: Option<&str>,
        remote_forwarded: bool,
    ) -> Option<Client<'_>> {
        let mut sessions = self.sessions.lock().expect("receiver registry poisoned");
        if serial.is_empty() || sessions.contains_key(serial) {
            return None;
        }
        let serial = Arc::<str>::from(serial);
        let session = Arc::new(Mutex::new(Session {
            snapshot: ReceiverControlSnapshot {
                serial: Arc::clone(&serial),
                protocol_version: None,
                input_only,
                usb_ids,
                product: product.map(Arc::<str>::from),
                remote_forwarded,
                binary_cmd_supported: None,
                tracker_events_supported: false,
                paired_trackers: Vec::new(),
            },
            seq: 0,
            pending: None,
            ota: None,
            #[cfg(feature = "legacy")]
            console_changes: Vec::new(),
        }));
        #[cfg(feature = "legacy")]
        CONSOLE_ROUTES
            .lock()
            .expect("console routes poisoned")
            .push(ConsoleRoute {
                serial: Arc::clone(&serial),
                session: Arc::downgrade(&session),
            });
        sessions.insert(Arc::clone(&serial), Arc::clone(&session));
        Some(Client {
            routes: self,
            serial,
            session,
        })
    }

    fn session(&self, serial: &str) -> Result<LiveSession, Error> {
        self.sessions
            .lock()
            .expect("receiver registry poisoned")
            .get(serial)
            .cloned()
            .ok_or(Error::NotConnected)
    }

    #[must_use]
    pub fn snapshot(&self, serial: &str) -> Option<ReceiverControlSnapshot> {
        let session = self.session(serial).ok()?;
        let state = session.lock().expect("receiver session poisoned");
        Some(state.snapshot.clone())
    }

    #[must_use]
    pub fn snapshots(&self) -> Vec<ReceiverControlSnapshot> {
        self.sessions
            .lock()
            .expect("receiver registry poisoned")
            .values()
            .map(|session| {
                let state = session.lock().expect("receiver session poisoned");
                state.snapshot.clone()
            })
            .collect()
    }

    /// Blocks the caller, never the HID loop. Device statuses are returned in the terminal ACK.
    pub fn send_command(
        &self,
        serial: &str,
        command: HidCommand,
        timeout: Duration,
    ) -> Result<CommandReply, Error> {
        let started = Instant::now();
        let session = self.session(serial)?;
        let rx = {
            let mut state = session.lock().expect("receiver session poisoned");
            state.admit()?;
            if state.pending.is_some() {
                return Err(Error::Busy);
            }
            if state.snapshot.binary_cmd_supported != Some(true) {
                return Err(Error::Unsupported);
            }
            let (reply, rx) = mpsc::channel();
            state.queue(
                command,
                Some(Caller {
                    started,
                    timeout,
                    reply,
                }),
            )?;
            rx
        };
        match rx.recv_timeout(timeout.saturating_sub(started.elapsed())) {
            Ok(reply) => reply,
            Err(mpsc::RecvTimeoutError::Disconnected) => Err(Error::NotConnected),
            Err(mpsc::RecvTimeoutError::Timeout) => {
                let mut state = session.lock().expect("receiver session poisoned");
                // Completion may have admitted a different caller before we acquired the lock.
                if matches!(rx.try_recv(), Err(mpsc::TryRecvError::Empty)) {
                    state.pending = None;
                }
                Err(Error::Timeout)
            }
        }
    }

    /// Slow subscribers skip events rather than blocking pose decoding.
    #[must_use]
    pub fn subscribe_tracker_events(&self) -> mpsc::Receiver<TrackerEvent> {
        let (sender, receiver) = mpsc::sync_channel(64);
        self.subscribers
            .lock()
            .expect("event subscribers poisoned")
            .push(sender);
        receiver
    }

    pub fn acquire_ota_lease(&self, serial: &str) -> Result<OtaLease, Error> {
        let session = self.session(serial)?;
        let mut state = session.lock().expect("receiver session poisoned");
        state.admit()?;
        let (packets, rx) = mpsc::sync_channel(OTA_QUEUE);
        state.ota = Some(Ota {
            writes: VecDeque::new(),
            packets,
        });
        drop(state);
        Ok(OtaLease {
            session,
            packets: rx,
        })
    }
}

/// Exclusive access ends on drop, disconnect or protocol upgrade. Queued writes are cancelled.
#[derive(Debug)]
pub struct OtaLease {
    session: LiveSession,
    packets: mpsc::Receiver<[u8; 16]>,
}

impl OtaLease {
    #[must_use]
    pub fn verify_slot_addr(&self, slot: u8, rf_addr: [u8; 6]) -> bool {
        let state = self.session.lock().expect("receiver session poisoned");
        state.ota.is_some()
            && state
                .snapshot
                .paired_trackers
                .contains(&PairedSlotInfo { slot, rf_addr })
    }

    pub fn write_ota_command(
        &self,
        target: OtaTarget,
        command: OtaCommand<'_>,
    ) -> Result<mpsc::Receiver<io::Result<usize>>, Error> {
        self.write_ota_report(&command.encode(target).map_err(Error::InvalidReport)?)
    }

    /// Queue one unnumbered HID payload. The returned channel reports the actual write result;
    /// disconnection without a result means the queued write was cancelled.
    pub fn write_ota_report(
        &self,
        report: &[u8; 64],
    ) -> Result<mpsc::Receiver<io::Result<usize>>, Error> {
        if !matches!(report[0], 0xf0 | 0xf2 | 0xf3 | 0xf5..=0xf7) {
            return Err(Error::InvalidReport(DecodeError(
                "expected OTA output report",
            )));
        }
        let mut state = self.session.lock().expect("receiver session poisoned");
        let ota = state.ota.as_mut().ok_or(Error::NotConnected)?;
        if ota.writes.len() >= OTA_QUEUE {
            return Err(Error::Busy);
        }
        let (outcome, rx) = mpsc::channel();
        ota.writes.push_back(OtaWrite {
            report: *report,
            outcome,
        });
        Ok(rx)
    }

    pub fn recv_ota_packet(&self, timeout: Duration) -> Result<[u8; 16], Error> {
        let packet = self.packets.recv_timeout(timeout)?;
        let state = self.session.lock().expect("receiver session poisoned");
        if state.ota.is_none() {
            return Err(Error::NotConnected);
        }
        Ok(packet)
    }
}

impl Drop for OtaLease {
    fn drop(&mut self) {
        self.session.lock().expect("receiver session poisoned").ota = None;
    }
}

#[derive(Debug)]
pub(super) struct Client<'a> {
    routes: &'a ReceiverControlRoutes,
    serial: Arc<str>,
    session: LiveSession,
}

impl Client<'_> {
    pub(super) fn set_protocol(&mut self, version: u8) {
        let mut state = self.session.lock().expect("receiver session poisoned");
        if state.snapshot.protocol_version >= Some(version) {
            return;
        }
        state.snapshot.protocol_version = Some(version);
        if state.snapshot.writable_legacy() {
            state.queue(HidCommand::Nop, None).expect("valid NOP");
        } else {
            state.pending = None;
            state.ota = None;
            state.snapshot.binary_cmd_supported = None;
            state.snapshot.tracker_events_supported = false;
            state.snapshot.paired_trackers.clear();
        }
    }

    #[cfg(feature = "legacy-ext")]
    pub(super) fn set_tracker_events_supported(&mut self, supported: bool) {
        let mut state = self.session.lock().expect("receiver session poisoned");
        state.snapshot.tracker_events_supported =
            supported && state.snapshot.protocol_version == Some(2);
    }

    pub(super) fn is_ota_active(&self) -> bool {
        let state = self.session.lock().expect("receiver session poisoned");
        state.ota.is_some()
    }

    pub(super) fn poll_writes(
        &mut self,
        device: &mut impl HidDeviceTransport,
        now: MonoTime,
    ) -> Duration {
        let mut state = self.session.lock().expect("receiver session poisoned");
        let now = now.as_duration();
        state.expire_probe(now);
        if state.ota.is_some() {
            for _ in 0..OTA_BURST {
                let Some(write) = state.ota.as_mut().and_then(|ota| ota.writes.pop_front()) else {
                    break;
                };
                drop(state);
                let _ = write.outcome.send(write_full_report(device, &write.report));
                state = self.session.lock().expect("receiver session poisoned");
            }
            return OTA_POLL;
        }
        state.expire_command();
        let Some(pending) = &mut state.pending else {
            return READ_TIMEOUT;
        };
        if pending.sent_at.is_none() {
            pending.sent_at = Some(now);
            let report = pending.report;
            drop(state);
            if let Err(error) = write_full_report(device, &report) {
                let mut state = self.session.lock().expect("receiver session poisoned");
                // A timeout during I/O can leave a new, still unsent command in this slot.
                state.expire_command();
                if let Some(caller) = state
                    .pending
                    .take_if(|pending| pending.sent_at.is_some())
                    .and_then(|pending| pending.caller)
                {
                    let _ = caller.reply.send(Err(Error::Write(error)));
                }
            }
        }
        COMMAND_POLL
    }

    #[cfg(feature = "legacy")]
    pub(super) fn apply_console_changes(
        &self,
        decoder: &mut SlimeHidDecoder,
        mut emit: impl FnMut(IngressEvent),
    ) {
        let mut state = self.session.lock().expect("receiver session poisoned");
        if !state.console_changes.is_empty() {
            state.sync_pairings(decoder, &mut emit);
        }
    }

    #[cfg(feature = "legacy")]
    pub(super) fn observe_legacy(
        &mut self,
        decoder: &mut SlimeHidDecoder,
        report: &[u8],
        now: MonoTime,
        mut emit: impl FnMut(IngressEvent),
    ) -> bool {
        let mut state = self.session.lock().expect("receiver session poisoned");
        if state.snapshot.protocol_version != Some(2) {
            return false;
        }
        // A console command can arrive while the HID loop decodes this report.
        state.sync_pairings(decoder, &mut emit);
        state.expire_probe(now.as_duration());
        for record in report.as_chunks::<16>().0 {
            match record[0] {
                RCV_HID_TYPE_CMD_ACK if record[1] != 0 => {
                    state.acknowledge(record, decoder, &mut emit)
                }
                RCV_HID_TYPE_CMD_ACK
                    if matches!(
                        record[2],
                        RCV_HID_OP_TRACKER_EVENT | RCV_HID_OP_TRACKER_OBSERVATION
                    ) =>
                {
                    let slot = record[4];
                    let event = TrackerEvent {
                        serial: Arc::clone(&self.serial),
                        slot,
                        rf_addr: decoder.legacy_tracker_address(slot),
                        record: *record,
                    };
                    self.routes
                        .subscribers
                        .lock()
                        .expect("event subscribers poisoned")
                        .retain(|tx| {
                            !matches!(
                                tx.try_send(event.clone()),
                                Err(mpsc::TrySendError::Disconnected(_))
                            )
                        });
                }
                0xf1 | 0xf4 => {
                    if let Some(ota) = &state.ota {
                        let _ = ota.packets.try_send(*record);
                    }
                }
                _ => {}
            }
        }
        state.ota.is_some()
    }
}

impl Drop for Client<'_> {
    fn drop(&mut self) {
        let mut sessions = self
            .routes
            .sessions
            .lock()
            .expect("receiver registry poisoned");
        sessions.remove(&self.serial);
        #[cfg(feature = "legacy")]
        CONSOLE_ROUTES
            .lock()
            .expect("console routes poisoned")
            .retain(|route| !Arc::ptr_eq(&route.serial, &self.serial));
        let mut state = self.session.lock().expect("receiver session poisoned");
        state.snapshot.protocol_version = None;
        state.pending = None;
        state.ota = None;
    }
}

#[cfg(all(test, feature = "legacy"))]
mod tests {
    use std::num::NonZeroU64;
    use std::thread;

    use dangofbt_domain::{CaptureTime, SessionId};
    use dangofbt_protocol::hid_cmd::{ReceiverTarget, TrackerCommand, TrackerSlot, WomOperation};

    use super::*;

    const WAIT: Duration = Duration::from_secs(3);

    #[derive(Default)]
    struct Device {
        writes: Vec<[u8; 64]>,
    }

    impl HidDeviceTransport for Device {
        fn read_report(&mut self, _: &mut [u8; 64], _: Duration) -> io::Result<usize> {
            unreachable!("the test supplies individual reports to the client")
        }

        fn write_report(&mut self, report: &[u8]) -> io::Result<usize> {
            self.writes.push(report.try_into().unwrap());
            Ok(report.len())
        }

        fn serial_number(&self) -> Option<&str> {
            Some("test")
        }
    }

    fn now() -> MonoTime {
        MonoTime::from_elapsed(Duration::from_millis(10))
    }

    fn observe(client: &mut Client<'_>, record: &[u8]) {
        let mut decoder = SlimeHidDecoder::new(SessionId(NonZeroU64::MIN));
        client.observe_legacy(&mut decoder, record, now(), |_| {});
    }

    fn next_ack(client: &mut Client<'_>, device: &mut Device) -> [u8; 16] {
        let start = Instant::now();
        let count = device.writes.len();
        while device.writes.len() == count {
            assert!(start.elapsed() < WAIT, "command was not written");
            let poll = client.poll_writes(device, now());
            if device.writes.len() != count {
                assert_eq!(poll, COMMAND_POLL);
                break;
            }
            thread::yield_now();
        }
        let mut ack = [0; 16];
        ack[0] = RCV_HID_TYPE_CMD_ACK;
        ack[1..3].copy_from_slice(&device.writes[count][1..3]);
        ack
    }

    fn connected<'a>(routes: &'a ReceiverControlRoutes, device: &mut Device) -> Client<'a> {
        let mut client = routes
            .register("test", false, Some((0x1209, 0x7690)), None, false)
            .unwrap();
        client.set_protocol(2);
        let ack = next_ack(&mut client, device);
        observe(&mut client, &ack);
        client
    }

    #[test]
    fn flash_pairings_survive_wake_without_attributing_offline_events() {
        let routes = ReceiverControlRoutes::new();
        let mut client = connected(&routes, &mut Device::default());
        let events = routes.subscribe_tracker_events();
        let mut decoder = SlimeHidDecoder::new(SessionId(NonZeroU64::MIN));
        let mut feed = |record: [u8; 16]| {
            decoder
                .decode_report_bytes(&record, CaptureTime(now()), |_| {})
                .unwrap();
            client.observe_legacy(&mut decoder, &record, now(), |_| {});
        };
        let mut flash = [0; 16];
        flash[..8].copy_from_slice(&[0xff, 15, 1, 2, 3, 4, 5, 6]);
        feed(flash);
        let paired = PairedSlotInfo {
            slot: 15,
            rf_addr: [6, 5, 4, 3, 2, 1],
        };
        assert_eq!(routes.snapshot("test").unwrap().paired_trackers, [paired]);

        let mut event = [0; 16];
        event[..5].copy_from_slice(&[RCV_HID_TYPE_CMD_ACK, 0, RCV_HID_OP_TRACKER_EVENT, 1, 15]);
        feed(event);
        assert_eq!(events.try_recv().unwrap().rf_addr, None);
        let mut status = [0; 16];
        status[..2].copy_from_slice(&[3, 15]);
        feed(status);
        feed(event);
        assert_eq!(events.try_recv().unwrap().rf_addr, Some(paired.rf_addr));
        assert_eq!(routes.snapshot("test").unwrap().paired_trackers, [paired]);
    }

    fn paired_decoder(client: &mut Client<'_>) -> SlimeHidDecoder {
        let mut decoder = SlimeHidDecoder::new(SessionId(NonZeroU64::MIN));
        let mut report = [0; 64];
        for (slot, pair) in report.as_chunks_mut::<32>().0.iter_mut().enumerate() {
            let slot = slot as u8;
            pair[..8].copy_from_slice(&[255, slot, slot + 1, 2, 3, 4, 5, 6]);
            pair[16..18].copy_from_slice(&[3, slot]);
        }
        decoder
            .decode_report_bytes(&report, CaptureTime(now()), |_| {})
            .unwrap();
        client.observe_legacy(&mut decoder, &report, now(), |_| {});
        decoder
    }

    #[test]
    fn immediate_remove_after_add_preserves_the_previous_highest_pairing() {
        let routes = ReceiverControlRoutes::new();
        let mut device = Device::default();
        let mut client = connected(&routes, &mut device);
        let mut decoder = paired_decoder(&mut client);
        let original = routes.snapshot("test").unwrap().paired_trackers;
        let add = HidCommand::Add {
            address: 0x0123_4567_89ab,
        };
        let address = [0x01, 0x23, 0x45, 0x67, 0x89, 0xab];
        thread::scope(|scope| {
            let call = scope.spawn(|| {
                routes.send_command("test", add, WAIT).unwrap();
                let paired = routes.snapshot("test").unwrap().paired_trackers;
                routes
                    .send_command("test", HidCommand::Remove, WAIT)
                    .unwrap();
                paired
            });
            let mut ack = next_ack(&mut client, &mut device);
            ack[4] = 2;
            client.observe_legacy(&mut decoder, &ack, now(), |_| panic!("offline ADD"));
            assert_eq!(decoder.legacy_paired_address(2), Some(address));
            assert_eq!(decoder.legacy_tracker_address(2), None);
            let ack = next_ack(&mut client, &mut device);
            client.observe_legacy(&mut decoder, &ack, now(), |_| {
                panic!("removed live tracker")
            });
            let paired = call.join().unwrap();
            assert_eq!(
                paired.last(),
                Some(&PairedSlotInfo {
                    slot: 2,
                    rf_addr: address
                })
            );
        });
        assert_eq!(decoder.legacy_paired_address(2), None);
        assert_eq!(routes.snapshot("test").unwrap().paired_trackers, original);
    }

    #[test]
    fn rejected_add_does_not_replace_a_live_pairing() {
        let routes = ReceiverControlRoutes::new();
        let mut device = Device::default();
        let mut client = connected(&routes, &mut device);
        let mut decoder = paired_decoder(&mut client);
        let original = routes.snapshot("test").unwrap().paired_trackers;
        thread::scope(|scope| {
            let call =
                scope.spawn(|| routes.send_command("test", HidCommand::Add { address: 42 }, WAIT));
            let mut ack = next_ack(&mut client, &mut device);
            ack[4] = 1;
            for status in [7, 2] {
                ack[3] = status;
                client.observe_legacy(&mut decoder, &ack, now(), |_| {
                    panic!("replaced live tracker")
                });
                assert_eq!(decoder.legacy_tracker_address(1), Some(original[1].rf_addr));
                assert_eq!(routes.snapshot("test").unwrap().paired_trackers, original);
            }
            assert_eq!(
                call.join().unwrap().unwrap().terminal.status,
                HidCmdStatus::NoSpace
            );
        });
    }

    #[test]
    fn remove_acks_pop_the_highest_pairing_before_reply() {
        let routes = ReceiverControlRoutes::new();
        let mut device = Device::default();
        let mut client = connected(&routes, &mut device);
        let mut decoder = paired_decoder(&mut client);
        thread::scope(|scope| {
            for slot in [1, 0] {
                let call = scope.spawn(|| {
                    routes
                        .send_command("test", HidCommand::Remove, WAIT)
                        .unwrap();
                    routes.snapshot("test").unwrap().paired_trackers
                });
                let ack = next_ack(&mut client, &mut device);
                let mut events = Vec::new();
                client.observe_legacy(&mut decoder, &ack, now(), |event| events.push(event));
                assert_eq!(decoder.legacy_paired_address(slot), None);
                let paired = call.join().unwrap();
                assert_eq!(paired.len(), usize::from(slot));
                if slot == 1 {
                    assert_eq!(paired[0].slot, 0);
                }
                assert!(
                    matches!(events.as_slice(), [IngressEvent::TrackerUnpaired { channel }]
                    if channel.channel.0 == u16::from(slot))
                );
            }
        });
    }

    #[test]
    fn remove_ack_does_not_forget_a_replacement_in_the_same_slot() {
        let routes = ReceiverControlRoutes::new();
        let mut device = Device::default();
        let mut client = connected(&routes, &mut device);
        let mut decoder = paired_decoder(&mut client);
        thread::scope(|scope| {
            let call = scope.spawn(|| routes.send_command("test", HidCommand::Remove, WAIT));
            let ack = next_ack(&mut client, &mut device);
            let mut report = [0; 32];
            report[..8].copy_from_slice(&[255, 1, 9, 2, 3, 4, 5, 6]);
            report[16..18].copy_from_slice(&[3, 1]);
            decoder
                .decode_report_bytes(&report, CaptureTime(now()), |_| {})
                .unwrap();
            client.observe_legacy(&mut decoder, &report, now(), |_| {});
            client.observe_legacy(&mut decoder, &ack, now(), |_| {
                panic!("unpaired replacement")
            });
            assert_eq!(
                call.join().unwrap().unwrap().terminal.status,
                HidCmdStatus::Ok
            );
            let replacement = [6, 5, 4, 3, 2, 9];
            assert_eq!(decoder.legacy_tracker_address(1), Some(replacement));
            assert_eq!(
                routes.snapshot("test").unwrap().paired_trackers[1].rf_addr,
                replacement
            );
        });
    }

    #[test]
    fn clear_requires_a_matching_success_and_unpairs_before_reply() {
        let routes = ReceiverControlRoutes::new();
        let mut device = Device::default();
        let mut client = connected(&routes, &mut device);
        let mut decoder = paired_decoder(&mut client);
        let mut events = Vec::new();
        thread::scope(|scope| {
            for status in [3, 0] {
                let call = scope.spawn(|| {
                    routes
                        .send_command("test", HidCommand::Clear, WAIT)
                        .unwrap();
                    routes.snapshot("test").unwrap().paired_trackers
                });
                let mut ack = next_ack(&mut client, &mut device);
                for index in [1, 2, 3] {
                    let mut other = ack;
                    other[index] = if index == 3 { 7 } else { other[index] + 1 };
                    client.observe_legacy(&mut decoder, &other, now(), |event| events.push(event));
                    assert!(events.is_empty());
                    assert_eq!(routes.snapshot("test").unwrap().paired_trackers.len(), 2);
                }
                ack[3] = status;
                client.observe_legacy(&mut decoder, &ack, now(), |event| events.push(event));
                let paired = call.join().unwrap();
                if status != 0 {
                    assert_eq!(paired.len(), 2);
                    assert!(events.is_empty());
                } else {
                    assert!(paired.is_empty());
                    assert_eq!(decoder.legacy_paired_address(0), None);
                    assert_eq!(decoder.legacy_paired_address(1), None);
                    assert!(matches!(events.as_slice(), [
                        IngressEvent::TrackerUnpaired { channel: a },
                        IngressEvent::TrackerUnpaired { channel: b },
                    ] if a.channel.0 == 0 && b.channel.0 == 1));
                }
            }
        });
    }

    #[test]
    fn console_clear_is_scoped_to_the_live_connection() {
        let routes = ReceiverControlRoutes::new();
        let mut device = Device::default();
        let original = connected(&routes, &mut device);
        let stale = routes.snapshot("test").unwrap();
        drop(original);
        let mut client = connected(&routes, &mut device);
        let mut decoder = paired_decoder(&mut client);
        stale.invalidate_legacy_pairings(None);
        assert_eq!(routes.snapshot("test").unwrap().paired_trackers.len(), 2);
        routes
            .snapshot("test")
            .unwrap()
            .invalidate_legacy_pairings(None);
        client.observe_legacy(&mut decoder, &[], now(), |_| {});
        assert!(routes.snapshot("test").unwrap().paired_trackers.is_empty());
        assert_eq!(decoder.legacy_paired_address(0), None);
        assert_eq!(decoder.legacy_paired_address(1), None);
    }

    #[test]
    fn console_remove_requires_both_slot_and_address_and_preserves_other_pairings() {
        let routes = ReceiverControlRoutes::new();
        let mut client = connected(&routes, &mut Device::default());
        let mut decoder = paired_decoder(&mut client);
        let snapshot = routes.snapshot("test").unwrap();
        let target = snapshot.paired_trackers[0];
        let other = snapshot.paired_trackers[1];
        snapshot.invalidate_legacy_pairings(Some(PairedSlotInfo {
            slot: other.slot,
            ..target
        }));
        assert_eq!(
            routes.snapshot("test").unwrap().paired_trackers,
            [target, other]
        );
        snapshot.invalidate_legacy_pairings(Some(target));
        assert_eq!(routes.snapshot("test").unwrap().paired_trackers, [other]);
        let mut events = Vec::new();
        client.apply_console_changes(&mut decoder, |event| events.push(event));
        assert!(
            matches!(events.as_slice(), [IngressEvent::TrackerUnpaired { channel }] if channel.channel.0 == 0)
        );
        assert_eq!(decoder.legacy_paired_address(0), None);
        assert_eq!(decoder.legacy_tracker_address(1), Some(other.rf_addr));
        assert_eq!(routes.snapshot("test").unwrap().paired_trackers, [other]);
    }

    #[test]
    fn ota_defers_unsent_probe_and_allows_a_sent_probe_to_finish() {
        let routes = ReceiverControlRoutes::new();
        let mut device = Device::default();
        let mut client = routes
            .register("test", false, Some((0x1209, 0x7690)), None, false)
            .unwrap();
        client.set_protocol(2);
        let lease = routes.acquire_ota_lease("test").unwrap();
        assert_eq!(client.poll_writes(&mut device, now()), OTA_POLL);
        assert!(device.writes.is_empty());
        drop(lease);

        let mut ack = next_ack(&mut client, &mut device);
        let lease = routes.acquire_ota_lease("test").unwrap();
        ack[3] = 3;
        observe(&mut client, &ack);
        assert_eq!(routes.snapshot("test").unwrap().binary_cmd_supported, None);
        drop(lease);
        assert_eq!(client.poll_writes(&mut device, now()), READ_TIMEOUT);
        assert_eq!(device.writes.len(), 1);
    }

    #[test]
    fn started_keeps_admission_until_matching_terminal_ack() {
        let routes = ReceiverControlRoutes::new();
        let mut device = Device::default();
        let mut client = connected(&routes, &mut device);
        thread::scope(|scope| {
            let call = scope.spawn(|| routes.send_command("test", HidCommand::List, WAIT));
            let mut ack = next_ack(&mut client, &mut device);
            let mut wrong_seq = ack;
            wrong_seq[1] += 1;
            observe(&mut client, &wrong_seq);
            let mut wrong_opcode = ack;
            wrong_opcode[2] += 1;
            observe(&mut client, &wrong_opcode);
            ack[3] = 7;
            observe(&mut client, &ack);
            assert!(matches!(
                routes.send_command("test", HidCommand::Info, Duration::ZERO),
                Err(Error::Busy)
            ));
            assert!(matches!(routes.acquire_ota_lease("test"), Err(Error::Busy)));
            assert_eq!(client.poll_writes(&mut device, now()), COMMAND_POLL);
            assert_eq!(device.writes.len(), 2);
            ack[3] = 0;
            observe(&mut client, &ack);
            assert_eq!(
                call.join().unwrap().unwrap().terminal,
                decode_ack(&ack).unwrap()
            );
        });
    }

    #[test]
    fn timeout_cancels_queued_write_and_queued_status_is_terminal() {
        let routes = ReceiverControlRoutes::new();
        let mut device = Device::default();
        let mut client = connected(&routes, &mut device);
        assert!(matches!(
            routes.send_command("test", HidCommand::Clear, Duration::ZERO),
            Err(Error::Timeout)
        ));
        assert_eq!(client.poll_writes(&mut device, now()), READ_TIMEOUT);
        assert_eq!(device.writes.len(), 1);
        thread::scope(|scope| {
            let call = scope.spawn(|| routes.send_command("test", HidCommand::Info, WAIT));
            let mut ack = next_ack(&mut client, &mut device);
            ack[3] = 6;
            observe(&mut client, &ack);
            let reply = call.join().unwrap().unwrap();
            assert_eq!(reply.terminal.status, HidCmdStatus::Queued);
        });
    }

    #[test]
    fn poll_discards_expired_work_even_if_the_caller_has_not_resumed() {
        let routes = ReceiverControlRoutes::new();
        let mut device = Device::default();
        let mut client = connected(&routes, &mut device);
        let (reply, rx) = mpsc::channel();
        let caller = Caller {
            started: Instant::now(),
            timeout: Duration::ZERO,
            reply,
        };
        client
            .session
            .lock()
            .unwrap()
            .queue(HidCommand::Clear, Some(caller))
            .unwrap();
        assert_eq!(client.poll_writes(&mut device, now()), READ_TIMEOUT);
        assert_eq!(device.writes.len(), 1);
        assert!(matches!(rx.try_recv(), Ok(Err(Error::Timeout))));
        assert!(routes.acquire_ota_lease("test").is_ok());
    }

    #[test]
    fn started_does_not_extend_the_deadline_or_accept_a_late_success() {
        let routes = ReceiverControlRoutes::new();
        let mut device = Device::default();
        let mut client = connected(&routes, &mut device);
        thread::scope(|scope| {
            let call = scope.spawn(|| routes.send_command("test", HidCommand::List, WAIT));
            let mut ack = next_ack(&mut client, &mut device);
            ack[3] = 7;
            observe(&mut client, &ack);
            {
                let mut session = client.session.lock().unwrap();
                let pending = session.pending.as_mut().unwrap();
                pending.caller.as_mut().unwrap().timeout = Duration::ZERO;
            }
            ack[3] = 0;
            observe(&mut client, &ack);
            assert!(matches!(call.join().unwrap(), Err(Error::Timeout)));
            assert!(routes.acquire_ota_lease("test").is_ok());
        });
    }

    #[test]
    fn terminal_device_statuses_are_replies_not_transport_errors() {
        let routes = ReceiverControlRoutes::new();
        let mut device = Device::default();
        let mut client = connected(&routes, &mut device);
        thread::scope(|scope| {
            for (wire, expected) in [
                (0, HidCmdStatus::Ok),
                (1, HidCmdStatus::InvalidArg),
                (2, HidCmdStatus::NoSpace),
                (3, HidCmdStatus::Busy),
                (4, HidCmdStatus::NotFound),
                (5, HidCmdStatus::NotSupported),
                (6, HidCmdStatus::Queued),
                (255, HidCmdStatus::Unknown(255)),
            ] {
                let call = scope.spawn(|| routes.send_command("test", HidCommand::List, WAIT));
                let mut ack = next_ack(&mut client, &mut device);
                ack[3] = wire;
                observe(&mut client, &ack);
                assert_eq!(call.join().unwrap().unwrap().terminal.status, expected);
            }
        });
    }

    #[test]
    fn wom_keeps_each_tracker_result_and_partial_failure_summary() {
        let routes = ReceiverControlRoutes::new();
        let mut device = Device::default();
        let mut client = connected(&routes, &mut device);
        let command = HidCommand::Tracker {
            target: ReceiverTarget::All,
            command: TrackerCommand::Wom(WomOperation::Query),
        };
        thread::scope(|scope| {
            let call = scope.spawn(|| routes.send_command("test", command, WAIT));
            let mut ack = next_ack(&mut client, &mut device);
            assert_eq!(ack[2], 0x28);
            ack[3] = 7;
            observe(&mut client, &ack);
            ack[4..12].copy_from_slice(&[1, 0, 10, 0, 0, 0, 42, 0]);
            observe(&mut client, &ack);
            ack[4..12].copy_from_slice(&[1, 1, 0, 0, 5, 0, 42, 0]);
            observe(&mut client, &ack);
            ack[4..12].copy_from_slice(&[1, 0, 15, 0, 0, 0, 42, 0]);
            observe(&mut client, &ack);
            ack[3..15].copy_from_slice(&[4, 2, 42, 0, 1, 0, 0, 0, 2, 0, 0, 0]);
            observe(&mut client, &ack);
            let reply = call.join().unwrap().unwrap();
            assert_eq!(reply.terminal.status, HidCmdStatus::NotFound);
            assert_eq!(
                reply.terminal.payload,
                AckPayload::WomSummary {
                    token: 42,
                    success_mask: 1,
                    failure_mask: 2,
                }
            );
            assert_eq!(
                reply.wom_results,
                [
                    AckPayload::WomResult {
                        tracker: TrackerSlot::new(0).unwrap(),
                        value: 15,
                        errno: 0,
                        token: 42,
                    },
                    AckPayload::WomResult {
                        tracker: TrackerSlot::new(1).unwrap(),
                        value: 0,
                        errno: 5,
                        token: 42,
                    },
                ]
            );
        });
    }

    #[test]
    fn disconnect_and_upgrade_invalidate_only_their_own_session() {
        let routes = ReceiverControlRoutes::new();
        let mut device = Device::default();
        let mut client = connected(&routes, &mut device);
        thread::scope(|scope| {
            let call = scope.spawn(|| routes.send_command("test", HidCommand::List, WAIT));
            next_ack(&mut client, &mut device);
            drop(client);
            assert!(routes.snapshot("test").is_none());
            let mut replacement = connected(&routes, &mut device);
            assert!(matches!(call.join().unwrap(), Err(Error::NotConnected)));
            let lease = routes.acquire_ota_lease("test").unwrap();
            let write = lease
                .write_ota_command(OtaTarget::Receiver, OtaCommand::Abort)
                .unwrap();
            replacement.set_protocol(3);
            assert!(matches!(
                write.try_recv(),
                Err(mpsc::TryRecvError::Disconnected)
            ));
            assert!(matches!(
                lease.recv_ota_packet(Duration::ZERO),
                Err(Error::NotConnected)
            ));
            drop(replacement);
            let current = connected(&routes, &mut device);
            let _current_lease = routes.acquire_ota_lease("test").unwrap();
            drop(lease);
            assert!(current.is_ota_active());
        });
    }
}
