//! Per-connection SlimeNRF HID receiver negotiation, polling, and engine ingress.

use std::collections::VecDeque;
use std::fmt;
use std::io;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use dangofbt_domain::{
    CaptureTime, DongleHardwareMeta, DongleId, IngressEvent, MonoTime, TransportOrigin,
};
use dangofbt_protocol::hid::{
    Command, HID_REPORT_SIZE, HidProtocolVersion, SlimeHidDecoder, TRACKER_EVENT_MASK_ALL,
    TRACKER_EVENT_STATUS_ENOENT, TRACKER_EVENT_STATUS_OK, TrackerEventsAck, is_v3_non_basic_report,
    v3_basic_dongle_protocol_version,
};

use crate::{IngressError, IngressPort, RunningServer};

mod firmware;
pub(crate) use firmware::FirmwareRoutes;

/// Number of consecutive empty reads before the receiver must be reopened.
pub const REOPEN_EMPTY_READ_THRESHOLD: u8 = 30;
const READ_TIMEOUT: Duration = Duration::from_millis(100);
const HELLO_RETRY_INTERVAL: Duration = Duration::from_millis(500);
const LEGACY_NEGOTIATION_GRACE: Duration = Duration::from_secs(1);
const V3_HELLO_KEEPALIVE_INTERVAL: Duration = Duration::from_secs(10);
const HELLO_TRACKER_RETRY_INTERVAL: Duration = Duration::from_millis(500);
const MAX_BUFFERED_LEGACY_REPORTS: usize = 256;
const LEGACY_PACKET_SIZE: usize = 16;
const TRACKER_EVENTS_PROBE_TIMEOUT: Duration = Duration::from_millis(1500);
const TRACKER_EVENTS_DEFAULT_LEASE_MS: u16 = 15_000;
const TRACKER_EVENTS_RESUBSCRIBE_BACKOFF: Duration = Duration::from_secs(2);

type DecoderSession<'a> = (SlimeHidDecoder, &'a IngressPort);

fn system_unix_time_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .ok()
        .and_then(|d| u64::try_from(d.as_millis()).ok())
        .unwrap_or(0)
}

#[derive(Debug)]
struct V3ControlClient {
    next_seq: u8,
    next_hello_at: MonoTime,
    hello_tracker_next: [Option<MonoTime>; 256],
}

impl V3ControlClient {
    const fn new(now: MonoTime) -> Self {
        Self {
            next_seq: 0,
            next_hello_at: now,
            hello_tracker_next: [None; 256],
        }
    }

    fn alloc_seq(&mut self) -> u8 {
        let seq = self.next_seq;
        self.next_seq = seq.wrapping_add(1);
        seq
    }

    fn send_hello_dongle(
        &mut self,
        device: &mut impl HidDeviceTransport,
        send_all: bool,
        now: MonoTime,
        next_interval: Duration,
    ) -> io::Result<()> {
        let seq = self.alloc_seq();
        send_command(
            device,
            Command::HelloDongle {
                seq,
                send_all,
                server_time_ms: system_unix_time_ms(),
            },
        )?;
        self.next_hello_at = MonoTime::from_elapsed(now.as_duration() + next_interval);
        Ok(())
    }

    fn send_trackers_list(&mut self, device: &mut impl HidDeviceTransport) -> io::Result<()> {
        let seq = self.alloc_seq();
        send_command(device, Command::SendTrackersList { seq })
    }

    fn schedule_keepalive(&mut self, now: MonoTime) {
        self.next_hello_at =
            MonoTime::from_elapsed(now.as_duration() + V3_HELLO_KEEPALIVE_INTERVAL);
    }

    fn tick_negotiating(
        &mut self,
        device: &mut impl HidDeviceTransport,
        now: MonoTime,
    ) -> io::Result<()> {
        if now >= self.next_hello_at {
            self.send_hello_dongle(device, true, now, HELLO_RETRY_INTERVAL)?;
        }
        Ok(())
    }

    fn tick_v3(
        &mut self,
        device: &mut impl HidDeviceTransport,
        decoder: &SlimeHidDecoder,
        now: MonoTime,
    ) -> io::Result<()> {
        if now >= self.next_hello_at {
            self.send_hello_dongle(device, false, now, V3_HELLO_KEEPALIVE_INTERVAL)?;
        }
        let mut pending = [false; 256];
        for tracker in decoder.pending_hello_trackers() {
            pending[usize::from(tracker)] = true;
        }
        for (index, slot_due) in self.hello_tracker_next.iter_mut().enumerate() {
            if !pending[index] {
                *slot_due = None;
                continue;
            }
            if slot_due.is_none_or(|due| now >= due) {
                let seq = self.next_seq;
                self.next_seq = seq.wrapping_add(1);
                send_command(
                    device,
                    Command::HelloTracker {
                        seq,
                        tracker: index as u8,
                        server_time_ms: system_unix_time_ms(),
                    },
                )?;
                *slot_due = Some(MonoTime::from_elapsed(
                    now.as_duration() + HELLO_TRACKER_RETRY_INTERVAL,
                ));
            }
        }
        Ok(())
    }
}

struct BufferedReport {
    bytes: [u8; HID_REPORT_SIZE],
    len: usize,
    captured_at: CaptureTime,
}

#[derive(Default)]
struct NegotiatingState {
    legacy_deadline: Option<MonoTime>,
    buffered: VecDeque<BufferedReport>,
}

impl NegotiatingState {
    fn push_legacy(&mut self, report: &[u8], captured_at: CaptureTime) {
        if self.buffered.len() >= MAX_BUFFERED_LEGACY_REPORTS {
            self.buffered.pop_front();
        }
        let mut bytes = [0u8; HID_REPORT_SIZE];
        bytes[..report.len()].copy_from_slice(report);
        self.buffered.push_back(BufferedReport {
            bytes,
            len: report.len(),
            captured_at,
        });
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LegacyEventsState {
    Inactive,
    Probing {
        sent_at: MonoTime,
        seq: u8,
    },
    Subscribing {
        sent_at: MonoTime,
        seq: u8,
        interval: Duration,
    },
    Subscribed {
        next_renew: MonoTime,
        interval: Duration,
    },
    RetrySubscribe {
        at: MonoTime,
        interval: Duration,
    },
    Unsupported,
}

#[derive(Debug)]
struct LegacyEventsClient {
    state: LegacyEventsState,
    next_seq: u8,
}

impl LegacyEventsClient {
    const fn new() -> Self {
        Self {
            state: LegacyEventsState::Inactive,
            next_seq: 1,
        }
    }

    fn alloc_seq(&mut self) -> u8 {
        let seq = self.next_seq;
        self.next_seq = seq.wrapping_add(1).max(1);
        seq
    }

    fn renew_interval(lease_ms: u16) -> Duration {
        let effective = if lease_ms == 0 {
            TRACKER_EVENTS_DEFAULT_LEASE_MS
        } else {
            lease_ms
        };
        let third_ms = u64::from(effective) / 3;
        Duration::from_millis(third_ms.clamp(2_000, 10_000))
    }

    fn start_probe(
        &mut self,
        device: &mut impl HidDeviceTransport,
        now: MonoTime,
    ) -> io::Result<()> {
        let seq = self.alloc_seq();
        send_command(device, Command::query_tracker_events(seq))?;
        self.state = LegacyEventsState::Probing { sent_at: now, seq };
        Ok(())
    }

    fn on_ack(
        &mut self,
        device: &mut impl HidDeviceTransport,
        ack: TrackerEventsAck,
        now: MonoTime,
    ) -> io::Result<()> {
        match self.state {
            LegacyEventsState::Probing { seq, .. } if ack.seq == seq => {
                if ack.supports_tracker_events() {
                    let interval = Self::renew_interval(ack.lease_ms);
                    let sub_seq = self.alloc_seq();
                    send_command(
                        device,
                        Command::subscribe_tracker_events(sub_seq, TRACKER_EVENT_MASK_ALL),
                    )?;
                    self.state = LegacyEventsState::Subscribing {
                        sent_at: now,
                        seq: sub_seq,
                        interval,
                    };
                } else {
                    self.state = LegacyEventsState::Unsupported;
                }
            }
            LegacyEventsState::Subscribing { seq, interval, .. } if ack.seq == seq => {
                if ack.supports_tracker_events() && ack.active {
                    let interval = if ack.lease_ms > 0 {
                        Self::renew_interval(ack.lease_ms)
                    } else {
                        interval
                    };
                    self.state = LegacyEventsState::Subscribed {
                        next_renew: MonoTime::from_elapsed(now.as_duration() + interval),
                        interval,
                    };
                } else {
                    self.state = LegacyEventsState::Unsupported;
                }
            }
            LegacyEventsState::Subscribed { interval, .. } => {
                if ack.status == TRACKER_EVENT_STATUS_OK && ack.active {
                    let interval = if ack.lease_ms > 0 {
                        Self::renew_interval(ack.lease_ms)
                    } else {
                        interval
                    };
                    self.state = LegacyEventsState::Subscribed {
                        next_renew: MonoTime::from_elapsed(now.as_duration() + interval),
                        interval,
                    };
                } else if ack.status == TRACKER_EVENT_STATUS_ENOENT || !ack.active {
                    self.state = LegacyEventsState::RetrySubscribe {
                        at: MonoTime::from_elapsed(
                            now.as_duration() + TRACKER_EVENTS_RESUBSCRIBE_BACKOFF,
                        ),
                        interval,
                    };
                } else {
                    self.state = LegacyEventsState::Unsupported;
                }
            }
            _ => (),
        }
        Ok(())
    }

    fn tick(&mut self, device: &mut impl HidDeviceTransport, now: MonoTime) -> io::Result<()> {
        match self.state {
            LegacyEventsState::Probing { sent_at, .. }
            | LegacyEventsState::Subscribing { sent_at, .. } => {
                if now
                    .checked_since(sent_at)
                    .is_some_and(|dt| dt >= TRACKER_EVENTS_PROBE_TIMEOUT)
                {
                    self.state = LegacyEventsState::Unsupported;
                }
            }
            LegacyEventsState::Subscribed {
                next_renew,
                interval,
            } if now >= next_renew => {
                let seq = self.alloc_seq();
                send_command(
                    device,
                    Command::renew_tracker_events(seq, TRACKER_EVENT_MASK_ALL),
                )?;
                self.state = LegacyEventsState::Subscribed {
                    next_renew: MonoTime::from_elapsed(now.as_duration() + interval),
                    interval,
                };
            }
            LegacyEventsState::RetrySubscribe { at, interval } if now >= at => {
                let seq = self.alloc_seq();
                send_command(
                    device,
                    Command::subscribe_tracker_events(seq, TRACKER_EVENT_MASK_ALL),
                )?;
                self.state = LegacyEventsState::Subscribing {
                    sent_at: now,
                    seq,
                    interval,
                };
            }
            _ => (),
        }
        Ok(())
    }

    fn unsubscribe_best_effort(&mut self, device: &mut impl HidDeviceTransport) {
        if matches!(
            self.state,
            LegacyEventsState::Subscribed { .. } | LegacyEventsState::Subscribing { .. }
        ) {
            let seq = self.alloc_seq();
            let _ = send_command(device, Command::unsubscribe_tracker_events(seq));
        }
        self.state = LegacyEventsState::Inactive;
    }
}

/// One open HID receiver. Report sizes are the bytes seen by the protocol codec.
pub trait HidDeviceTransport {
    /// Reads one input report. A timeout may be returned as `Ok(0)` or an I/O timeout.
    ///
    /// # Errors
    ///
    /// Returns a transport error if the report cannot be read.
    fn read_report(
        &mut self,
        buf: &mut [u8; HID_REPORT_SIZE],
        timeout: Duration,
    ) -> io::Result<usize>;

    /// Writes one 64-byte USB output report payload (transports prepend report ID 0 if required).
    ///
    /// # Errors
    ///
    /// Return [`io::ErrorKind::Unsupported`] for an input-only HID interface.
    /// Short writes, disconnects and other transport failures remain errors.
    fn write_report(&mut self, buf: &[u8]) -> io::Result<usize>;

    /// USB vendor and product IDs, when available.
    fn usb_ids(&self) -> Option<(u16, u16)> {
        None
    }

    /// Returns the USB serial number, when available.
    fn serial_number(&self) -> Option<&str>;

    /// USB descriptors used when a receiver does not report its own model or vendor.
    fn product_string(&self) -> Option<&str> {
        None
    }
    fn manufacturer_string(&self) -> Option<&str> {
        None
    }
}

fn with_usb_descriptors(
    device: &impl HidDeviceTransport,
    mut meta: DongleHardwareMeta,
) -> DongleHardwareMeta {
    if meta.model.as_deref().is_none_or(str::is_empty) {
        meta.model = device.product_string().map(Box::from);
    }
    if meta.manufacturer.as_deref().is_none_or(str::is_empty) {
        meta.manufacturer = device.manufacturer_string().map(Box::from);
    }
    meta
}

/// Normal reason for ending a single receiver connection.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HidReceiverExit {
    /// The caller asked the receiver loop to stop.
    Stopped,
    /// The receiver stopped reporting; drop its connection and open it again.
    Reopen,
}

/// A receiver connection ended because I/O or engine ingress failed.
#[derive(Debug)]
#[non_exhaustive]
pub enum HidReceiverError {
    /// The device connection is no longer usable; the caller may reopen it.
    Io(io::Error),
    /// Events could no longer be sent to the engine.
    Ingress(IngressError),
}

impl fmt::Display for HidReceiverError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => write!(f, "HID receiver I/O failed: {error}"),
            Self::Ingress(error) => write!(f, "HID receiver ingress failed: {error}"),
        }
    }
}

impl std::error::Error for HidReceiverError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(error) => Some(error),
            Self::Ingress(error) => Some(error),
        }
    }
}

impl From<io::Error> for HidReceiverError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

impl From<IngressError> for HidReceiverError {
    fn from(error: IngressError) -> Self {
        Self::Ingress(error)
    }
}

/// Runs each opened SlimeNRF receiver with fresh negotiation and tracker state.
#[derive(Debug)]
pub struct HidReceiverLoop {
    legacy_ingress: IngressPort,
    v3_ingress: IngressPort,
    empty_read_limit: Option<u8>,
    legacy_negotiation_grace: Duration,
    #[cfg(test)]
    test_clock_ms: Option<std::sync::Arc<std::sync::atomic::AtomicU64>>,
}

impl HidReceiverLoop {
    /// Mints both HID ingress capabilities so negotiation determines the session origin.
    #[must_use]
    pub fn new(server: &RunningServer) -> Self {
        Self::from_ingress(server.mint_ingress(TransportOrigin::HidLegacy))
    }

    pub(super) fn from_ingress(legacy_ingress: IngressPort) -> Self {
        Self {
            v3_ingress: legacy_ingress.with_origin(TransportOrigin::HidV3),
            legacy_ingress,
            empty_read_limit: Some(REOPEN_EMPTY_READ_THRESHOLD),
            legacy_negotiation_grace: LEGACY_NEGOTIATION_GRACE,
            #[cfg(test)]
            test_clock_ms: None,
        }
    }

    /// Overrides the consecutive-empty-read limit (`None` disables stall reopening).
    #[must_use]
    pub const fn with_empty_read_limit(mut self, empty_read_limit: Option<u8>) -> Self {
        self.empty_read_limit = empty_read_limit;
        self
    }

    #[cfg(test)]
    const fn with_legacy_negotiation_grace(mut self, grace: Duration) -> Self {
        self.legacy_negotiation_grace = grace;
        self
    }

    #[cfg(test)]
    fn with_test_clock(mut self, clock_ms: std::sync::Arc<std::sync::atomic::AtomicU64>) -> Self {
        self.test_clock_ms = Some(clock_ms);
        self
    }

    fn now(&self) -> CaptureTime {
        #[cfg(test)]
        if let Some(clock_ms) = &self.test_clock_ms {
            let ms = clock_ms.load(std::sync::atomic::Ordering::Relaxed);
            return CaptureTime(MonoTime::from_elapsed(Duration::from_millis(ms)));
        }
        self.legacy_ingress.now()
    }

    /// Negotiates, reads until stopped or stalled, then drops the device and closes its session.
    ///
    /// A hardware owner can pass a freshly opened device to the same loop after
    /// [`HidReceiverExit::Reopen`] or a transport error. This timeout policy applies
    /// to receivers, not direct USB trackers which may legitimately go silent.
    ///
    /// # Errors
    ///
    /// Returns an error if device I/O fails or the engine closes ingress.
    pub fn run(
        &self,
        mut device: impl HidDeviceTransport,
        should_stop: impl FnMut() -> bool,
    ) -> Result<HidReceiverExit, HidReceiverError> {
        let mut session = None;
        let result = self.read_device(&mut device, should_stop, &mut session);
        drop(device);
        if let Some((decoder, ingress)) = &session {
            let closed = ingress.push_lifecycle(IngressEvent::SessionClosed {
                session: decoder.session(),
            });
            if result.is_ok() {
                closed?;
            }
        }
        result
    }

    fn decode_and_dispatch(
        decoder: &mut SlimeHidDecoder,
        ingress: &IngressPort,
        device: &impl HidDeviceTransport,
        report: &[u8],
        captured_at: CaptureTime,
    ) -> Result<(), IngressError> {
        let mut result = Ok(());
        let _ = decoder.decode_report_bytes(report, captured_at, |event| {
            if result.is_ok() {
                result = match event {
                    // `open_session` already submitted this before processing the report.
                    IngressEvent::SessionOpened { .. } => Ok(()),
                    IngressEvent::Sample { channel, sample } => {
                        match ingress.try_push_sample(channel, sample) {
                            Err(IngressError::QueueFull) => Ok(()),
                            other => other,
                        }
                    }
                    IngressEvent::DongleAttached {
                        session,
                        dongle,
                        meta,
                    } => ingress.push_lifecycle(IngressEvent::DongleAttached {
                        session,
                        dongle,
                        meta: with_usb_descriptors(device, meta),
                    }),
                    other => ingress.push_lifecycle(other),
                };
            }
        });
        result
    }

    #[allow(
        clippy::too_many_arguments,
        reason = "legacy confirmation updates the caller's live session and protocol clients in place"
    )]
    fn confirm_legacy<'a>(
        &'a self,
        device: &mut impl HidDeviceTransport,
        input_only: bool,
        now: MonoTime,
        negotiating: &mut NegotiatingState,
        session: &mut Option<DecoderSession<'a>>,
        events_client: &mut LegacyEventsClient,
        firmware: &mut Option<firmware::Client<'a>>,
    ) -> Result<(), HidReceiverError> {
        let ingress = &self.legacy_ingress;
        let id = ingress.open_session()?;
        *session = Some((
            SlimeHidDecoder::with_version(id, HidProtocolVersion::LegacyV2),
            ingress,
        ));
        if let Some(serial) = device.serial_number() {
            if !input_only && device.usb_ids() == Some((0x1209, 0x7690)) && !serial.is_empty() {
                *firmware = ingress.hid_firmware().register(serial);
            }
            ingress.push_lifecycle(IngressEvent::DongleAttached {
                session: id,
                dongle: DongleId(serial.into()),
                meta: with_usb_descriptors(
                    device,
                    DongleHardwareMeta {
                        protocol_version: Some(2),
                        ..Default::default()
                    },
                ),
            })?;
        }
        if !input_only {
            events_client.start_probe(device, now)?;
        }
        let Some((decoder, ingress)) = session.as_mut() else {
            return Ok(());
        };
        while let Some(buffered) = negotiating.buffered.pop_front() {
            let report = &buffered.bytes[..buffered.len];
            Self::decode_and_dispatch(decoder, ingress, device, report, buffered.captured_at)?;
            if let Some(ack) = decoder.take_events_ack() {
                events_client.on_ack(device, ack, buffered.captured_at.0)?;
            }
            if let Some(client) = firmware.as_mut() {
                client.poll(device, decoder, report, buffered.captured_at.0);
            }
        }
        events_client.tick(device, now)?;
        Ok(())
    }

    fn read_device<'a>(
        &'a self,
        device: &mut impl HidDeviceTransport,
        mut should_stop: impl FnMut() -> bool,
        session: &mut Option<DecoderSession<'a>>,
    ) -> Result<HidReceiverExit, HidReceiverError> {
        let open_time = self.now().0;
        let mut v3_client = V3ControlClient::new(open_time);
        // Older Zephyr receivers stream v2 reports but stall HID SET_REPORT.
        // Only that explicit rejection permits passive reads.
        let input_only =
            match v3_client.send_hello_dongle(device, true, open_time, HELLO_RETRY_INTERVAL) {
                Ok(()) => false,
                Err(error) if error.kind() == io::ErrorKind::Unsupported => true,
                Err(error) => return Err(error.into()),
            };
        let mut buf = [0; HID_REPORT_SIZE];
        let mut empty_reads: u8 = 0;
        let mut negotiating = NegotiatingState::default();
        let mut events_client = LegacyEventsClient::new();
        let mut firmware: Option<firmware::Client<'a>> = None;
        while !should_stop() {
            let len = match device.read_report(&mut buf, READ_TIMEOUT) {
                Ok(len) => len,
                Err(error)
                    if matches!(
                        error.kind(),
                        io::ErrorKind::TimedOut | io::ErrorKind::WouldBlock
                    ) =>
                {
                    0
                }
                Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
                Err(error) => return Err(error.into()),
            };
            if len == 0 {
                empty_reads = empty_reads.saturating_add(1);
                if self
                    .empty_read_limit
                    .is_some_and(|limit| empty_reads >= limit)
                {
                    return Ok(HidReceiverExit::Reopen);
                }
                let now = self.now().0;
                if session.is_none() {
                    if negotiating
                        .legacy_deadline
                        .is_some_and(|deadline| now >= deadline)
                    {
                        self.confirm_legacy(
                            device,
                            input_only,
                            now,
                            &mut negotiating,
                            session,
                            &mut events_client,
                            &mut firmware,
                        )?;
                    } else if !input_only {
                        v3_client.tick_negotiating(device, now)?;
                    }
                } else if let Some((decoder, _)) = &*session {
                    if decoder.version() == HidProtocolVersion::V3 {
                        if !input_only {
                            v3_client.tick_v3(device, decoder, now)?;
                        }
                    } else {
                        events_client.tick(device, now)?;
                        if let Some(client) = &mut firmware {
                            client.poll(device, decoder, &[], now);
                        }
                    }
                }
                continue;
            }
            let captured_at = self.now();
            empty_reads = 0;
            let report = buf.get(..len).ok_or_else(|| {
                io::Error::new(
                    io::ErrorKind::InvalidData,
                    "HID report exceeds the transport buffer",
                )
            })?;

            if session.is_none() {
                if let Some(declared_version) = v3_basic_dongle_protocol_version(report) {
                    if declared_version >= 3 {
                        negotiating.buffered.clear();
                        let ingress = &self.v3_ingress;
                        let id = ingress.open_session()?;
                        *session = Some((
                            SlimeHidDecoder::with_version(id, HidProtocolVersion::V3),
                            ingress,
                        ));
                        if !input_only {
                            v3_client.send_trackers_list(device)?;
                            v3_client.schedule_keepalive(captured_at.0);
                        }
                    } else if declared_version == 2 {
                        self.confirm_legacy(
                            device,
                            input_only,
                            captured_at.0,
                            &mut negotiating,
                            session,
                            &mut events_client,
                            &mut firmware,
                        )?;
                        continue;
                    } else {
                        if !input_only {
                            v3_client.tick_negotiating(device, captured_at.0)?;
                        }
                        continue;
                    }
                } else if is_v3_non_basic_report(report) {
                    // Unambiguous v3 traffic (e.g. RSSI padding or TrackerList) before Basic
                    // supersedes any prior transitional Legacy grace timer and keeps negotiating.
                    negotiating.legacy_deadline = None;
                    negotiating.buffered.clear();
                    if !input_only {
                        v3_client.tick_negotiating(device, captured_at.0)?;
                    }
                    continue;
                } else if report.len().is_multiple_of(LEGACY_PACKET_SIZE) {
                    negotiating.push_legacy(report, captured_at);
                    let deadline = *negotiating.legacy_deadline.get_or_insert_with(|| {
                        if input_only {
                            captured_at.0
                        } else {
                            MonoTime::from_elapsed(
                                captured_at.0.as_duration() + self.legacy_negotiation_grace,
                            )
                        }
                    });
                    if captured_at.0 >= deadline {
                        self.confirm_legacy(
                            device,
                            input_only,
                            captured_at.0,
                            &mut negotiating,
                            session,
                            &mut events_client,
                            &mut firmware,
                        )?;
                    } else if !input_only {
                        v3_client.tick_negotiating(device, captured_at.0)?;
                    }
                    continue;
                } else {
                    if !input_only {
                        v3_client.tick_negotiating(device, captured_at.0)?;
                    }
                    continue;
                }
            } else if session
                .as_ref()
                .is_some_and(|(decoder, _)| decoder.version() == HidProtocolVersion::LegacyV2)
                && let Some(declared_version) = v3_basic_dongle_protocol_version(report)
                && declared_version >= 3
            {
                // A late Basic 205 response after the grace timer elapsed upgrades cleanly to V3.
                events_client.unsubscribe_best_effort(device);
                firmware = None;
                if let Some((old_decoder, old_ingress)) = session.take() {
                    old_ingress.push_lifecycle(IngressEvent::SessionClosed {
                        session: old_decoder.session(),
                    })?;
                }
                let ingress = &self.v3_ingress;
                let id = ingress.open_session()?;
                *session = Some((
                    SlimeHidDecoder::with_version(id, HidProtocolVersion::V3),
                    ingress,
                ));
                if !input_only {
                    v3_client.send_trackers_list(device)?;
                    v3_client.schedule_keepalive(captured_at.0);
                }
            }

            let Some((decoder, ingress)) = session else {
                continue;
            };
            Self::decode_and_dispatch(decoder, ingress, device, report, captured_at)?;
            if decoder.version() == HidProtocolVersion::V3 {
                if !input_only {
                    v3_client.tick_v3(device, decoder, captured_at.0)?;
                }
            } else {
                if let Some(ack) = decoder.take_events_ack() {
                    events_client.on_ack(device, ack, captured_at.0)?;
                }
                events_client.tick(device, captured_at.0)?;
                if let Some(client) = &mut firmware {
                    client.poll(device, decoder, report, captured_at.0);
                }
            }
        }
        events_client.unsubscribe_best_effort(device);
        Ok(HidReceiverExit::Stopped)
    }
}

fn send_command(device: &mut impl HidDeviceTransport, command: Command) -> io::Result<()> {
    let report = command.encode();
    if device.write_report(&report)? != report.len() {
        return Err(io::Error::new(
            io::ErrorKind::WriteZero,
            "incomplete HID output report",
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use std::thread;
    use std::time::Instant;

    use dangofbt_domain::{HardwareTrackerId, TrackerIdentity, TrackerStatus};

    use crate::HostOptions;

    fn assert_hello_dongle(frame: &[u8], seq: u8, send_all: bool) {
        assert_eq!(frame.len(), HID_REPORT_SIZE);
        assert_eq!(&frame[..5], &[seq, 204, 3, 1, u8::from(send_all)]);
        assert!(frame[13..].iter().all(|&byte| byte == 0));
    }

    struct MockDevice<'a, F> {
        writes: &'a mut Vec<Vec<u8>>,
        read: F,
    }

    impl<F> HidDeviceTransport for MockDevice<'_, F>
    where
        F: FnMut(&mut [u8; HID_REPORT_SIZE]) -> io::Result<usize>,
    {
        fn read_report(
            &mut self,
            buf: &mut [u8; HID_REPORT_SIZE],
            timeout: Duration,
        ) -> io::Result<usize> {
            assert_eq!(timeout, Duration::from_millis(100));
            (self.read)(buf)
        }

        fn write_report(&mut self, buf: &[u8]) -> io::Result<usize> {
            self.writes.push(buf.to_vec());
            Ok(buf.len())
        }

        fn usb_ids(&self) -> Option<(u16, u16)> {
            Some((0x1209, 0x7690))
        }

        fn serial_number(&self) -> Option<&str> {
            Some("test-receiver")
        }

        fn product_string(&self) -> Option<&str> {
            Some("USB Receiver")
        }
        fn manufacturer_string(&self) -> Option<&str> {
            Some("USB Vendor")
        }
    }

    struct TempDir(PathBuf);

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn test_server(name: &str) -> (TempDir, RunningServer) {
        let dir = TempDir(
            std::env::temp_dir().join(format!("dangofbt-hid-{}-{name}", std::process::id())),
        );
        let server = RunningServer::start(HostOptions {
            config_dir: dir.0.clone(),
            udp_tracker_port: 0,
            solarxr_ws_port: None,
            solarxr_ws_compat_port: None,
            enable_desktop_ipc: false,
            enable_hid: false,
            auto_allow_unknown_udp: false,
            enable_oscquery: false,
            bindings_provider_auto_start: true,
            bind_loopback_only: true,
        })
        .unwrap();
        (dir, server)
    }

    #[test]
    fn sends_hello_and_reopens_after_thirty_consecutive_empty_reads() {
        let (_dir, server) = test_server("reopen");
        let runtime = HidReceiverLoop::new(&server).with_legacy_negotiation_grace(Duration::ZERO);
        let mut writes = Vec::new();
        let mut reads = 0;
        let device = MockDevice {
            writes: &mut writes,
            read: |buf: &mut [u8; HID_REPORT_SIZE]| {
                reads += 1;
                // A nonempty report between two quiet periods resets the counter.
                if reads == 30 {
                    buf[..16].fill(254);
                    Ok(16)
                } else if reads % 2 == 0 {
                    Err(io::ErrorKind::TimedOut.into())
                } else {
                    Ok(0)
                }
            },
        };
        assert_eq!(
            runtime.run(device, || false).unwrap(),
            HidReceiverExit::Reopen
        );
        assert_eq!(reads, 60);
        assert_eq!(writes.len(), 2);
        assert_hello_dongle(&writes[0], 0, true);
        assert_eq!(&writes[1], &Command::query_tracker_events(1).encode());
    }

    #[test]
    fn direct_tracker_allows_silent_reads_without_reopening() {
        let (_dir, server) = test_server("direct-silent");
        let runtime = HidReceiverLoop::new(&server).with_empty_read_limit(None);
        let mut writes = Vec::new();
        let reads = std::cell::Cell::new(0_usize);
        let device = MockDevice {
            writes: &mut writes,
            read: |_buf: &mut [u8; HID_REPORT_SIZE]| {
                let next = reads.get() + 1;
                reads.set(next);
                if next.is_multiple_of(2) {
                    Err(io::ErrorKind::TimedOut.into())
                } else {
                    Ok(0)
                }
            },
        };
        assert_eq!(
            runtime.run(device, || reads.get() >= 300).unwrap(),
            HidReceiverExit::Stopped
        );
        assert_eq!(reads.get(), 300);
    }

    #[test]
    fn firmware_queries_share_the_legacy_stream_and_close_with_it() {
        const SERIAL: &str = "test-receiver";
        const TRACKER: Option<(u8, [u8; 6])> = Some((3, [6, 5, 4, 3, 2, 1]));
        let (_dir, server) = test_server("firmware");
        let engine = server.handle();
        let runtime = HidReceiverLoop::new(&server).with_legacy_negotiation_grace(Duration::ZERO);
        let mut writes = Vec::new();
        let mut tracker = None;
        let mut receiver = None;
        let step = std::cell::Cell::new(0);
        let device = MockDevice {
            writes: &mut writes,
            read: |buf: &mut [u8; HID_REPORT_SIZE]| {
                buf.fill(0);
                step.set(step.get() + 1);
                match step.get() {
                    1 => {
                        buf[..8].copy_from_slice(&[255, 3, 1, 2, 3, 4, 5, 6]);
                        buf[16..18].copy_from_slice(&[3, 3]);
                        Ok(32)
                    }
                    2 => {
                        assert!(engine.supports_hid_firmware(SERIAL));
                        assert!(engine.query_hid_firmware("other", None).is_none());
                        tracker = engine.query_hid_firmware(SERIAL, TRACKER);
                        assert!(engine.query_hid_firmware(SERIAL, TRACKER).is_none());
                        receiver = engine.query_hid_firmware(SERIAL, None);
                        Ok(0)
                    }
                    3 => {
                        buf[..16].copy_from_slice(&[
                            0xf1, 3, 0, 1, 4, 9, 8, 0x5d, 0xbf, 0x7d, 0x45, 0x23, 5, 0, 1, 1,
                        ]);
                        buf[16..32].copy_from_slice(b"\xf1\x03\x01xiao_ble/nrf5");
                        buf[32..39].copy_from_slice(b"\xf1\x03\x022840");
                        buf[48..50].copy_from_slice(&[1, 3]);
                        buf[56..58].copy_from_slice(&[255, 127]);
                        Ok(64)
                    }
                    4 => {
                        buf[..3].copy_from_slice(&[0xf1, 3, 3]);
                        buf[16..19].copy_from_slice(&[0xf1, 3, 4]);
                        buf[29..31].copy_from_slice(&[0x27, 0x96]);
                        buf[32..39].copy_from_slice(&[0xf1, 3, 5, 0xb1, 0, 11, 1]);
                        Ok(48)
                    }
                    _ => unreachable!(),
                }
            },
        };
        runtime.run(device, || step.get() == 4).unwrap();
        let info = tracker.unwrap().try_recv().unwrap();
        assert_eq!(info.board_target, "xiao_ble/nrf52840");
        assert_eq!(info.bootloader_version, Some([0, 11, 1]));
        assert!(matches!(
            receiver.unwrap().try_recv(),
            Err(std::sync::mpsc::TryRecvError::Disconnected)
        ));
        assert!(!engine.supports_hid_firmware(SERIAL));
        assert_eq!(writes.len(), 4);
        assert_eq!(&writes[2][..2], &[0xf0, 3]);
        assert_eq!(&writes[3][..2], &[0xf0, 0xfe]);
    }

    #[test]
    fn firmware_queries_reject_changed_slots_and_active_ota() {
        let (_dir, server) = test_server("firmware-guard");
        let engine = server.handle();
        let runtime = HidReceiverLoop::new(&server).with_legacy_negotiation_grace(Duration::ZERO);
        let mut writes = Vec::new();
        let mut replies = Vec::new();
        let step = std::cell::Cell::new(0);
        let device = MockDevice {
            writes: &mut writes,
            read: |buf: &mut [u8; HID_REPORT_SIZE]| {
                let query = |tracker| engine.query_hid_firmware("test-receiver", tracker).unwrap();
                step.set(step.get() + 1);
                buf.fill(0);
                match step.get() {
                    1 => {
                        buf[..8].copy_from_slice(&[255, 3, 1, 2, 3, 4, 5, 6]);
                        buf[16..18].copy_from_slice(&[3, 3]);
                        Ok(32)
                    }
                    2 => {
                        replies.push(query(Some((3, [9; 6]))));
                        Ok(0)
                    }
                    3 => {
                        replies.push(query(Some((3, [6, 5, 4, 3, 2, 1]))));
                        Ok(0)
                    }
                    4 => {
                        buf[..8].copy_from_slice(&[255, 3, 2, 2, 3, 4, 5, 6]);
                        Ok(16)
                    }
                    5 => {
                        replies.push(query(None));
                        buf[..3].copy_from_slice(&[0xf4, 3, 2]);
                        Ok(16)
                    }
                    6 => {
                        for reply in &replies {
                            assert!(matches!(
                                reply.try_recv(),
                                Err(std::sync::mpsc::TryRecvError::Disconnected)
                            ));
                        }
                        Ok(0)
                    }
                    _ => unreachable!(),
                }
            },
        };
        runtime.run(device, || step.get() == 6).unwrap();
        assert_eq!(writes.len(), 3);
        assert_eq!(&writes[2][..2], &[0xf0, 3]);
    }

    #[test]
    fn input_only_receivers_stream_v2_without_probing_for_events() {
        struct InputOnly<'a> {
            reads: &'a std::cell::Cell<u8>,
            failure: io::ErrorKind,
            engine: &'a crate::EngineHandle,
        }

        impl HidDeviceTransport for InputOnly<'_> {
            fn read_report(
                &mut self,
                buf: &mut [u8; HID_REPORT_SIZE],
                _: Duration,
            ) -> io::Result<usize> {
                assert!(!self.engine.supports_hid_firmware("input-only"));
                buf.fill(254);
                buf[..8].copy_from_slice(&[255, 4, 1, 2, 3, 4, 5, 6]);
                self.reads.set(self.reads.get() + 1);
                Ok(buf.len())
            }

            fn write_report(&mut self, buf: &[u8]) -> io::Result<usize> {
                assert_hello_dongle(buf, 0, true);
                Err(self.failure.into())
            }

            fn usb_ids(&self) -> Option<(u16, u16)> {
                Some((0x1209, 0x7690))
            }

            fn serial_number(&self) -> Option<&str> {
                Some("input-only")
            }
        }

        let (_dir, server) = test_server("input-only");
        let engine = server.handle();
        let runtime = HidReceiverLoop::new(&server);
        let reads = std::cell::Cell::new(0);
        let run = |failure| {
            runtime.run(
                InputOnly {
                    reads: &reads,
                    failure,
                    engine: &engine,
                },
                || reads.get() == 2,
            )
        };
        assert!(matches!(
            run(io::ErrorKind::BrokenPipe),
            Err(HidReceiverError::Io(_))
        ));
        assert_eq!(reads.get(), 0);
        assert_eq!(
            run(io::ErrorKind::Unsupported).unwrap(),
            HidReceiverExit::Stopped
        );
        assert_eq!(reads.get(), 2);
    }

    #[test]
    fn decodes_legacy_and_v3_reports_and_closes_each_ingress_session() {
        let (_dir, server) = test_server("reports");
        let runtime = HidReceiverLoop::new(&server).with_legacy_negotiation_grace(Duration::ZERO);
        let mut legacy = [254; HID_REPORT_SIZE];
        legacy[..8].copy_from_slice(&[255, 4, 1, 2, 3, 4, 5, 6]);
        legacy[16..32].copy_from_slice(&[0, 4, 88, 100, 0, 1, 2, 0, 1, 0, 0, 0, 1, 2, 3, 39]);
        legacy[32..48].copy_from_slice(&[1, 4, 0, 0, 0, 0, 0, 0, 255, 127, 0, 0, 0, 0, 0, 0]);
        let v3 = [
            0, 205, 1, 12, 1, 2, 3, 4, 5, 6, 7, 8, 0, 0, 4, 5, // dongle info
            9, 208, 3, 9, 8, 7, 6, 5, 4, 3, 2, 1, 2, // tracker registration
            10, 9, 3, 0, 0, 0, 0, 0, 0, 255, 127, // tracker rotation
            0, 205, 2, 5, b'R', b'e', b'l', b'a', b'y', // dongle model update
            11, 8, 3, 36, // RSSI
        ];
        let details = [
            12, 15, 3, 9, 8, 7, 6, 5, 4, 3, 2, 3, 24, 9, 0, 0, 0x7b, 0x0d, 1, 3, 4,
            1, // DeviceInfo (22B)
            13, 17, 3, 0, 16, 0, 0, 0, 0, 0, 0, // SensorInfo (11B)
        ];
        let legacy_reports = [&legacy[..]];
        let v3_reports = [&v3[..], &details[..]];
        for (reports, second_write) in [
            (
                &legacy_reports[..],
                Command::query_tracker_events(1).encode(),
            ),
            (
                &v3_reports[..],
                Command::SendTrackersList { seq: 1 }.encode(),
            ),
        ] {
            let next = std::cell::Cell::new(0);
            let mut writes = Vec::new();
            let device = MockDevice {
                writes: &mut writes,
                read: |buf: &mut [u8; HID_REPORT_SIZE]| {
                    if next.get() != 0 && reports[0][1] == 205 {
                        assert!(!server.handle().supports_hid_firmware("test-receiver"));
                    }
                    let report = reports[next.get()];
                    next.set(next.get() + 1);
                    buf[..report.len()].copy_from_slice(report);
                    Ok(report.len())
                },
            };
            assert_eq!(
                runtime.run(device, || next.get() == reports.len()).unwrap(),
                HidReceiverExit::Stopped
            );
            assert_eq!(writes.len(), 2);
            assert_hello_dongle(&writes[0], 0, true);
            assert_eq!(&writes[1], &second_write);
        }

        let engine = server.handle();
        let deadline = Instant::now() + Duration::from_secs(2);
        loop {
            let overview = engine.overview_snapshot();
            let expected = [
                (
                    TrackerIdentity::Persistent(HardwareTrackerId::HidRadio {
                        wireless_addr: [6, 5, 4, 3, 2, 1],
                    }),
                    -39,
                ),
                (
                    TrackerIdentity::Persistent(HardwareTrackerId::HidRadioV3 {
                        hardware_id: [2, 3, 4, 5, 6, 7, 8, 9],
                    }),
                    -36,
                ),
            ];
            if expected.into_iter().all(|(id, rssi)| {
                overview.trackers.iter().any(|tracker| {
                    tracker.identity == id
                        && tracker.rssi_dbm == Some(rssi)
                        && tracker.status == TrackerStatus::Disconnected
                })
            }) {
                let legacy = overview
                    .dongles
                    .iter()
                    .find(|row| &*row.id.0 == "test-receiver")
                    .unwrap();
                assert_eq!(legacy.hardware.model.as_deref(), Some("USB Receiver"));
                assert_eq!(legacy.hardware.manufacturer.as_deref(), Some("USB Vendor"));
                let v3 = overview
                    .dongles
                    .iter()
                    .find(|row| &*row.id.0 == "0807060504030201")
                    .unwrap();
                assert_eq!(v3.hardware.model.as_deref(), Some("Relay"));
                assert_eq!(v3.hardware.manufacturer.as_deref(), Some("USB Vendor"));
                let tracker = overview
                    .trackers
                    .iter()
                    .find(|row| row.dongle_id.as_ref() == Some(&v3.id))
                    .unwrap();
                let meta = tracker.hardware.as_ref().unwrap();
                assert_eq!((meta.board_type, meta.mcu_type, meta.imu_type), (24, 9, 16));
                assert_eq!(&*meta.firmware, "1.3.4");
                assert_eq!(meta.firmware_date.as_deref(), Some("2026-11-27"));
                assert_eq!(meta.protocol_version, Some(3));
                break;
            }
            assert!(
                Instant::now() < deadline,
                "unexpected HID tracker overview: {overview:?}"
            );
            thread::sleep(Duration::from_millis(2));
        }
    }

    #[test]
    fn legacy_receiver_probes_subscribes_and_unsubscribes_cleanly() {
        use dangofbt_protocol::hid::{
            RCV_HID_OP_TRACKER_EVENTS, RCV_HID_TYPE_CMD_ACK, TRACKER_EVENT_VERSION,
        };

        let (_dir, server) = test_server("events-sub");
        let runtime = HidReceiverLoop::new(&server).with_legacy_negotiation_grace(Duration::ZERO);

        let mut keepalive = [254u8; HID_REPORT_SIZE];
        keepalive[..8].copy_from_slice(&[255, 0, 1, 2, 3, 4, 5, 6]);

        let make_ack = |seq: u8, active: bool| {
            let mut report = [254u8; HID_REPORT_SIZE];
            let lease = 15_000u16.to_le_bytes();
            report[..16].copy_from_slice(&[
                RCV_HID_TYPE_CMD_ACK,
                seq,
                RCV_HID_OP_TRACKER_EVENTS,
                TRACKER_EVENT_STATUS_OK,
                TRACKER_EVENT_VERSION,
                0x3f,
                3,
                10,
                0xd0,
                0x07,
                0x10,
                0x27,
                lease[0],
                lease[1],
                255,
                u8::from(active) | (TRACKER_EVENT_MASK_ALL << 1),
            ]);
            report
        };

        let probe_ack = make_ack(1, false);
        let sub_ack = make_ack(2, true);
        let reports = [&keepalive[..], &probe_ack[..], &sub_ack[..]];
        let next = std::cell::Cell::new(0);
        let mut writes = Vec::new();
        let device = MockDevice {
            writes: &mut writes,
            read: |buf: &mut [u8; HID_REPORT_SIZE]| {
                let report = reports[next.get()];
                next.set(next.get() + 1);
                buf[..report.len()].copy_from_slice(report);
                Ok(report.len())
            },
        };
        assert_eq!(
            runtime.run(device, || next.get() == reports.len()).unwrap(),
            HidReceiverExit::Stopped
        );
        assert_eq!(writes.len(), 4);
        assert_hello_dongle(&writes[0], 0, true);
        assert_eq!(&writes[1], &Command::query_tracker_events(1).encode());
        assert_eq!(
            &writes[2],
            &Command::subscribe_tracker_events(2, TRACKER_EVENT_MASK_ALL).encode()
        );
        assert_eq!(&writes[3], &Command::unsubscribe_tracker_events(3).encode());
    }

    #[test]
    fn legacy_events_client_renews_and_handles_stock_timeout() {
        let mut writes = Vec::new();
        let mut device = MockDevice {
            writes: &mut writes,
            read: |_: &mut [u8; HID_REPORT_SIZE]| Ok(0),
        };
        let t0 = MonoTime::from_elapsed(Duration::from_secs(1));
        let mut client = LegacyEventsClient::new();
        client.start_probe(&mut device, t0).unwrap();
        assert_eq!(device.writes.len(), 1);

        // Stock receiver never ACKs -> after 1.5s it transitions to Unsupported and stops sending.
        client
            .tick(
                &mut device,
                MonoTime::from_elapsed(Duration::from_millis(2_600)),
            )
            .unwrap();
        assert_eq!(client.state, LegacyEventsState::Unsupported);
        assert_eq!(device.writes.len(), 1);

        // Fork receiver ACKs -> subscribes -> renews after lease/3 (5s) -> re-subscribes after ENOENT.
        let mut client = LegacyEventsClient::new();
        device.writes.clear();
        client.start_probe(&mut device, t0).unwrap();
        client
            .on_ack(
                &mut device,
                TrackerEventsAck {
                    seq: 1,
                    status: TRACKER_EVENT_STATUS_OK,
                    version: 1,
                    capabilities: 0x3f,
                    lease_ms: 15_000,
                    filter: 255,
                    active: false,
                    kind_mask: 0,
                },
                MonoTime::from_elapsed(Duration::from_millis(1_100)),
            )
            .unwrap();
        assert_eq!(
            device.writes[1],
            Command::subscribe_tracker_events(2, TRACKER_EVENT_MASK_ALL).encode()
        );
        client
            .on_ack(
                &mut device,
                TrackerEventsAck {
                    seq: 2,
                    status: TRACKER_EVENT_STATUS_OK,
                    version: 1,
                    capabilities: 0x3f,
                    lease_ms: 15_000,
                    filter: 255,
                    active: true,
                    kind_mask: TRACKER_EVENT_MASK_ALL,
                },
                MonoTime::from_elapsed(Duration::from_millis(1_200)),
            )
            .unwrap();
        client
            .tick(
                &mut device,
                MonoTime::from_elapsed(Duration::from_millis(6_200)),
            )
            .unwrap();
        assert_eq!(
            device.writes[2],
            Command::renew_tracker_events(3, TRACKER_EVENT_MASK_ALL).encode()
        );
        // ENOENT triggers re-subscribe after backoff.
        client
            .on_ack(
                &mut device,
                TrackerEventsAck {
                    seq: 3,
                    status: TRACKER_EVENT_STATUS_ENOENT,
                    version: 1,
                    capabilities: 0x3f,
                    lease_ms: 15_000,
                    filter: 255,
                    active: false,
                    kind_mask: 0,
                },
                MonoTime::from_elapsed(Duration::from_millis(6_300)),
            )
            .unwrap();
        client
            .tick(
                &mut device,
                MonoTime::from_elapsed(Duration::from_millis(8_300)),
            )
            .unwrap();
        assert_eq!(
            device.writes[3],
            Command::subscribe_tracker_events(4, TRACKER_EVENT_MASK_ALL).encode()
        );
    }

    #[test]
    fn negotiation_retries_hello_accepts_v3_during_grace_and_drives_keepalive_and_hello_tracker() {
        use std::sync::Arc;
        use std::sync::atomic::{AtomicU64, Ordering};

        let (_dir, server) = test_server("v3-negotiate");
        let clock = Arc::new(AtomicU64::new(1_000));
        let runtime = HidReceiverLoop::new(&server).with_test_clock(Arc::clone(&clock));

        let mut writes = Vec::new();
        let step = std::cell::Cell::new(0usize);
        let device = MockDevice {
            writes: &mut writes,
            read: |buf: &mut [u8; HID_REPORT_SIZE]| {
                buf.fill(0);
                let s = step.get();
                step.set(s + 1);
                match s {
                    // t=1000: queued Legacy REGISTER from transitional dongle starts 1s grace window
                    0 => {
                        buf[..12].copy_from_slice(&[255, 1, 1, 2, 3, 4, 5, 6, 0xB1, 0, 11, 1]);
                        Ok(64)
                    }
                    // t=1500: 500ms passes -> retries HelloDongle(send_all=true) without locking Legacy
                    1 => {
                        clock.store(1_500, Ordering::Relaxed);
                        Ok(0)
                    }
                    // t=1600: dongle switches to v3 and sends standalone 64B Basic(13B, proto=3)
                    2 => {
                        clock.store(1_600, Ordering::Relaxed);
                        buf.fill(0xCC);
                        buf[..17].copy_from_slice(&[
                            0, 205, 1, 13, 1, 2, 3, 4, 5, 6, 7, 8, 1, 1, 2, 1, 3,
                        ]);
                        Ok(64)
                    }
                    // t=1700: TrackerList reports slot 2 connected (state=1) -> triggers HelloTracker(50)
                    3 => {
                        clock.store(1_700, Ordering::Relaxed);
                        buf[..13].copy_from_slice(&[0, 208, 2, 9, 8, 7, 6, 5, 4, 3, 2, 1, 1]);
                        Ok(13)
                    }
                    // t=2200: 500ms without DeviceInfo -> retries HelloTracker(50)
                    4 => {
                        clock.store(2_200, Ordering::Relaxed);
                        Ok(0)
                    }
                    // t=2300: DeviceInfo(sensor_count=1) arrives, SensorInfo dropped -> keeps retrying
                    5 => {
                        clock.store(2_300, Ordering::Relaxed);
                        buf[..22].copy_from_slice(&[
                            1, 15, 2, 9, 8, 7, 6, 5, 4, 3, 2, 3, 24, 9, 1, 0, 0, 0, 1, 0, 0, 1,
                        ]);
                        Ok(22)
                    }
                    // t=2700: 500ms since last HelloTracker -> retries HelloTracker until SensorInfo
                    6 => {
                        clock.store(2_700, Ordering::Relaxed);
                        Ok(0)
                    }
                    // t=2800: SensorInfo arrives for slot 2 -> stops HelloTracker retries
                    7 => {
                        clock.store(2_800, Ordering::Relaxed);
                        buf[..11].copy_from_slice(&[2, 17, 2, 0, 16, 2, 1, 0, 100, 0, 0]);
                        Ok(11)
                    }
                    // t=11_600: 10s since V3 confirmation -> sends keepalive HelloDongle(send_all=false)
                    8 => {
                        clock.store(11_600, Ordering::Relaxed);
                        Ok(0)
                    }
                    _ => Ok(0),
                }
            },
        };

        assert_eq!(
            runtime.run(device, || step.get() >= 9).unwrap(),
            HidReceiverExit::Stopped
        );
        // Never registered Legacy firmware route.
        assert!(!server.handle().supports_hid_firmware("test-receiver"));
        assert_eq!(writes.len(), 7, "unexpected writes: {writes:?}");
        assert_hello_dongle(&writes[0], 0, true); // open
        assert_hello_dongle(&writes[1], 1, true); // 500ms retry
        assert_eq!(&writes[2][..2], &[2, 207]); // SendTrackersList on V3 confirm
        assert_eq!(&writes[3][..6], &[3, 50, 2, 3, 1, 0x80]); // initial HelloTracker
        assert_eq!(&writes[4][..6], &[4, 50, 2, 3, 1, 0x80]); // 500ms HelloTracker retry
        assert_eq!(&writes[5][..6], &[5, 50, 2, 3, 1, 0x80]); // retry after DeviceInfo without SensorInfo
        assert_hello_dongle(&writes[6], 6, false); // 10s keepalive (send_all=false)
    }

    #[test]
    fn negotiation_does_not_misclassify_sustained_v3_rssi_padding_as_legacy() {
        use std::sync::Arc;
        use std::sync::atomic::{AtomicU64, Ordering};

        let (_dir, server) = test_server("v3-rssi-padding");
        let clock = Arc::new(AtomicU64::new(1_000));
        let runtime = HidReceiverLoop::new(&server).with_test_clock(Arc::clone(&clock));

        let mut writes = Vec::new();
        let step = std::cell::Cell::new(0usize);
        let device = MockDevice {
            writes: &mut writes,
            read: |buf: &mut [u8; HID_REPORT_SIZE]| {
                let s = step.get();
                step.set(s + 1);
                match s {
                    // t=1000: queued Legacy REGISTER starts 1s grace window (deadline t=2000).
                    0 => {
                        buf.fill(0);
                        buf[..8].copy_from_slice(&[255, 1, 1, 2, 3, 4, 5, 6]);
                        Ok(64)
                    }
                    // t=1600: dongle switches to V3 and sends 64B RSSI padding -> cancels Legacy grace timer.
                    1 => {
                        clock.store(1_600, Ordering::Relaxed);
                        for (i, chunk) in buf.as_chunks_mut::<4>().0.iter_mut().enumerate() {
                            *chunk = [0, 8, i as u8, 42];
                        }
                        Ok(64)
                    }
                    // t=2200: past the original t=2000 deadline, an empty read must NOT lock Legacy
                    // and must keep retrying HelloDongle.
                    2 => {
                        clock.store(2_200, Ordering::Relaxed);
                        Ok(0)
                    }
                    // t=2500: Basic 205 finally arrives -> locks V3 without ever probing Legacy.
                    3 => {
                        clock.store(2_500, Ordering::Relaxed);
                        buf.fill(0xAA);
                        buf[..17].copy_from_slice(&[
                            0, 205, 1, 13, 1, 2, 3, 4, 5, 6, 7, 8, 1, 1, 2, 1, 3,
                        ]);
                        Ok(64)
                    }
                    _ => Ok(0),
                }
            },
        };

        assert_eq!(
            runtime.run(device, || step.get() >= 4).unwrap(),
            HidReceiverExit::Stopped
        );
        assert!(!server.handle().supports_hid_firmware("test-receiver"));
        // Never sent Legacy TRACKER_EVENTS (0xFE) probe; kept retrying HelloDongle then sent SendTrackersList.
        assert!(!writes.iter().any(|w| w[0] == 254));
        assert!(writes.iter().filter(|w| w[1] == 204 && w[4] == 1).count() >= 3);
        assert!(writes.iter().any(|w| w[1] == 207));
    }

    #[test]
    fn late_v3_basic_upgrades_out_of_legacy_fallback_cleanly() {
        use std::sync::Arc;
        use std::sync::atomic::{AtomicU64, Ordering};

        let (_dir, server) = test_server("late-basic-upgrade");
        let clock = Arc::new(AtomicU64::new(1_000));
        let runtime = HidReceiverLoop::new(&server).with_test_clock(Arc::clone(&clock));

        let mut writes = Vec::new();
        let step = std::cell::Cell::new(0usize);
        let device = MockDevice {
            writes: &mut writes,
            read: |buf: &mut [u8; HID_REPORT_SIZE]| {
                buf.fill(0);
                let s = step.get();
                step.set(s + 1);
                match s {
                    0 => {
                        buf[..8].copy_from_slice(&[255, 1, 1, 2, 3, 4, 5, 6]);
                        Ok(64)
                    }
                    // Grace expires -> confirms Legacy and registers firmware route.
                    1 => {
                        clock.store(2_100, Ordering::Relaxed);
                        Ok(0)
                    }
                    // Late Basic 205 arrives after Legacy fallback -> upgrades to V3 and drops Legacy firmware route.
                    2 => {
                        assert!(server.handle().supports_hid_firmware("test-receiver"));
                        clock.store(2_200, Ordering::Relaxed);
                        buf.fill(0xAA);
                        buf[..17].copy_from_slice(&[
                            0, 205, 1, 13, 1, 2, 3, 4, 5, 6, 7, 8, 1, 1, 2, 1, 3,
                        ]);
                        Ok(64)
                    }
                    3 => {
                        assert!(!server.handle().supports_hid_firmware("test-receiver"));
                        Ok(0)
                    }
                    _ => Ok(0),
                }
            },
        };

        assert_eq!(
            runtime.run(device, || step.get() >= 4).unwrap(),
            HidReceiverExit::Stopped
        );
        assert!(writes.iter().any(|w| w[1] == 207));
    }

    #[test]
    fn negotiation_falls_back_to_legacy_after_grace_and_replays_buffered_reports() {
        use std::sync::Arc;
        use std::sync::atomic::{AtomicU64, Ordering};

        let (_dir, server) = test_server("legacy-grace");
        let clock = Arc::new(AtomicU64::new(1_000));
        let runtime = HidReceiverLoop::new(&server).with_test_clock(Arc::clone(&clock));

        let mut writes = Vec::new();
        let step = std::cell::Cell::new(0usize);
        let device = MockDevice {
            writes: &mut writes,
            read: |buf: &mut [u8; HID_REPORT_SIZE]| {
                buf.fill(0);
                let s = step.get();
                step.set(s + 1);
                match s {
                    // t=1000: Legacy REGISTER (with 0xB1 UF2 version) + LegacyInfo + Rotation
                    0 => {
                        buf[..12].copy_from_slice(&[255, 4, 1, 2, 3, 4, 5, 6, 0xB1, 0, 11, 1]);
                        buf[16..32].copy_from_slice(&[
                            0, 4, 88, 100, 0, 24, 9, 0, 16, 0, 0, 0, 1, 2, 3, 39,
                        ]);
                        buf[32..48]
                            .copy_from_slice(&[1, 4, 0, 0, 0, 0, 0, 0, 255, 127, 0, 0, 0, 0, 0, 0]);
                        Ok(64)
                    }
                    // t=1500: still in grace window -> retries HelloDongle, not Legacy yet
                    1 => {
                        clock.store(1_500, Ordering::Relaxed);
                        assert!(!server.handle().supports_hid_firmware("test-receiver"));
                        Ok(0)
                    }
                    // t=2000: 1s grace expires on empty read -> confirms Legacy & replays buffered report
                    2 => {
                        clock.store(2_000, Ordering::Relaxed);
                        Ok(0)
                    }
                    3 => {
                        assert!(server.handle().supports_hid_firmware("test-receiver"));
                        Ok(0)
                    }
                    _ => Ok(0),
                }
            },
        };

        assert_eq!(
            runtime.run(device, || step.get() >= 4).unwrap(),
            HidReceiverExit::Stopped
        );
        assert_eq!(writes.len(), 3);
        assert_hello_dongle(&writes[0], 0, true);
        assert_hello_dongle(&writes[1], 1, true);
        assert_eq!(&writes[2], &Command::query_tracker_events(1).encode());

        let engine = server.handle();
        let deadline = Instant::now() + Duration::from_secs(2);
        let expected_id = TrackerIdentity::Persistent(HardwareTrackerId::HidRadio {
            wireless_addr: [6, 5, 4, 3, 2, 1],
        });
        loop {
            let overview = engine.overview_snapshot();
            if let Some(tracker) = overview.trackers.iter().find(|t| t.identity == expected_id) {
                assert_eq!(
                    tracker.hardware.as_ref().and_then(|h| h.bootloader_version),
                    Some([0, 11, 1])
                );
                break;
            }
            assert!(
                Instant::now() < deadline,
                "buffered legacy tracker was not replayed: {overview:?}"
            );
            thread::sleep(Duration::from_millis(2));
        }
    }
}
