//! Per-connection SlimeNRF HID receiver negotiation, polling, and engine ingress.

#[cfg(all(feature = "legacy", feature = "v3"))]
use std::collections::VecDeque;
use std::fmt;
use std::io;
#[cfg(feature = "legacy-ext")]
use std::sync::Arc;
use std::time::Duration;
#[cfg(feature = "v3")]
use std::time::{SystemTime, UNIX_EPOCH};

use crate::DongleLease;
#[cfg(feature = "legacy")]
use dangofbt_domain::DongleId;
use dangofbt_domain::{CaptureTime, DongleHardwareMeta, IngressEvent, MonoTime, TransportOrigin};
use dangofbt_host_core::{HidTapDevice, IngressError, IngressPort};
pub use dangofbt_protocol::hid::ReportTiming;
#[cfg(all(feature = "legacy", feature = "v3"))]
use dangofbt_protocol::hid::is_v3_non_basic_report;
#[cfg(feature = "v3")]
use dangofbt_protocol::hid::v3_basic_dongle_protocol_version;
use dangofbt_protocol::hid::{Command, HID_REPORT_SIZE, HidProtocolVersion, SlimeHidDecoder};
#[cfg(feature = "legacy-ext")]
use dangofbt_protocol::hid::{
    TRACKER_EVENT_MASK_ALL, TRACKER_EVENT_STATUS_ENOENT, TRACKER_EVENT_STATUS_OK, TrackerEventsAck,
};

#[cfg(feature = "legacy-ext")]
mod firmware;
mod tap;
#[cfg(feature = "legacy-ext")]
pub use firmware::FirmwareRoutes;
pub use tap::{
    ByteMatch, HidTap, ReportFilter, TapError, TapOwner, TapSubscription, TapWrite, TapWriteStatus,
};

/// Number of consecutive empty reads before the receiver must be reopened.
pub const REOPEN_EMPTY_READ_THRESHOLD: u8 = 30;
const READ_TIMEOUT: Duration = Duration::from_millis(100);
#[cfg(feature = "v3")]
const HELLO_RETRY_INTERVAL: Duration = Duration::from_millis(500);
#[cfg(all(feature = "legacy", feature = "v3"))]
const LEGACY_NEGOTIATION_GRACE: Duration = Duration::from_secs(1);
#[cfg(feature = "v3")]
const V3_HELLO_KEEPALIVE_INTERVAL: Duration = Duration::from_secs(10);
#[cfg(feature = "v3")]
const HELLO_TRACKER_RETRY_INTERVAL: Duration = Duration::from_millis(500);
#[cfg(all(feature = "legacy", feature = "v3"))]
const MAX_BUFFERED_LEGACY_REPORTS: usize = 256;
#[cfg(all(feature = "legacy", feature = "v3"))]
const LEGACY_PACKET_SIZE: usize = 16;
#[cfg(feature = "legacy-ext")]
const TRACKER_EVENTS_PROBE_TIMEOUT: Duration = Duration::from_millis(1500);
#[cfg(feature = "legacy-ext")]
const TRACKER_EVENTS_DEFAULT_LEASE_MS: u16 = 15_000;
#[cfg(feature = "legacy-ext")]
const TRACKER_EVENTS_RESUBSCRIBE_BACKOFF: Duration = Duration::from_secs(2);

type DecoderSession<'a> = (SlimeHidDecoder, &'a IngressPort);

/// Server source providing HID ingress and optional legacy firmware query routing.
pub trait HidServerSource {
    /// Mints an ingress port for SlimeNRF HID sessions.
    fn hid_ingress(&self) -> IngressPort;

    /// Returns the shared raw HID forwarding registry, if installed.
    fn hid_tap(&self) -> HidTap {
        HidTap::default()
    }

    /// Returns the shared firmware query route table for legacy receivers, if installed.
    #[cfg(feature = "legacy-ext")]
    fn hid_firmware_routes(&self) -> Option<Arc<FirmwareRoutes>> {
        None
    }
}

#[cfg(feature = "v3")]
fn system_unix_time_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .ok()
        .and_then(|d| u64::try_from(d.as_millis()).ok())
        .unwrap_or(0)
}

#[cfg(feature = "v3")]
#[derive(Debug)]
struct V3ControlClient {
    next_seq: u8,
    next_hello_at: MonoTime,
    hello_tracker_next: [Option<MonoTime>; 256],
}

#[cfg(feature = "v3")]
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

#[cfg(all(feature = "legacy", feature = "v3"))]
struct BufferedReport {
    bytes: [u8; HID_REPORT_SIZE],
    len: usize,
    timing: ReportTiming,
}

#[cfg(all(feature = "legacy", feature = "v3"))]
#[derive(Default)]
struct NegotiatingState {
    legacy_deadline: Option<MonoTime>,
    buffered: VecDeque<BufferedReport>,
}

#[cfg(all(feature = "legacy", feature = "v3"))]
impl NegotiatingState {
    fn push_legacy(&mut self, report: &[u8], timing: ReportTiming) {
        if self.buffered.len() >= MAX_BUFFERED_LEGACY_REPORTS {
            self.buffered.pop_front();
        }
        let mut bytes = [0u8; HID_REPORT_SIZE];
        bytes[..report.len()].copy_from_slice(report);
        self.buffered.push_back(BufferedReport {
            bytes,
            len: report.len(),
            timing,
        });
    }
}

#[cfg(feature = "legacy-ext")]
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

#[cfg(feature = "legacy-ext")]
#[derive(Debug)]
struct LegacyEventsClient {
    state: LegacyEventsState,
    next_seq: u8,
}

#[cfg(feature = "legacy-ext")]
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

    /// Timestamp a local read immediately. Network adapters supply the socket
    /// arrival and synchronized pose clock captured before queuing instead.
    fn read_report_timed(
        &mut self,
        buf: &mut [u8; HID_REPORT_SIZE],
        timeout: Duration,
        now: &dyn Fn() -> CaptureTime,
    ) -> io::Result<(usize, ReportTiming)> {
        let len = self.read_report(buf, timeout)?;
        Ok((len, now().into()))
    }

    /// The receiving decoder is the only authority on protocol negotiation.
    fn set_protocol_mode(&mut self, _mode: HidProtocolVersion) -> io::Result<()> {
        Ok(())
    }

    /// Canonical identity for link diagnostics, independent of USB descriptors.
    fn dongle_identified(&self, _id: &str) {}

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

    /// USB product descriptor used when a receiver does not report its own model.
    fn product_string(&self) -> Option<&str> {
        None
    }

    /// USB manufacturer descriptor used when a receiver does not report its own vendor.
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
#[derive(Debug, Clone)]
pub struct HidReceiverLoop {
    #[cfg(feature = "legacy")]
    legacy_ingress: IngressPort,
    #[cfg(feature = "v3")]
    v3_ingress: IngressPort,
    #[cfg(feature = "legacy-ext")]
    firmware_routes: Option<Arc<FirmwareRoutes>>,
    tap: Option<HidTap>,
    ownership: Option<DongleLease>,
    empty_read_limit: Option<u8>,
    #[cfg(all(feature = "legacy", feature = "v3"))]
    legacy_negotiation_grace: Duration,
    #[cfg(all(test, feature = "v3"))]
    test_clock_ms: Option<std::sync::Arc<std::sync::atomic::AtomicU64>>,
}

impl HidReceiverLoop {
    /// Mints HID ingress capabilities from `server` and attaches firmware routing when available.
    #[must_use]
    pub fn new(server: &impl HidServerSource) -> Self {
        let receiver = Self::from_ingress(server.hid_ingress()).with_hid_tap(server.hid_tap());
        #[cfg(feature = "legacy-ext")]
        let receiver = match server.hid_firmware_routes() {
            Some(routes) => receiver.with_firmware_routes(routes),
            None => receiver,
        };
        receiver
    }

    /// Registers a shared raw HID forwarding registry to receive this loop's receivers.
    #[must_use]
    pub fn with_hid_tap(mut self, tap: HidTap) -> Self {
        self.tap = Some(tap);
        self
    }

    /// Creates a receiver loop directly from an [`IngressPort`].
    #[must_use]
    pub fn from_ingress(ingress: IngressPort) -> Self {
        Self {
            #[cfg(feature = "legacy")]
            legacy_ingress: ingress.with_origin(TransportOrigin::HidLegacy),
            #[cfg(feature = "v3")]
            v3_ingress: ingress.with_origin(TransportOrigin::HidV3),
            #[cfg(feature = "legacy-ext")]
            firmware_routes: None,
            tap: None,
            ownership: None,
            empty_read_limit: Some(REOPEN_EMPTY_READ_THRESHOLD),
            #[cfg(all(feature = "legacy", feature = "v3"))]
            legacy_negotiation_grace: LEGACY_NEGOTIATION_GRACE,
            #[cfg(all(test, feature = "v3"))]
            test_clock_ms: None,
        }
    }

    /// Attaches a shared [`FirmwareRoutes`] table for legacy receiver firmware metadata queries.
    #[cfg(feature = "legacy-ext")]
    #[must_use]
    pub fn with_firmware_routes(mut self, routes: Arc<FirmwareRoutes>) -> Self {
        self.firmware_routes = Some(routes);
        self
    }

    /// Shares ownership with the local watcher and all remote receiver loops.
    #[must_use]
    pub fn with_ownership(mut self, lease: DongleLease) -> Self {
        self.ownership = Some(lease);
        self
    }

    /// Overrides the consecutive-empty-read limit (`None` disables stall reopening).
    #[must_use]
    pub const fn with_empty_read_limit(mut self, empty_read_limit: Option<u8>) -> Self {
        self.empty_read_limit = empty_read_limit;
        self
    }

    #[cfg(all(test, feature = "legacy", feature = "v3"))]
    const fn with_legacy_negotiation_grace(mut self, grace: Duration) -> Self {
        self.legacy_negotiation_grace = grace;
        self
    }

    #[cfg(all(test, feature = "v3"))]
    fn with_test_clock(mut self, clock_ms: std::sync::Arc<std::sync::atomic::AtomicU64>) -> Self {
        self.test_clock_ms = Some(clock_ms);
        self
    }

    fn now(&self) -> CaptureTime {
        #[cfg(all(test, feature = "v3"))]
        if let Some(clock_ms) = &self.test_clock_ms {
            let ms = clock_ms.load(std::sync::atomic::Ordering::Relaxed);
            return CaptureTime(MonoTime::from_elapsed(Duration::from_millis(ms)));
        }
        #[cfg(feature = "legacy")]
        {
            self.legacy_ingress.now()
        }
        #[cfg(not(feature = "legacy"))]
        {
            self.v3_ingress.now()
        }
    }

    fn attach_tap(
        &self,
        device: &impl HidDeviceTransport,
        input_only: bool,
    ) -> Option<tap::Client> {
        let serial = device.serial_number().filter(|serial| !serial.is_empty())?;
        let (vendor_id, product_id) = device.usb_ids().unzip();
        let tap = self.tap.as_ref()?;
        #[cfg(feature = "legacy")]
        let ingress = &self.legacy_ingress;
        #[cfg(not(feature = "legacy"))]
        let ingress = &self.v3_ingress;
        tap.attach(
            HidTapDevice {
                serial: serial.into(),
                dongle: None,
                vendor_id,
                product_id,
                protocol: 0,
            },
            ingress.hid_tap_wake(),
            input_only,
        )
    }

    fn record_protocol(tap: &Option<tap::Client>, protocol: u8) {
        if let Some(client) = tap {
            client.set_protocol(protocol);
        }
    }

    fn record_dongle(tap: &Option<tap::Client>, dongle: &str) {
        if let Some(client) = tap {
            client.set_dongle(dongle);
        }
    }

    /// Exclusively route each physical open to local tracking or a relay.
    pub fn run_routed(
        mut self,
        mut device: impl HidDeviceTransport,
        mut should_stop: impl FnMut() -> bool,
        routing: Option<&dyn crate::HidRouting>,
    ) -> Result<HidReceiverExit, HidReceiverError> {
        let Some(routing) = routing else {
            return self.run(device, should_stop);
        };
        if routing.forwarding() {
            routing.forward(&mut device, &mut || should_stop() || !routing.forwarding())?;
            return Ok(HidReceiverExit::Reopen);
        }
        self.ownership = Some(routing.local_lease());
        self.run(device, || should_stop() || routing.forwarding())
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
        if let Some(owner) = &self.ownership
            && let Some(serial) = device.serial_number()
        {
            owner.claim(serial)?;
        }
        let mut session = None;
        let mut should_stop = should_stop;
        let result = self.read_device(
            &mut device,
            || should_stop() || self.ownership.as_ref().is_some_and(DongleLease::stopped),
            &mut session,
        );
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
        &self,
        decoder: &mut SlimeHidDecoder,
        ingress: &IngressPort,
        device: &impl HidDeviceTransport,
        tap: &Option<tap::Client>,
        report: &[u8],
        timing: ReportTiming,
    ) -> Result<(), HidReceiverError> {
        let mut result: Result<(), HidReceiverError> = Ok(());
        let _ = decoder.decode_timed(report, timing, |event| {
            if let IngressEvent::DongleAttached { dongle, .. } = &event
                && result.is_ok()
            {
                if let Some(owner) = &self.ownership {
                    result = owner.claim(&dongle.0).map_err(Into::into);
                }
                if result.is_ok() {
                    device.dongle_identified(&dongle.0);
                }
            }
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
                    } => {
                        Self::record_dongle(tap, &dongle.0);
                        ingress.push_lifecycle(IngressEvent::DongleAttached {
                            session,
                            dongle,
                            meta: with_usb_descriptors(device, meta),
                        })
                    }
                    other => ingress.push_lifecycle(other),
                }
                .map_err(Into::into);
            }
        });
        result
    }

    #[cfg(feature = "legacy-ext")]
    fn poll_firmware(
        device: &mut impl HidDeviceTransport,
        firmware: &mut Option<firmware::Client<'_>>,
        tap: &Option<tap::Client>,
        decoder: &SlimeHidDecoder,
        report: &[u8],
        now: MonoTime,
    ) {
        if let Some(client) = firmware.as_mut() {
            let recent_tap_write = tap.as_ref().and_then(tap::Client::last_write);
            client.poll(device, decoder, report, now, recent_tap_write);
        }
    }

    fn poll_tap_writes(
        device: &mut impl HidDeviceTransport,
        #[cfg(feature = "legacy-ext")] firmware: &Option<firmware::Client<'_>>,
        tap: &mut Option<tap::Client>,
        now: MonoTime,
    ) {
        if let Some(client) = tap.as_mut() {
            #[cfg(feature = "legacy-ext")]
            let write_gate = firmware
                .as_ref()
                .map_or(tap::WriteGate::AllowAll, |fw| fw.write_gate(now));
            #[cfg(not(feature = "legacy-ext"))]
            let write_gate = tap::WriteGate::AllowAll;
            client.poll_writes(device, now, write_gate);
        }
    }

    #[cfg(all(feature = "legacy", feature = "v3"))]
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
        tap: &mut Option<tap::Client>,
        #[cfg(feature = "legacy-ext")] events_client: &mut LegacyEventsClient,
        #[cfg(feature = "legacy-ext")] firmware: &mut Option<firmware::Client<'a>>,
    ) -> Result<(), HidReceiverError> {
        #[cfg(not(feature = "legacy-ext"))]
        let _ = (input_only, now);

        device.set_protocol_mode(HidProtocolVersion::LegacyV2)?;
        let ingress = &self.legacy_ingress;
        let id = ingress.open_session()?;
        *session = Some((
            SlimeHidDecoder::with_version(id, HidProtocolVersion::LegacyV2),
            ingress,
        ));
        Self::record_protocol(tap, 2);
        if let Some(serial) = device.serial_number().filter(|s| !s.is_empty()) {
            Self::record_dongle(tap, serial);
            device.dongle_identified(serial);
            #[cfg(feature = "legacy-ext")]
            if !input_only
                && device.usb_ids().is_some_and(|(vid, pid)| {
                    dangofbt_protocol::hid::is_slimenrf_hid_receiver(
                        vid,
                        pid,
                        device.product_string(),
                    )
                })
            {
                *firmware = self
                    .firmware_routes
                    .as_deref()
                    .and_then(|routes| routes.register(serial));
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
        #[cfg(feature = "legacy-ext")]
        if !input_only {
            events_client.start_probe(device, now)?;
        }
        let Some((decoder, ingress)) = session.as_mut() else {
            return Ok(());
        };
        while let Some(buffered) = negotiating.buffered.pop_front() {
            let report = &buffered.bytes[..buffered.len];
            self.decode_and_dispatch(decoder, ingress, device, tap, report, buffered.timing)?;
            #[cfg(feature = "legacy-ext")]
            {
                if let Some(ack) = decoder.take_events_ack() {
                    events_client.on_ack(device, ack, buffered.timing.captured_at.0)?;
                }
                Self::poll_firmware(
                    device,
                    firmware,
                    tap,
                    decoder,
                    report,
                    buffered.timing.captured_at.0,
                );
            }
        }
        #[cfg(feature = "legacy-ext")]
        events_client.tick(device, now)?;
        Ok(())
    }

    #[cfg(all(feature = "legacy", feature = "v3"))]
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
        #[cfg(feature = "legacy-ext")]
        let mut events_client = LegacyEventsClient::new();
        #[cfg(feature = "legacy-ext")]
        let mut firmware: Option<firmware::Client<'a>> = None;
        let mut tap = self.attach_tap(device, input_only);
        while !should_stop() {
            Self::poll_tap_writes(
                device,
                #[cfg(feature = "legacy-ext")]
                &firmware,
                &mut tap,
                self.now().0,
            );
            let (len, timing) =
                match device.read_report_timed(&mut buf, READ_TIMEOUT, &|| self.now()) {
                    Ok(read) => read,
                    Err(error)
                        if matches!(
                            error.kind(),
                            io::ErrorKind::TimedOut | io::ErrorKind::WouldBlock
                        ) =>
                    {
                        (0, self.now().into())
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
                            &mut tap,
                            #[cfg(feature = "legacy-ext")]
                            &mut events_client,
                            #[cfg(feature = "legacy-ext")]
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
                        #[cfg(feature = "legacy-ext")]
                        {
                            events_client.tick(device, now)?;
                            Self::poll_firmware(device, &mut firmware, &tap, decoder, &[], now);
                        }
                    }
                }
                continue;
            }
            let captured_at = timing.captured_at;
            empty_reads = 0;
            let report = buf.get(..len).ok_or_else(|| {
                io::Error::new(
                    io::ErrorKind::InvalidData,
                    "HID report exceeds the transport buffer",
                )
            })?;
            if let Some(client) = tap.as_mut() {
                client.deliver(report, captured_at.0);
            }

            if session.is_none() {
                if let Some(declared_version) = v3_basic_dongle_protocol_version(report) {
                    if declared_version >= 3 {
                        negotiating.buffered.clear();
                        Self::record_protocol(&tap, 3);
                        device.set_protocol_mode(HidProtocolVersion::V3)?;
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
                            &mut tap,
                            #[cfg(feature = "legacy-ext")]
                            &mut events_client,
                            #[cfg(feature = "legacy-ext")]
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
                    negotiating.push_legacy(report, timing);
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
                            &mut tap,
                            #[cfg(feature = "legacy-ext")]
                            &mut events_client,
                            #[cfg(feature = "legacy-ext")]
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
                #[cfg(feature = "legacy-ext")]
                {
                    events_client.unsubscribe_best_effort(device);
                    firmware = None;
                }
                if let Some((old_decoder, old_ingress)) = session.take() {
                    old_ingress.push_lifecycle(IngressEvent::SessionClosed {
                        session: old_decoder.session(),
                    })?;
                }
                Self::record_protocol(&tap, 3);
                device.set_protocol_mode(HidProtocolVersion::V3)?;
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
            self.decode_and_dispatch(decoder, ingress, device, &tap, report, timing)?;
            if decoder.version() == HidProtocolVersion::V3 {
                if !input_only {
                    v3_client.tick_v3(device, decoder, captured_at.0)?;
                }
            } else {
                #[cfg(feature = "legacy-ext")]
                {
                    if let Some(ack) = decoder.take_events_ack() {
                        events_client.on_ack(device, ack, captured_at.0)?;
                    }
                    events_client.tick(device, captured_at.0)?;
                    Self::poll_firmware(
                        device,
                        &mut firmware,
                        &tap,
                        decoder,
                        report,
                        captured_at.0,
                    );
                }
            }
        }
        #[cfg(feature = "legacy-ext")]
        events_client.unsubscribe_best_effort(device);
        Ok(HidReceiverExit::Stopped)
    }

    #[cfg(all(feature = "legacy", not(feature = "v3")))]
    fn read_device<'a>(
        &'a self,
        device: &mut impl HidDeviceTransport,
        mut should_stop: impl FnMut() -> bool,
        session: &mut Option<DecoderSession<'a>>,
    ) -> Result<HidReceiverExit, HidReceiverError> {
        #[cfg(feature = "legacy-ext")]
        let open_time = self.now().0;
        // Probe write capability before registering FirmwareRoutes or probing TRACKER_EVENTS:
        // older Zephyr receivers stream v2 reports but stall HID SET_REPORT with Unsupported.
        let input_only = match send_command(device, Command::ServerHello) {
            Ok(()) => false,
            Err(error) if error.kind() == io::ErrorKind::Unsupported => true,
            Err(error) => return Err(error.into()),
        };

        device.set_protocol_mode(HidProtocolVersion::LegacyV2)?;
        let ingress = &self.legacy_ingress;
        let id = ingress.open_session()?;
        *session = Some((
            SlimeHidDecoder::with_version(id, HidProtocolVersion::LegacyV2),
            ingress,
        ));
        let mut tap = self.attach_tap(device, input_only);
        Self::record_protocol(&tap, 2);
        #[cfg(feature = "legacy-ext")]
        let mut firmware: Option<firmware::Client<'a>> = None;
        if let Some(serial) = device.serial_number().filter(|s| !s.is_empty()) {
            Self::record_dongle(&tap, serial);
            device.dongle_identified(serial);
            #[cfg(feature = "legacy-ext")]
            if !input_only
                && device.usb_ids().is_some_and(|(vid, pid)| {
                    dangofbt_protocol::hid::is_slimenrf_hid_receiver(
                        vid,
                        pid,
                        device.product_string(),
                    )
                })
            {
                firmware = self
                    .firmware_routes
                    .as_deref()
                    .and_then(|routes| routes.register(serial));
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
        #[cfg(feature = "legacy-ext")]
        let mut events_client = LegacyEventsClient::new();
        #[cfg(feature = "legacy-ext")]
        if !input_only {
            events_client.start_probe(device, open_time)?;
        }

        let mut buf = [0; HID_REPORT_SIZE];
        let mut empty_reads: u8 = 0;
        while !should_stop() {
            Self::poll_tap_writes(
                device,
                #[cfg(feature = "legacy-ext")]
                &firmware,
                &mut tap,
                self.now().0,
            );
            let (len, timing) =
                match device.read_report_timed(&mut buf, READ_TIMEOUT, &|| self.now()) {
                    Ok(read) => read,
                    Err(error)
                        if matches!(
                            error.kind(),
                            io::ErrorKind::TimedOut | io::ErrorKind::WouldBlock
                        ) =>
                    {
                        (0, self.now().into())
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
                #[cfg(feature = "legacy-ext")]
                if !input_only {
                    let now = self.now().0;
                    events_client.tick(device, now)?;
                    if let Some((decoder, _)) = session.as_ref() {
                        Self::poll_firmware(device, &mut firmware, &tap, decoder, &[], now);
                    }
                }
                continue;
            }
            let captured_at = timing.captured_at;
            empty_reads = 0;
            let report = buf.get(..len).ok_or_else(|| {
                io::Error::new(
                    io::ErrorKind::InvalidData,
                    "HID report exceeds the transport buffer",
                )
            })?;
            if let Some(client) = tap.as_mut() {
                client.deliver(report, captured_at.0);
            }
            let Some((decoder, ingress)) = session else {
                continue;
            };
            self.decode_and_dispatch(decoder, ingress, device, &tap, report, timing)?;
            #[cfg(feature = "legacy-ext")]
            if !input_only {
                if let Some(ack) = decoder.take_events_ack() {
                    events_client.on_ack(device, ack, captured_at.0)?;
                }
                events_client.tick(device, captured_at.0)?;
                Self::poll_firmware(device, &mut firmware, &tap, decoder, report, captured_at.0);
            }
        }
        #[cfg(feature = "legacy-ext")]
        if !input_only {
            events_client.unsubscribe_best_effort(device);
        }
        Ok(HidReceiverExit::Stopped)
    }

    #[cfg(all(feature = "v3", not(feature = "legacy")))]
    fn read_device<'a>(
        &'a self,
        device: &mut impl HidDeviceTransport,
        mut should_stop: impl FnMut() -> bool,
        session: &mut Option<DecoderSession<'a>>,
    ) -> Result<HidReceiverExit, HidReceiverError> {
        let open_time = self.now().0;
        let mut v3_client = V3ControlClient::new(open_time);
        let input_only =
            match v3_client.send_hello_dongle(device, true, open_time, HELLO_RETRY_INTERVAL) {
                Ok(()) => false,
                Err(error) if error.kind() == io::ErrorKind::Unsupported => true,
                Err(error) => return Err(error.into()),
            };
        let mut buf = [0; HID_REPORT_SIZE];
        let mut empty_reads: u8 = 0;
        let mut tap = self.attach_tap(device, input_only);
        while !should_stop() {
            Self::poll_tap_writes(
                device,
                #[cfg(feature = "legacy-ext")]
                &None,
                &mut tap,
                self.now().0,
            );
            let (len, timing) =
                match device.read_report_timed(&mut buf, READ_TIMEOUT, &|| self.now()) {
                    Ok(read) => read,
                    Err(error)
                        if matches!(
                            error.kind(),
                            io::ErrorKind::TimedOut | io::ErrorKind::WouldBlock
                        ) =>
                    {
                        (0, self.now().into())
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
                if !input_only {
                    if let Some((decoder, _)) = &*session {
                        v3_client.tick_v3(device, decoder, now)?;
                    } else {
                        v3_client.tick_negotiating(device, now)?;
                    }
                }
                continue;
            }
            let captured_at = timing.captured_at;
            empty_reads = 0;
            let report = buf.get(..len).ok_or_else(|| {
                io::Error::new(
                    io::ErrorKind::InvalidData,
                    "HID report exceeds the transport buffer",
                )
            })?;
            if let Some(client) = tap.as_mut() {
                client.deliver(report, captured_at.0);
            }

            if session.is_none() {
                if let Some(declared_version) = v3_basic_dongle_protocol_version(report)
                    && declared_version >= 3
                {
                    Self::record_protocol(&tap, 3);
                    device.set_protocol_mode(HidProtocolVersion::V3)?;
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
                } else {
                    if !input_only {
                        v3_client.tick_negotiating(device, captured_at.0)?;
                    }
                    continue;
                }
            }

            let Some((decoder, ingress)) = session else {
                continue;
            };
            self.decode_and_dispatch(decoder, ingress, device, &tap, report, timing)?;
            if !input_only {
                v3_client.tick_v3(device, decoder, captured_at.0)?;
            }
        }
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
    use std::num::NonZeroUsize;
    use std::sync::{Arc, Mutex};

    use dangofbt_domain::{BONE_COUNT, BoneState, MonoTime, PoseFrame, PoseTime, Revision};
    use dangofbt_engine::{BridgeTopologyLog, PosePool, TrackingCore, WorldInput};
    #[cfg(feature = "legacy-ext")]
    use dangofbt_host_core::HidFirmwareBridge;
    use dangofbt_host_core::{
        Control, CoreHandle, CoreShared, GameRoutingState, HidTapBridge, OutputAvailability,
        ServerLogBuffer,
    };
    #[cfg(all(feature = "legacy", not(feature = "v3")))]
    use dangofbt_protocol::hid::SLIME_HID_SERVER_HELLO;
    use dangofbt_solver::SkeletonSolver;
    use dangofbt_state::PersistentSnapshot;

    #[cfg(feature = "v3")]
    fn assert_hello_dongle(frame: &[u8], seq: u8, send_all: bool) {
        assert_eq!(frame.len(), HID_REPORT_SIZE);
        assert_eq!(&frame[..5], &[seq, 204, 3, 1, u8::from(send_all)]);
        assert!(frame[13..].iter().all(|&byte| byte == 0));
    }

    #[cfg(all(feature = "legacy", not(feature = "v3")))]
    fn assert_server_hello(frame: &[u8]) {
        assert_eq!(frame.len(), HID_REPORT_SIZE);
        assert_eq!(&frame[..5], &SLIME_HID_SERVER_HELLO);
        assert!(frame[5..].iter().all(|&byte| byte == 0));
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

    struct TestServer {
        core: CoreHandle,
        tap: HidTap,
        #[cfg(feature = "legacy-ext")]
        firmware_routes: Arc<FirmwareRoutes>,
    }

    impl TestServer {
        fn new() -> Self {
            let snapshot = PersistentSnapshot::new(Revision(1));
            let tracking = TrackingCore::with_snapshot(
                SkeletonSolver::new([BoneState::DEFAULT; BONE_COUNT]),
                &snapshot,
            );
            let (overview, checklist) = tracking.project_overview_and_checklist();
            let pose = PosePool::new(PoseFrame {
                sequence: 0,
                profile_epoch: overview.profile_epoch,
                topology_revision: tracking.topology_log().latest().topology_revision,
                solved_at: PoseTime(MonoTime::ZERO),
                bones: [BoneState::DEFAULT; BONE_COUNT],
                head_position: None,
            });
            let logs = Arc::new(ServerLogBuffer::default());
            let control = Arc::new(Control::new(
                snapshot,
                Arc::clone(&logs),
                false,
                true,
                true,
                false,
            ));
            let shared = Arc::new(CoreShared::new(
                std::env::temp_dir(),
                control,
                logs,
                pose.reader(),
                (
                    tracking.overview_revision(),
                    Arc::new(overview),
                    tracking.urgent_overview_revision(),
                ),
                checklist,
                tracking.calibration_status(),
                tracking.connection_health(),
                tracking.profile_catalog(),
                BridgeTopologyLog::new(
                    NonZeroUsize::new(8).expect("nonzero topology capacity"),
                    tracking.topology_log().latest().clone(),
                ),
                Arc::new(Mutex::new(GameRoutingState::default())),
                Arc::new(OutputAvailability::default()),
                None,
            ));
            let core = CoreHandle::new(shared);
            let tap = HidTap::default();
            let _ = core.set_hid_tap_hook(Arc::new(tap.clone()) as Arc<dyn HidTapBridge>);
            #[cfg(feature = "legacy-ext")]
            let firmware_routes = {
                let routes = Arc::new(FirmwareRoutes::new());
                let _ =
                    core.set_hid_firmware_hook(Arc::clone(&routes) as Arc<dyn HidFirmwareBridge>);
                routes
            };
            Self {
                core,
                tap,
                #[cfg(feature = "legacy-ext")]
                firmware_routes,
            }
        }

        #[cfg(feature = "legacy")]
        fn handle(&self) -> &CoreHandle {
            &self.core
        }

        #[cfg(feature = "legacy")]
        fn hid_tap(&self) -> HidTap {
            self.tap.clone()
        }

        fn drain_ingress(&self) -> Vec<IngressEvent> {
            let mut raw = Vec::new();
            let _ = self
                .core
                .control()
                .seal_solver_batch(true, MonoTime::ZERO, |h| h, &mut raw);
            raw.into_iter()
                .filter_map(|stamped| match stamped.input {
                    WorldInput::Ingress(event) => Some(event),
                    _ => None,
                })
                .collect()
        }
    }

    impl HidServerSource for TestServer {
        fn hid_ingress(&self) -> IngressPort {
            #[cfg(feature = "legacy")]
            let origin = TransportOrigin::HidLegacy;
            #[cfg(not(feature = "legacy"))]
            let origin = TransportOrigin::HidV3;
            self.core.mint_ingress(origin)
        }

        fn hid_tap(&self) -> HidTap {
            self.tap.clone()
        }

        #[cfg(feature = "legacy-ext")]
        fn hid_firmware_routes(&self) -> Option<Arc<FirmwareRoutes>> {
            Some(Arc::clone(&self.firmware_routes))
        }
    }

    #[cfg(feature = "legacy")]
    #[test]
    fn sends_hello_and_reopens_after_thirty_consecutive_empty_reads() {
        let server = TestServer::new();
        let runtime = HidReceiverLoop::new(&server);
        #[cfg(all(feature = "legacy", feature = "v3"))]
        let runtime = runtime.with_legacy_negotiation_grace(Duration::ZERO);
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
        #[cfg(feature = "v3")]
        assert_hello_dongle(&writes[0], 0, true);
        #[cfg(not(feature = "v3"))]
        assert_server_hello(&writes[0]);
        #[cfg(feature = "legacy-ext")]
        {
            assert_eq!(writes.len(), 2);
            assert_eq!(&writes[1], &Command::query_tracker_events(1).encode());
        }
        #[cfg(not(feature = "legacy-ext"))]
        assert_eq!(writes.len(), 1);
    }

    #[test]
    fn direct_tracker_allows_silent_reads_without_reopening() {
        let server = TestServer::new();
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

    #[cfg(feature = "legacy-ext")]
    #[test]
    fn firmware_queries_share_the_legacy_stream_and_close_with_it() {
        const SERIAL: &str = "test-receiver";
        const TRACKER: Option<(u8, [u8; 6])> = Some((3, [6, 5, 4, 3, 2, 1]));
        let server = TestServer::new();
        let engine = server.handle();
        let runtime = HidReceiverLoop::new(&server);
        #[cfg(all(feature = "legacy", feature = "v3"))]
        let runtime = runtime.with_legacy_negotiation_grace(Duration::ZERO);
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

    #[cfg(feature = "legacy-ext")]
    #[test]
    fn firmware_queries_reject_changed_slots_and_active_ota() {
        let server = TestServer::new();
        let engine = server.handle();
        let runtime = HidReceiverLoop::new(&server);
        #[cfg(all(feature = "legacy", feature = "v3"))]
        let runtime = runtime.with_legacy_negotiation_grace(Duration::ZERO);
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

    #[cfg(all(feature = "legacy", feature = "v3"))]
    #[test]
    fn input_only_receivers_stream_v2_without_probing_for_events() {
        struct InputOnly<'a> {
            reads: &'a std::cell::Cell<u8>,
            write_calls: &'a std::cell::Cell<u8>,
            failure: io::ErrorKind,
            engine: &'a CoreHandle,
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
                self.write_calls.set(self.write_calls.get() + 1);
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

        let server = TestServer::new();
        let engine = server.handle();
        let runtime = HidReceiverLoop::new(&server);
        let reads = std::cell::Cell::new(0);
        let write_calls = std::cell::Cell::new(0);
        let run = |failure| {
            write_calls.set(0);
            runtime.run(
                InputOnly {
                    reads: &reads,
                    write_calls: &write_calls,
                    failure,
                    engine,
                },
                || reads.get() == 2,
            )
        };
        assert!(matches!(
            run(io::ErrorKind::BrokenPipe),
            Err(HidReceiverError::Io(_))
        ));
        assert_eq!(reads.get(), 0);
        assert_eq!(write_calls.get(), 1);
        assert_eq!(
            run(io::ErrorKind::Unsupported).unwrap(),
            HidReceiverExit::Stopped
        );
        assert_eq!(reads.get(), 2);
        assert_eq!(write_calls.get(), 1);
        let events = server.drain_ingress();
        assert!(events.iter().any(|event| matches!(
            event,
            IngressEvent::SessionOpened {
                origin: TransportOrigin::HidLegacy,
                ..
            }
        )));
        assert!(
            events
                .iter()
                .any(|event| matches!(event, IngressEvent::SessionClosed { .. }))
        );
    }

    #[cfg(all(feature = "legacy", not(feature = "v3")))]
    #[test]
    fn legacy_only_input_only_receivers_probe_server_hello_and_suppress_writes() {
        struct LegacyProbeDevice<'a> {
            reads: &'a std::cell::Cell<u8>,
            write_calls: &'a std::cell::Cell<u8>,
            failure: io::ErrorKind,
            engine: &'a CoreHandle,
        }

        impl HidDeviceTransport for LegacyProbeDevice<'_> {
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
                self.write_calls.set(self.write_calls.get() + 1);
                assert_server_hello(buf);
                Err(self.failure.into())
            }

            fn usb_ids(&self) -> Option<(u16, u16)> {
                Some((0x1209, 0x7690))
            }

            fn serial_number(&self) -> Option<&str> {
                Some("input-only")
            }
        }

        let server = TestServer::new();
        let engine = server.handle();
        let runtime = HidReceiverLoop::new(&server);
        let reads = std::cell::Cell::new(0);
        let write_calls = std::cell::Cell::new(0);
        let run = |failure| {
            write_calls.set(0);
            runtime.run(
                LegacyProbeDevice {
                    reads: &reads,
                    write_calls: &write_calls,
                    failure,
                    engine,
                },
                || reads.get() == 2,
            )
        };
        assert!(matches!(
            run(io::ErrorKind::BrokenPipe),
            Err(HidReceiverError::Io(err)) if err.kind() == io::ErrorKind::BrokenPipe
        ));
        assert_eq!(reads.get(), 0);
        assert_eq!(write_calls.get(), 1);
        assert!(server.drain_ingress().is_empty());

        assert_eq!(
            run(io::ErrorKind::Unsupported).unwrap(),
            HidReceiverExit::Stopped
        );
        assert_eq!(reads.get(), 2);
        assert_eq!(write_calls.get(), 1);
        assert!(!engine.supports_hid_firmware("input-only"));
        let events = server.drain_ingress();
        assert!(events.iter().any(|event| matches!(
            event,
            IngressEvent::SessionOpened {
                origin: TransportOrigin::HidLegacy,
                ..
            }
        )));
        assert!(events.iter().any(|event| matches!(
            event,
            IngressEvent::DongleAttached { dongle, .. } if &*dongle.0 == "input-only"
        )));
        assert!(
            events
                .iter()
                .any(|event| matches!(event, IngressEvent::SessionClosed { .. }))
        );

        // Active bidirectional receiver succeeds on ServerHello and enables legacy-ext routes/probe.
        let mut writes = Vec::new();
        let active_reads = std::cell::Cell::new(0u8);
        let active_device = MockDevice {
            writes: &mut writes,
            read: |buf: &mut [u8; HID_REPORT_SIZE]| {
                #[cfg(feature = "legacy-ext")]
                assert!(engine.supports_hid_firmware("test-receiver"));
                buf.fill(254);
                buf[..8].copy_from_slice(&[255, 4, 1, 2, 3, 4, 5, 6]);
                active_reads.set(active_reads.get() + 1);
                Ok(buf.len())
            },
        };
        assert_eq!(
            runtime
                .run(active_device, || active_reads.get() == 1)
                .unwrap(),
            HidReceiverExit::Stopped
        );
        assert!(!engine.supports_hid_firmware("test-receiver"));
        assert_server_hello(&writes[0]);
        #[cfg(feature = "legacy-ext")]
        {
            assert_eq!(writes.len(), 2);
            assert_eq!(&writes[1], &Command::query_tracker_events(1).encode());
        }
        #[cfg(not(feature = "legacy-ext"))]
        assert_eq!(writes.len(), 1);
    }

    #[cfg(feature = "legacy-ext")]
    #[test]
    fn legacy_receiver_probes_subscribes_and_unsubscribes_cleanly() {
        use dangofbt_protocol::hid::{
            RCV_HID_OP_TRACKER_EVENTS, RCV_HID_TYPE_CMD_ACK, TRACKER_EVENT_VERSION,
        };

        let server = TestServer::new();
        let runtime = HidReceiverLoop::new(&server);
        #[cfg(all(feature = "legacy", feature = "v3"))]
        let runtime = runtime.with_legacy_negotiation_grace(Duration::ZERO);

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
        #[cfg(feature = "v3")]
        assert_hello_dongle(&writes[0], 0, true);
        #[cfg(not(feature = "v3"))]
        assert_server_hello(&writes[0]);
        assert_eq!(&writes[1], &Command::query_tracker_events(1).encode());
        assert_eq!(
            &writes[2],
            &Command::subscribe_tracker_events(2, TRACKER_EVENT_MASK_ALL).encode()
        );
        assert_eq!(&writes[3], &Command::unsubscribe_tracker_events(3).encode());
    }

    #[cfg(feature = "legacy-ext")]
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

    #[cfg(all(feature = "legacy", feature = "v3"))]
    #[test]
    fn negotiation_retries_hello_accepts_v3_during_grace_and_drives_keepalive_and_hello_tracker() {
        use std::sync::atomic::{AtomicU64, Ordering};

        let server = TestServer::new();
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

    #[cfg(all(feature = "legacy", feature = "v3"))]
    #[test]
    fn negotiation_does_not_misclassify_sustained_v3_rssi_padding_as_legacy() {
        use std::sync::atomic::{AtomicU64, Ordering};

        let server = TestServer::new();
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

    #[cfg(all(feature = "legacy", feature = "v3"))]
    #[test]
    fn late_v3_basic_upgrades_out_of_legacy_fallback_cleanly() {
        use std::sync::atomic::{AtomicU64, Ordering};

        let server = TestServer::new();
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
                        #[cfg(feature = "legacy-ext")]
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
        let events = server.drain_ingress();
        assert!(events.iter().any(|event| matches!(
            event,
            IngressEvent::SessionOpened {
                origin: TransportOrigin::HidLegacy,
                ..
            }
        )));
        assert!(events.iter().any(|event| matches!(
            event,
            IngressEvent::SessionOpened {
                origin: TransportOrigin::HidV3,
                ..
            }
        )));
    }

    #[cfg(all(feature = "legacy", feature = "v3"))]
    #[test]
    fn negotiation_falls_back_to_legacy_after_grace_and_replays_buffered_reports() {
        use std::sync::atomic::{AtomicU64, Ordering};

        use dangofbt_domain::{HardwareTrackerId, TrackerIdentity};

        let server = TestServer::new();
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
                        #[cfg(feature = "legacy-ext")]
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
        assert_hello_dongle(&writes[0], 0, true);
        assert_hello_dongle(&writes[1], 1, true);
        #[cfg(feature = "legacy-ext")]
        {
            assert_eq!(writes.len(), 3);
            assert_eq!(&writes[2], &Command::query_tracker_events(1).encode());
        }
        #[cfg(not(feature = "legacy-ext"))]
        assert_eq!(writes.len(), 2);

        let expected_id = TrackerIdentity::Persistent(HardwareTrackerId::HidRadio {
            wireless_addr: [6, 5, 4, 3, 2, 1],
        });
        let events = server.drain_ingress();
        assert!(events.iter().any(|event| matches!(
            event,
            IngressEvent::TrackerRegistered { identity, meta, .. }
                if *identity == expected_id && meta.bootloader_version == Some([0, 11, 1])
        )));
    }

    #[cfg(all(feature = "v3", not(feature = "legacy")))]
    #[test]
    fn v3_only_ignores_legacy_reports_and_drives_v3_handshake_and_keepalive() {
        use std::sync::atomic::{AtomicU64, Ordering};

        let server = TestServer::new();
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
                    // Legacy traffic is ignored in V3-only builds.
                    0 => {
                        buf[..12].copy_from_slice(&[255, 1, 1, 2, 3, 4, 5, 6, 0xB1, 0, 11, 1]);
                        Ok(64)
                    }
                    // 500 ms later: retries HelloDongle(send_all=true).
                    1 => {
                        clock.store(1_500, Ordering::Relaxed);
                        Ok(0)
                    }
                    // V3 Basic 205 (proto=3) confirms V3 session.
                    2 => {
                        clock.store(1_600, Ordering::Relaxed);
                        buf.fill(0xCC);
                        buf[..17].copy_from_slice(&[
                            0, 205, 1, 13, 1, 2, 3, 4, 5, 6, 7, 8, 1, 1, 2, 1, 3,
                        ]);
                        Ok(64)
                    }
                    // TrackerList triggers HelloTracker.
                    3 => {
                        clock.store(1_700, Ordering::Relaxed);
                        buf[..13].copy_from_slice(&[0, 208, 2, 9, 8, 7, 6, 5, 4, 3, 2, 1, 1]);
                        Ok(13)
                    }
                    // DeviceInfo + SensorInfo satisfy HelloTracker.
                    4 => {
                        clock.store(1_800, Ordering::Relaxed);
                        buf[..22].copy_from_slice(&[
                            1, 15, 2, 9, 8, 7, 6, 5, 4, 3, 2, 3, 24, 9, 1, 0, 0, 0, 1, 0, 0, 1,
                        ]);
                        Ok(22)
                    }
                    5 => {
                        clock.store(1_900, Ordering::Relaxed);
                        buf[..11].copy_from_slice(&[2, 17, 2, 0, 16, 2, 1, 0, 100, 0, 0]);
                        Ok(11)
                    }
                    // 10s keepalive.
                    6 => {
                        clock.store(11_600, Ordering::Relaxed);
                        Ok(0)
                    }
                    _ => Ok(0),
                }
            },
        };

        assert_eq!(
            runtime.run(device, || step.get() >= 7).unwrap(),
            HidReceiverExit::Stopped
        );
        assert_eq!(writes.len(), 5, "unexpected writes: {writes:?}");
        assert_hello_dongle(&writes[0], 0, true);
        assert_hello_dongle(&writes[1], 1, true);
        assert_eq!(&writes[2][..2], &[2, 207]);
        assert_eq!(&writes[3][..6], &[3, 50, 2, 3, 1, 0x80]);
        assert_hello_dongle(&writes[4], 4, false);

        let events = server.drain_ingress();
        assert!(events.iter().any(|event| matches!(
            event,
            IngressEvent::SessionOpened {
                origin: TransportOrigin::HidV3,
                ..
            }
        )));
        assert!(!events.iter().any(|event| matches!(
            event,
            IngressEvent::SessionOpened {
                origin: TransportOrigin::HidLegacy,
                ..
            }
        )));
        assert!(
            events
                .iter()
                .any(|event| matches!(event, IngressEvent::SessionClosed { .. }))
        );
    }

    #[cfg(feature = "legacy")]
    #[test]
    fn raw_tap_forwards_reports_and_writes_queued_output() {
        const SERIAL: &str = "test-receiver";
        let server = TestServer::new();
        let tap = server.hid_tap();
        let runtime = HidReceiverLoop::new(&server);
        #[cfg(all(feature = "legacy", feature = "v3"))]
        let runtime = runtime.with_legacy_negotiation_grace(Duration::ZERO);
        let mut writes = Vec::new();
        let mut subscription = None;
        let mut output = None;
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
                        let devices = tap.devices();
                        assert_eq!(devices.len(), 1);
                        assert_eq!(devices[0].serial.as_ref(), SERIAL);
                        assert_eq!(devices[0].dongle.as_deref(), Some(SERIAL));
                        assert_eq!(
                            (devices[0].vendor_id, devices[0].product_id),
                            (Some(0x1209), Some(0x7690))
                        );
                        assert_eq!(devices[0].protocol, 2);
                        subscription = Some(
                            tap.subscribe(
                                SERIAL,
                                ReportFilter {
                                    tests: vec![ByteMatch::at(0, 12)],
                                    max_per_second: None,
                                },
                            )
                            .unwrap(),
                        );
                        output = Some(tap.send(SERIAL, &[0xf0, 0x42]).unwrap());
                        // A legacy report the decoder accepts.
                        buf[..16]
                            .copy_from_slice(&[12, 15, 3, 9, 8, 7, 6, 5, 4, 3, 2, 3, 24, 9, 0, 0]);
                        Ok(16)
                    }
                    _ => Ok(0),
                }
            },
        };
        runtime.run(device, || step.get() == 3).unwrap();

        let mut subscription = subscription.unwrap();
        let mut buf = [0; HID_REPORT_SIZE];
        let report = subscription
            .pop(&mut buf)
            .expect("the motion packet was forwarded");
        assert_eq!(
            report.bytes(&buf),
            &[12, 15, 3, 9, 8, 7, 6, 5, 4, 3, 2, 3, 24, 9, 0, 0]
        );
        assert_eq!(report.lost, 0);
        assert!(subscription.pop(&mut buf).is_none());
        // The receiver closed with `run`, which ends the subscription.
        assert!(subscription.is_ended());
        assert!(writes.iter().any(|write| write.as_slice() == [0xf0, 0x42]));
        assert!(matches!(
            output.unwrap().wait(Duration::ZERO),
            Some(TapWriteStatus::Written(2))
        ));
        assert!(tap.devices().is_empty());
    }

    #[cfg(feature = "legacy")]
    #[test]
    fn input_only_receiver_rejects_tap_writes_without_issuing_usb_write() {
        const SERIAL: &str = "input-only-receiver";

        struct InputOnlyDevice {
            reads: usize,
            tap_writes_attempted: usize,
            tap: HidTap,
            pending: Option<TapWrite>,
        }

        impl HidDeviceTransport for InputOnlyDevice {
            fn read_report(
                &mut self,
                buf: &mut [u8; HID_REPORT_SIZE],
                _: Duration,
            ) -> io::Result<usize> {
                self.reads += 1;
                buf.fill(0);
                if self.reads == 1 {
                    self.pending = Some(self.tap.send(SERIAL, &[0xf0, 0x42]).unwrap());
                }
                Ok(0)
            }

            fn write_report(&mut self, _buf: &[u8]) -> io::Result<usize> {
                // Only the initial probe runs before the first read.
                if self.reads > 0 {
                    self.tap_writes_attempted += 1;
                }
                Err(io::ErrorKind::Unsupported.into())
            }

            fn usb_ids(&self) -> Option<(u16, u16)> {
                Some((0x1209, 0x7690))
            }

            fn serial_number(&self) -> Option<&str> {
                Some(SERIAL)
            }
        }

        let server = TestServer::new();
        let tap = server.hid_tap();
        let runtime = HidReceiverLoop::new(&server);
        let reads = std::cell::Cell::new(0);
        let mut device = InputOnlyDevice {
            reads: 0,
            tap_writes_attempted: 0,
            tap: tap.clone(),
            pending: None,
        };
        let done_reads = &reads;
        struct Counted<'a> {
            inner: &'a mut InputOnlyDevice,
            reads: &'a std::cell::Cell<usize>,
        }
        impl HidDeviceTransport for Counted<'_> {
            fn read_report(
                &mut self,
                buf: &mut [u8; HID_REPORT_SIZE],
                timeout: Duration,
            ) -> io::Result<usize> {
                let res = self.inner.read_report(buf, timeout);
                self.reads.set(self.inner.reads);
                res
            }
            fn write_report(&mut self, buf: &[u8]) -> io::Result<usize> {
                self.inner.write_report(buf)
            }
            fn usb_ids(&self) -> Option<(u16, u16)> {
                self.inner.usb_ids()
            }
            fn serial_number(&self) -> Option<&str> {
                self.inner.serial_number()
            }
        }
        runtime
            .run(
                Counted {
                    inner: &mut device,
                    reads: done_reads,
                },
                || done_reads.get() >= 2,
            )
            .unwrap();

        assert_eq!(device.tap_writes_attempted, 0);
        assert_eq!(
            device.pending.unwrap().poll(),
            Some(TapWriteStatus::Failed(None))
        );
    }

    #[cfg(all(feature = "legacy-ext", feature = "legacy"))]
    #[test]
    fn tap_owner_continues_writing_during_own_ota_while_other_client_and_firmware_query_wait() {
        const SERIAL: &str = "test-receiver";
        let server = TestServer::new();
        let engine = server.handle();
        let tap = server.hid_tap();
        let owner_a = tap.alloc_owner();
        let owner_b = tap.alloc_owner();
        let runtime = HidReceiverLoop::new(&server);
        #[cfg(all(feature = "legacy", feature = "v3"))]
        let runtime = runtime.with_legacy_negotiation_grace(Duration::ZERO);

        let mut writes = Vec::new();
        let mut a_first: Option<TapWrite> = None;
        let mut a_second: Option<TapWrite> = None;
        let mut b_other: Option<TapWrite> = None;
        let mut fw_reply = None;
        let step = std::cell::Cell::new(0);

        let device = MockDevice {
            writes: &mut writes,
            read: |buf: &mut [u8; HID_REPORT_SIZE]| {
                step.set(step.get() + 1);
                buf.fill(0);
                match step.get() {
                    1 => {
                        // Legacy v2 report registers tap + firmware route; owner_a sends OTA init.
                        buf[..8].copy_from_slice(&[255, 3, 1, 2, 3, 4, 5, 6]);
                        a_first = Some(tap.send_as(owner_a, SERIAL, &[0xaa, 1]).unwrap());
                        Ok(16)
                    }
                    2 => {
                        // Receiver replies 0xF4 (ready) for owner_a's write; owner_b queues ahead
                        // of owner_a's second chunk, and an internal 0xF0 query is requested.
                        buf[..3].copy_from_slice(&[0xf4, 3, 1]);
                        b_other = Some(tap.send_as(owner_b, SERIAL, &[0xbb, 1]).unwrap());
                        a_second = Some(tap.send_as(owner_a, SERIAL, &[0xaa, 2]).unwrap());
                        fw_reply = engine.query_hid_firmware(SERIAL, None);
                        Ok(16)
                    }
                    3 => Ok(0),
                    _ => unreachable!(),
                }
            },
        };

        runtime.run(device, || step.get() == 3).unwrap();

        assert!(matches!(
            a_first.unwrap().poll(),
            Some(TapWriteStatus::Written(2))
        ));
        assert!(
            matches!(a_second.unwrap().poll(), Some(TapWriteStatus::Written(2))),
            "initiating OTA client must not be self-blocked by 0xF4 quiet period"
        );
        assert!(
            matches!(b_other.unwrap().poll(), Some(TapWriteStatus::NotWritten)),
            "other clients must stay deferred while OTA quiet period is active"
        );
        assert!(matches!(
            fw_reply.unwrap().try_recv(),
            Err(std::sync::mpsc::TryRecvError::Disconnected)
        ));
        assert!(writes.iter().any(|w| w.as_slice() == [0xaa, 1]));
        assert!(writes.iter().any(|w| w.as_slice() == [0xaa, 2]));
        assert!(!writes.iter().any(|w| w.as_slice() == [0xbb, 1]));
        assert!(!writes.iter().any(|w| w.first() == Some(&0xf0)));
    }

    #[cfg(feature = "legacy-ext")]
    #[test]
    fn firmware_routes_register_only_for_writable_slimenrf_receivers() {
        struct RoleDevice<'a> {
            ids: (u16, u16),
            serial: &'a str,
            product: Option<&'a str>,
            input_only: bool,
            reads: u8,
            engine: &'a CoreHandle,
            observed_support: &'a std::cell::Cell<Option<bool>>,
        }

        impl HidDeviceTransport for RoleDevice<'_> {
            fn read_report(
                &mut self,
                buf: &mut [u8; HID_REPORT_SIZE],
                _: Duration,
            ) -> io::Result<usize> {
                self.reads += 1;
                if self.reads == 1 {
                    buf.fill(254);
                    buf[..8].copy_from_slice(&[255, 1, 1, 2, 3, 4, 5, 6]);
                    return Ok(buf.len());
                }
                self.observed_support
                    .set(Some(self.engine.supports_hid_firmware(self.serial)));
                Ok(0)
            }

            fn write_report(&mut self, buf: &[u8]) -> io::Result<usize> {
                if self.input_only {
                    Err(io::ErrorKind::Unsupported.into())
                } else {
                    Ok(buf.len())
                }
            }

            fn usb_ids(&self) -> Option<(u16, u16)> {
                Some(self.ids)
            }

            fn serial_number(&self) -> Option<&str> {
                Some(self.serial)
            }

            fn product_string(&self) -> Option<&str> {
                self.product
            }
        }

        let cases = [
            ((0x1209, 0x7690), None, false, true),
            ((0x1209, 0x7691), None, false, true),
            ((0x1209, 0x7693), None, false, true),
            (
                (0x1209, 0x7692),
                Some("SlimeNRF Receiver Custom"),
                false,
                true,
            ),
            (
                (0x1209, 0x7692),
                Some("SlimeNRF Tracker nRF52840 Dongle"),
                false,
                false,
            ),
            ((0x1209, 0x7692), None, false, false),
            ((0x1209, 0x7690), None, true, false),
            ((0x4E76, 0xD200), None, false, false),
        ];

        for (index, (ids, product, input_only, expected)) in cases.into_iter().enumerate() {
            let server = TestServer::new();
            let engine = server.handle();
            let runtime = HidReceiverLoop::new(&server);
            #[cfg(all(feature = "legacy", feature = "v3"))]
            let runtime = runtime.with_legacy_negotiation_grace(Duration::ZERO);
            let serial = format!("fw-role-{index}");
            let observed = std::cell::Cell::new(None);
            let device = RoleDevice {
                ids,
                serial: &serial,
                product,
                input_only,
                reads: 0,
                engine,
                observed_support: &observed,
            };
            runtime.run(device, || observed.get().is_some()).unwrap();
            assert_eq!(
                observed.get(),
                Some(expected),
                "unexpected firmware route registration for ids={ids:04X?} product={product:?} input_only={input_only}"
            );
        }
    }
}
