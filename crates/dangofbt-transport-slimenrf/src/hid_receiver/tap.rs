//! Raw HID forwarding: subscribers receive input reports untouched, and queued
//! output reports are written by the thread that owns the receiver. No report
//! byte is interpreted here; a subscriber states which bytes it wants.

use std::collections::{BTreeMap, VecDeque};
use std::fmt;
use std::io;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, TryRecvError};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use dangofbt_domain::MonoTime;
use dangofbt_host_core::Control;
pub use dangofbt_host_core::HidTapWriteStatus as TapWriteStatus;
use dangofbt_host_core::{
    HID_TAP_REPORT_SIZE, HidTapBridge, HidTapByteTest, HidTapDevice, HidTapError, HidTapReport,
    HidTapSubscription, HidTapWrite,
};
use dangofbt_protocol::hid::{HID_REPORT_SIZE, RCV_HID_OP_TRACKER_EVENTS, RCV_HID_TYPE_CMD};

use super::HidDeviceTransport;

/// Maximum output report length accepted from raw forwarding: either a pure
/// 64-byte USB payload or a leading Report ID `0x00` followed by 64 payload bytes.
const MAX_OUTPUT_REPORT_SIZE: usize = HID_REPORT_SIZE + 1;
/// Reports one subscriber may have waiting. A subscriber that falls behind loses
/// reports instead of slowing the receiver thread.
const SUBSCRIBER_CAPACITY: usize = 256;
/// Output reports one receiver may have waiting to be written.
const OUTPUT_CAPACITY: usize = 64;
/// Maximum output reports one receiver poll writes, keeping tracking reads bounded.
const MAX_WRITES_PER_POLL: usize = 1;
/// Subscriptions open at once, across every receiver and consumer.
const MAX_SUBSCRIPTIONS: usize = 256;
/// Seconds of its own rate a paced subscription may save up for a burst.
const BURST_SECONDS: u64 = 2;

/// One byte test picking the input reports a subscription receives.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ByteMatch {
    /// Zero-based offset of the byte inside the input report.
    pub offset: usize,
    /// Bits of that byte which must equal `value`.
    pub mask: u8,
    /// Required value of the selected bits.
    pub value: u8,
}

impl ByteMatch {
    /// Matches the whole byte at `offset` against `value`.
    pub const fn at(offset: usize, value: u8) -> Self {
        Self {
            offset,
            mask: u8::MAX,
            value,
        }
    }

    fn matches(self, report: &[u8]) -> bool {
        report
            .get(self.offset)
            .is_some_and(|byte| byte & self.mask == self.value)
    }
}

/// Which input reports a subscription receives.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ReportFilter {
    /// Tests an input report must pass.
    pub tests: Vec<ByteMatch>,
    /// Reports per second delivered at most; `None` delivers every match.
    pub max_per_second: Option<u32>,
}

impl ReportFilter {
    /// Whether `report` passes every test.
    #[must_use]
    pub fn matches(&self, report: &[u8]) -> bool {
        self.tests.iter().all(|test| test.matches(report))
    }
}

/// Why a tap call did not take effect.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TapError {
    /// No open receiver has this USB serial number.
    DeviceClosed,
    /// The receiver's output queue is full.
    OutputFull,
    /// The report is empty or longer than the transport writes.
    InvalidReport,
    /// The filter asks for zero reports per second.
    InvalidRate,
    /// Too many subscriptions are open at once.
    TooManySubscriptions,
}

impl fmt::Display for TapError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DeviceClosed => f.write_str("no open HID receiver has this serial number"),
            Self::OutputFull => f.write_str("the HID receiver's output queue is full"),
            Self::InvalidReport => {
                f.write_str("the HID report is empty, too long, or touches a host-reserved command")
            }
            Self::InvalidRate => f.write_str("the HID report rate must be at least 1 per second"),
            Self::TooManySubscriptions => f.write_str("too many HID subscriptions are open"),
        }
    }
}

impl std::error::Error for TapError {}

/// The pending outcome of one queued output report.
#[derive(Debug)]
#[must_use]
pub struct TapWrite {
    outcome: Receiver<io::Result<usize>>,
    cancelled: Arc<AtomicBool>,
}

impl TapWrite {
    fn finish(result: io::Result<usize>) -> TapWriteStatus {
        match result {
            Ok(written) => TapWriteStatus::Written(u32::try_from(written).unwrap_or(u32::MAX)),
            Err(error) => TapWriteStatus::Failed(error.raw_os_error()),
        }
    }

    /// Reads the outcome without waiting. `None` while the report is still queued.
    #[must_use]
    pub fn poll(&mut self) -> Option<TapWriteStatus> {
        match self.outcome.try_recv() {
            Ok(result) => Some(Self::finish(result)),
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) => Some(TapWriteStatus::NotWritten),
        }
    }

    /// Marks the queued report cancelled so the receiver thread skips it if it
    /// has not been written yet.
    pub fn cancel(&mut self) {
        self.cancelled.store(true, Ordering::Release);
    }

    /// Waits up to `timeout` for the outcome. `None` if it timed out; the queued
    /// report is marked cancelled so the receiver thread skips it if it has not
    /// been written yet.
    #[must_use]
    pub fn wait(self, timeout: Duration) -> Option<TapWriteStatus> {
        match self.outcome.recv_timeout(timeout) {
            Ok(result) => Some(Self::finish(result)),
            Err(RecvTimeoutError::Timeout) => {
                self.cancelled.store(true, Ordering::Release);
                None
            }
            Err(RecvTimeoutError::Disconnected) => Some(TapWriteStatus::NotWritten),
        }
    }
}

/// Token bucket pacing one subscription. Credit is kept in report-milliseconds
/// so refill stays in integers.
#[derive(Debug)]
struct Pace {
    per_second: u32,
    capacity: u64,
    credit: u64,
    last_ms: Option<u64>,
}

impl Pace {
    fn new(per_second: u32) -> Self {
        let capacity = u64::from(per_second) * 1000 * BURST_SECONDS;
        Self {
            per_second,
            capacity,
            credit: capacity,
            last_ms: None,
        }
    }

    fn allow(&mut self, now_ms: u64) -> bool {
        if let Some(last_ms) = self.last_ms {
            let elapsed = now_ms.saturating_sub(last_ms);
            self.credit = (self.credit + elapsed * u64::from(self.per_second)).min(self.capacity);
        }
        self.last_ms = Some(now_ms);
        if self.credit >= 1000 {
            self.credit -= 1000;
            return true;
        }
        false
    }
}

/// One slot of a subscriber's report ring.
#[derive(Debug, Clone, Copy)]
struct Slot {
    len: u8,
    at_ms: u64,
    lost: u64,
    bytes: [u8; HID_REPORT_SIZE],
}

/// Fixed-capacity ring the receiver thread fills, with the subscription's
/// pacing state. Filling it never allocates.
#[derive(Debug)]
struct Ring {
    slots: Box<[Slot]>,
    /// Position of the oldest report.
    head: usize,
    len: usize,
    /// Reports skipped since the last one stored.
    lost: u64,
    pace: Option<Pace>,
}

impl Ring {
    fn new(pace: Option<Pace>) -> Self {
        Self {
            pace,
            lost: 0,
            slots: (0..SUBSCRIBER_CAPACITY)
                .map(|_| Slot {
                    len: 0,
                    at_ms: 0,
                    lost: 0,
                    bytes: [0; HID_REPORT_SIZE],
                })
                .collect(),
            head: 0,
            len: 0,
        }
    }

    /// Stores the report. A paced or full ring skips it and returns `false`.
    fn deliver(&mut self, report: &[u8], at_ms: u64) -> bool {
        if self.pace.as_mut().is_some_and(|pace| !pace.allow(at_ms)) || self.len == self.slots.len()
        {
            self.skip();
            return false;
        }
        let at = (self.head + self.len) % self.slots.len();
        let slot = &mut self.slots[at];
        slot.bytes[..report.len()].copy_from_slice(report);
        slot.len = report.len() as u8;
        slot.at_ms = at_ms;
        slot.lost = std::mem::take(&mut self.lost);
        self.len += 1;
        true
    }

    fn skip(&mut self) {
        self.lost = self.lost.saturating_add(1);
    }

    fn pop(&mut self, buf: &mut [u8; HID_REPORT_SIZE]) -> Option<HidTapReport> {
        if self.len == 0 {
            return None;
        }
        let slot = &self.slots[self.head];
        let len = usize::from(slot.len);
        buf[..len].copy_from_slice(&slot.bytes[..len]);
        let report = HidTapReport {
            len: slot.len,
            at_ms: slot.at_ms,
            lost: slot.lost,
        };
        self.head = (self.head + 1) % self.slots.len();
        self.len -= 1;
        Some(report)
    }
}

#[derive(Debug)]
struct Subscriber {
    filter: ReportFilter,
    /// Allocated once, at subscription; the receiver thread only copies into it.
    ring: Mutex<Ring>,
}

/// Identifies one output-report sender (such as an IPC client) so OTA quiet
/// periods can keep its own session writes unblocked while deferring others.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TapOwner(u64);

/// Which queued tap output writes may be sent on a receiver poll.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(
    not(any(feature = "legacy-ext", test)),
    allow(
        dead_code,
        reason = "only the legacy-ext firmware gate uses non-trivial write gates"
    )
)]
pub(super) enum WriteGate {
    /// Normal operation: write the oldest queued report from any sender.
    AllowAll,
    /// OTA session owned by one sender: allow its reports without head-of-line
    /// blocking behind other senders, and defer everyone else.
    AllowOwner(TapOwner),
    /// Active internal firmware query or unowned OTA: defer all tap writes.
    DeferAll,
}

#[derive(Debug)]
struct PendingWrite {
    owner: Option<TapOwner>,
    report: [u8; HID_REPORT_SIZE],
    len: u8,
    done: mpsc::Sender<io::Result<usize>>,
    cancelled: Arc<AtomicBool>,
    waking: bool,
}

impl PendingWrite {
    fn payload(&self) -> &[u8] {
        &self.report[..usize::from(self.len)]
    }
}

#[derive(Debug)]
struct DeviceState {
    info: Mutex<HidTapDevice>,
    subscribers: Mutex<Vec<Arc<Subscriber>>>,
    output: Mutex<VecDeque<PendingWrite>>,
    /// Set when the receiver closed; nothing more arrives or is written.
    closed: AtomicBool,
    /// Fast check that lets the receiver thread skip the locks while nobody listens.
    subscribed: AtomicUsize,
    /// Subscriptions whose consumer sleeps until woken.
    waking: AtomicUsize,
    queued: AtomicUsize,
}

#[derive(Debug, Default)]
struct Registry {
    devices: Mutex<BTreeMap<Arc<str>, Arc<DeviceState>>>,
    subscriptions: AtomicUsize,
    next_owner: AtomicU64,
}

/// Raw HID forwarding shared by the receiver threads and plugin hosts. Clones
/// are cheap and see the same receivers.
#[derive(Debug, Clone, Default)]
pub struct HidTap(Arc<Registry>);

/// Returns true when a normalized pure USB output payload attempts to overwrite
/// the host's sole legacy tracking-event subscription (`0xFE` command with
/// `seq` then `0xE0` op).
fn touches_host_event_subscription(payload: &[u8]) -> bool {
    matches!(
        payload,
        [RCV_HID_TYPE_CMD, _, RCV_HID_OP_TRACKER_EVENTS, ..]
    )
}

/// Normalizes one raw forwarded output report to the pure USB payload that
/// [`HidDeviceTransport::write_report`] writes. A 65-byte report is accepted
/// when its first byte is the optional Report ID `0x00`.
fn output_payload(report: &[u8]) -> Option<&[u8]> {
    if report.is_empty() || report.len() > MAX_OUTPUT_REPORT_SIZE {
        return None;
    }
    let payload = if report.len() == MAX_OUTPUT_REPORT_SIZE {
        report.strip_prefix(&[0x00])?
    } else {
        report
    };
    (!payload.is_empty()).then_some(payload)
}

impl HidTap {
    /// Lists the open receivers, sorted by USB serial number.
    #[must_use]
    pub fn devices(&self) -> Vec<HidTapDevice> {
        self.registry()
            .values()
            .map(|state| state.info.lock().expect("HID tap device poisoned").clone())
            .collect()
    }

    /// Subscribes to the input reports of one open receiver that pass `filter`.
    /// Reports are read with [`TapSubscription::pop`]; the subscription ends
    /// with the receiver.
    ///
    /// # Errors
    ///
    /// Returns [`TapError::DeviceClosed`] when no open receiver has `serial`.
    pub fn subscribe(
        &self,
        serial: &str,
        filter: ReportFilter,
    ) -> Result<TapSubscription, TapError> {
        self.subscribe_inner(serial, filter, false)
    }

    fn subscribe_inner(
        &self,
        serial: &str,
        filter: ReportFilter,
        waking: bool,
    ) -> Result<TapSubscription, TapError> {
        if filter.max_per_second == Some(0) {
            return Err(TapError::InvalidRate);
        }
        // The registry lock keeps the limit exact for concurrent subscriptions;
        // the receiver thread never takes it.
        let devices = self.registry();
        if self.0.subscriptions.load(Ordering::Relaxed) >= MAX_SUBSCRIPTIONS {
            return Err(TapError::TooManySubscriptions);
        }
        let state = devices.get(serial).cloned().ok_or(TapError::DeviceClosed)?;
        let subscriber = Arc::new(Subscriber {
            ring: Mutex::new(Ring::new(filter.max_per_second.map(Pace::new))),
            filter,
        });
        // Counted before it is listed, so the receiver thread never skips a
        // listed subscription or delivers to it unwoken.
        state.subscribed.fetch_add(1, Ordering::Relaxed);
        if waking {
            state.waking.fetch_add(1, Ordering::Relaxed);
        }
        state
            .subscribers
            .lock()
            .expect("HID tap subscribers poisoned")
            .push(Arc::clone(&subscriber));
        self.0.subscriptions.fetch_add(1, Ordering::Relaxed);
        drop(devices);
        let serial = Arc::clone(&state.info.lock().expect("HID tap device poisoned").serial);
        Ok(TapSubscription {
            serial,
            state,
            subscriber,
            registry: Arc::clone(&self.0),
            waking,
        })
    }

    /// Allocates a distinct sender identity for correlating OTA sessions.
    #[must_use]
    pub fn alloc_owner(&self) -> TapOwner {
        TapOwner(self.0.next_owner.fetch_add(1, Ordering::Relaxed) + 1)
    }

    /// Queues one output report for the receiver's own thread to write. The
    /// bytes go to the device as given; [`TapWrite`] carries how the write ended.
    ///
    /// # Errors
    ///
    /// Returns [`TapError::DeviceClosed`], [`TapError::OutputFull`] or
    /// [`TapError::InvalidReport`].
    pub fn send(&self, serial: &str, report: &[u8]) -> Result<TapWrite, TapError> {
        self.send_inner(None, serial, report, false)
    }

    /// As [`HidTap::send`], tagging the write with `owner` so an active OTA
    /// session triggered by that sender is not self-blocked by the quiet period.
    ///
    /// # Errors
    ///
    /// Returns [`TapError::DeviceClosed`], [`TapError::OutputFull`] or
    /// [`TapError::InvalidReport`].
    pub fn send_as(
        &self,
        owner: TapOwner,
        serial: &str,
        report: &[u8],
    ) -> Result<TapWrite, TapError> {
        self.send_inner(Some(owner), serial, report, false)
    }

    fn send_inner(
        &self,
        owner: Option<TapOwner>,
        serial: &str,
        report: &[u8],
        waking: bool,
    ) -> Result<TapWrite, TapError> {
        let Some(payload) = output_payload(report) else {
            return Err(TapError::InvalidReport);
        };
        if touches_host_event_subscription(payload) {
            return Err(TapError::InvalidReport);
        }
        let state = self
            .registry()
            .get(serial)
            .cloned()
            .ok_or(TapError::DeviceClosed)?;
        let (done, outcome) = mpsc::channel();
        let cancelled = Arc::new(AtomicBool::new(false));
        let mut stored = [0u8; HID_REPORT_SIZE];
        stored[..payload.len()].copy_from_slice(payload);
        let mut output = state.output.lock().expect("HID tap output poisoned");
        // Check closed under the output lock so a concurrent Client::drop cannot
        // clear the queue before this write is pushed.
        if state.closed.load(Ordering::Acquire) {
            return Err(TapError::DeviceClosed);
        }
        if output.len() >= OUTPUT_CAPACITY {
            output.retain(|pending| !pending.cancelled.load(Ordering::Acquire));
            state.queued.store(output.len(), Ordering::Relaxed);
            if output.len() >= OUTPUT_CAPACITY {
                return Err(TapError::OutputFull);
            }
        }
        output.push_back(PendingWrite {
            owner,
            report: stored,
            len: payload.len() as u8,
            done,
            cancelled: Arc::clone(&cancelled),
            waking,
        });
        state.queued.fetch_add(1, Ordering::Relaxed);
        drop(output);
        Ok(TapWrite { outcome, cancelled })
    }

    /// Opens the forwarding state of a receiver. `None` when it is already attached.
    /// `wake` rouses the desktop IPC loop for a waking subscription or write.
    pub(super) fn attach(
        &self,
        device: HidTapDevice,
        wake: Option<Arc<Control>>,
        input_only: bool,
    ) -> Option<Client> {
        let serial = Arc::clone(&device.serial);
        let mut devices = self.registry();
        if devices.contains_key(&serial) {
            return None;
        }
        let state = Arc::new(DeviceState {
            info: Mutex::new(device),
            subscribers: Mutex::new(Vec::new()),
            output: Mutex::new(VecDeque::new()),
            closed: AtomicBool::new(false),
            subscribed: AtomicUsize::new(0),
            waking: AtomicUsize::new(0),
            queued: AtomicUsize::new(0),
        });
        devices.insert(Arc::clone(&serial), Arc::clone(&state));
        Some(Client {
            serial,
            state,
            registry: Arc::clone(&self.0),
            wake,
            input_only,
            last_write: None,
        })
    }

    fn registry(&self) -> MutexGuard<'_, BTreeMap<Arc<str>, Arc<DeviceState>>> {
        self.0.devices.lock().expect("HID tap registry poisoned")
    }
}

/// One subscription. Dropping it stops delivery.
#[derive(Debug)]
#[must_use]
pub struct TapSubscription {
    serial: Arc<str>,
    state: Arc<DeviceState>,
    subscriber: Arc<Subscriber>,
    registry: Arc<Registry>,
    waking: bool,
}

impl TapSubscription {
    /// The USB serial number of the subscribed receiver.
    #[must_use]
    pub fn serial(&self) -> &str {
        &self.serial
    }

    /// Copies the oldest waiting report into `buf` and describes it. Reading
    /// past the end returns `None`; [`TapSubscription::is_ended`] tells whether
    /// more can still arrive.
    pub fn pop(&mut self, buf: &mut [u8; HID_REPORT_SIZE]) -> Option<HidTapReport> {
        self.subscriber
            .ring
            .lock()
            .expect("HID tap ring poisoned")
            .pop(buf)
    }

    /// Whether at least one buffered input report is waiting to be popped.
    #[must_use]
    pub fn has_pending(&self) -> bool {
        self.subscriber
            .ring
            .lock()
            .expect("HID tap ring poisoned")
            .len
            != 0
    }

    /// Whether the receiver closed and this subscription has nothing left to read.
    #[must_use]
    pub fn is_ended(&self) -> bool {
        self.state.closed.load(Ordering::Acquire)
            && self
                .subscriber
                .ring
                .lock()
                .expect("HID tap ring poisoned")
                .len
                == 0
    }

    /// Takes any unreported dropped-report count when closing a subscription,
    /// including unread buffered reports and losses already attached to them.
    #[must_use]
    pub fn drain_lost(&self) -> u64 {
        let mut ring = self.subscriber.ring.lock().expect("HID tap ring poisoned");
        let mut lost = std::mem::take(&mut ring.lost);
        while ring.len > 0 {
            let slot = &ring.slots[ring.head];
            lost = lost.saturating_add(slot.lost).saturating_add(1);
            ring.head = (ring.head + 1) % ring.slots.len();
            ring.len -= 1;
        }
        lost
    }
}

impl Drop for TapSubscription {
    fn drop(&mut self) {
        self.state
            .subscribers
            .lock()
            .expect("HID tap subscribers poisoned")
            .retain(|other| !Arc::ptr_eq(other, &self.subscriber));
        self.state.subscribed.fetch_sub(1, Ordering::Relaxed);
        self.registry.subscriptions.fetch_sub(1, Ordering::Relaxed);
        if self.waking {
            self.state.waking.fetch_sub(1, Ordering::Relaxed);
        }
    }
}

impl HidTapSubscription for TapSubscription {
    fn pop(&mut self, buf: &mut [u8; HID_TAP_REPORT_SIZE]) -> Option<HidTapReport> {
        TapSubscription::pop(self, buf)
    }

    fn has_pending(&self) -> bool {
        TapSubscription::has_pending(self)
    }

    fn is_ended(&self) -> bool {
        TapSubscription::is_ended(self)
    }

    fn drain_lost(&self) -> u64 {
        TapSubscription::drain_lost(self)
    }

    fn serial(&self) -> &str {
        TapSubscription::serial(self)
    }
}

impl HidTapWrite for TapWrite {
    fn poll(&mut self) -> Option<TapWriteStatus> {
        TapWrite::poll(self)
    }

    fn cancel(&mut self) {
        TapWrite::cancel(self);
    }

    fn wait(self: Box<Self>, timeout: Duration) -> Option<TapWriteStatus> {
        TapWrite::wait(*self, timeout)
    }
}

impl HidTapBridge for HidTap {
    fn devices(&self) -> Vec<HidTapDevice> {
        HidTap::devices(self)
    }

    fn alloc_owner(&self) -> u64 {
        HidTap::alloc_owner(self).0
    }

    fn subscribe(
        &self,
        serial: &str,
        tests: &[HidTapByteTest],
        waking: bool,
    ) -> Result<Box<dyn HidTapSubscription>, HidTapError> {
        let filter = ReportFilter {
            tests: tests
                .iter()
                .map(|test| ByteMatch {
                    offset: usize::from(test.offset),
                    mask: test.mask,
                    value: test.value,
                })
                .collect(),
            max_per_second: None,
        };
        self.subscribe_inner(serial, filter, waking)
            .map(|subscription| Box::new(subscription) as Box<dyn HidTapSubscription>)
            .map_err(|error| match error {
                TapError::DeviceClosed => HidTapError::DeviceClosed,
                TapError::OutputFull => HidTapError::OutputFull,
                TapError::InvalidReport | TapError::InvalidRate => HidTapError::InvalidReport,
                TapError::TooManySubscriptions => HidTapError::TooManySubscriptions,
            })
    }

    fn send_as(
        &self,
        owner: u64,
        serial: &str,
        report: &[u8],
        waking: bool,
    ) -> Result<Box<dyn HidTapWrite>, HidTapError> {
        self.send_inner(Some(TapOwner(owner)), serial, report, waking)
            .map(|write| Box::new(write) as Box<dyn HidTapWrite>)
            .map_err(|error| match error {
                TapError::DeviceClosed => HidTapError::DeviceClosed,
                TapError::OutputFull => HidTapError::OutputFull,
                TapError::InvalidReport | TapError::InvalidRate => HidTapError::InvalidReport,
                TapError::TooManySubscriptions => HidTapError::TooManySubscriptions,
            })
    }
}

/// The receiver thread's view of one open receiver: it fans input reports out
/// and writes the queued output reports.
#[derive(Debug)]
pub(super) struct Client {
    serial: Arc<str>,
    state: Arc<DeviceState>,
    registry: Arc<Registry>,
    wake: Option<Arc<Control>>,
    input_only: bool,
    last_write: Option<(Option<TapOwner>, MonoTime)>,
}

impl Client {
    /// Owner and time of the most recent tap output report successfully written.
    #[cfg(any(feature = "legacy-ext", test))]
    pub(super) const fn last_write(&self) -> Option<(Option<TapOwner>, MonoTime)> {
        self.last_write
    }

    /// Records the dongle ID the receiver announced to the engine.
    pub(super) fn set_dongle(&self, dongle: &str) {
        self.state
            .info
            .lock()
            .expect("HID tap device poisoned")
            .dongle = Some(Arc::from(dongle));
    }

    /// Records the HID protocol generation once detected from the first report.
    pub(super) fn set_protocol(&self, protocol: u8) {
        self.state
            .info
            .lock()
            .expect("HID tap device poisoned")
            .protocol = protocol;
    }

    /// Hands `report` to matching subscribers without writing output reports.
    pub(super) fn deliver(&mut self, report: &[u8], at: MonoTime) {
        if !report.is_empty() && self.state.subscribed.load(Ordering::Relaxed) != 0 {
            self.forward(report, at);
        }
    }

    /// Hands `report` to matching subscribers, then writes queued output reports.
    #[cfg(test)]
    pub(super) fn poll(
        &mut self,
        device: &mut impl HidDeviceTransport,
        report: &[u8],
        at: MonoTime,
    ) {
        self.poll_with_writes(device, report, at, WriteGate::AllowAll);
    }

    /// Hands `report` to matching subscribers, and writes queued output reports
    /// permitted by `write_gate`.
    #[cfg(test)]
    pub(super) fn poll_with_writes(
        &mut self,
        device: &mut impl HidDeviceTransport,
        report: &[u8],
        at: MonoTime,
        write_gate: WriteGate,
    ) {
        self.deliver(report, at);
        self.poll_writes(device, at, write_gate);
    }

    /// Writes queued output reports permitted by `write_gate`.
    pub(super) fn poll_writes(
        &mut self,
        device: &mut impl HidDeviceTransport,
        at: MonoTime,
        write_gate: WriteGate,
    ) {
        if self.input_only {
            if self.state.queued.load(Ordering::Relaxed) == 0 {
                return;
            }
            let mut wake_ipc = false;
            while let Some(pending) = self.pop_next_write(WriteGate::AllowAll) {
                wake_ipc |= pending.waking;
                let _ = pending.done.send(Err(io::ErrorKind::Unsupported.into()));
            }
            if wake_ipc && let Some(control) = &self.wake {
                control.wake_desktop_ipc_for_hid();
            }
            return;
        }
        if matches!(write_gate, WriteGate::DeferAll) {
            return;
        }
        // Only the thread that owns the receiver writes, so forwarded output
        // never races the tracking traffic it sends. Bound hardware writes per
        // poll so sustained output bursts cannot starve tracking reads.
        let mut writes = 0;
        let mut wake_ipc = false;
        while writes < MAX_WRITES_PER_POLL && self.state.queued.load(Ordering::Relaxed) != 0 {
            let Some(pending) = self.pop_next_write(write_gate) else {
                break;
            };
            writes += 1;
            // A rejected report ends this receiver connection no more than the
            // next tracking write would; its sender learns the outcome.
            let result = device.write_report(pending.payload());
            if result.is_ok() {
                self.last_write = Some((pending.owner, at));
            }
            wake_ipc |= pending.waking;
            let _ = pending.done.send(result);
        }
        if wake_ipc && let Some(control) = &self.wake {
            control.wake_desktop_ipc_for_hid();
        }
    }

    fn pop_next_write(&self, write_gate: WriteGate) -> Option<PendingWrite> {
        let mut output = self.state.output.lock().expect("HID tap output poisoned");
        let mut idx = 0;
        while idx < output.len() {
            if output[idx].cancelled.load(Ordering::Acquire) {
                output.remove(idx);
                self.state.queued.fetch_sub(1, Ordering::Relaxed);
                continue;
            }
            let allowed = match write_gate {
                WriteGate::AllowAll => true,
                WriteGate::AllowOwner(owner) => output[idx].owner == Some(owner),
                WriteGate::DeferAll => false,
            };
            if allowed {
                let pending = output.remove(idx);
                self.state.queued.fetch_sub(1, Ordering::Relaxed);
                return pending;
            }
            idx += 1;
        }
        None
    }

    fn forward(&mut self, report: &[u8], at: MonoTime) {
        let at_ms = u64::try_from(at.as_duration().as_millis()).unwrap_or(u64::MAX);
        let subscribers = self
            .state
            .subscribers
            .lock()
            .expect("HID tap subscribers poisoned");
        let mut delivered = false;
        for subscriber in subscribers.iter() {
            if subscriber.filter.matches(report) {
                delivered |= subscriber
                    .ring
                    .lock()
                    .expect("HID tap ring poisoned")
                    .deliver(report, at_ms);
            }
        }
        drop(subscribers);
        if delivered
            && self.state.waking.load(Ordering::Relaxed) != 0
            && let Some(control) = &self.wake
        {
            control.wake_desktop_ipc_for_hid();
        }
    }
}

impl Drop for Client {
    fn drop(&mut self) {
        // Flip closed and clear queued writes under the same lock as send()
        // so no sender can enqueue an orphaned write after drop() runs.
        let mut output = self.state.output.lock().expect("HID tap output poisoned");
        let had_waking_writes = output.iter().any(|pending| pending.waking);
        self.state.closed.store(true, Ordering::Release);
        output.clear();
        self.state.queued.store(0, Ordering::Relaxed);
        drop(output);
        self.registry
            .devices
            .lock()
            .expect("HID tap registry poisoned")
            .remove(&self.serial);
        if (had_waking_writes || self.state.waking.load(Ordering::Relaxed) != 0)
            && let Some(control) = &self.wake
        {
            control.wake_desktop_ipc_for_hid();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    const SERIAL: &str = "tap-receiver";

    /// A receiver whose writes can be made to fail, as a detached device does.
    #[derive(Debug, Default)]
    struct MockDevice {
        writes: Vec<Vec<u8>>,
        reject_writes: bool,
    }

    impl HidDeviceTransport for MockDevice {
        fn read_report(
            &mut self,
            _buf: &mut [u8; HID_REPORT_SIZE],
            _timeout: Duration,
        ) -> io::Result<usize> {
            Ok(0)
        }

        fn write_report(&mut self, buf: &[u8]) -> io::Result<usize> {
            if self.reject_writes {
                return Err(io::Error::other("device detached"));
            }
            self.writes.push(buf.to_vec());
            Ok(buf.len())
        }

        fn serial_number(&self) -> Option<&str> {
            Some(SERIAL)
        }
    }

    fn device() -> HidTapDevice {
        HidTapDevice {
            serial: Arc::from(SERIAL),
            dongle: None,
            vendor_id: Some(0x1209),
            product_id: Some(0x7690),
            protocol: 2,
        }
    }

    fn only(tests: Vec<ByteMatch>) -> ReportFilter {
        ReportFilter {
            tests,
            max_per_second: None,
        }
    }

    fn at_ms(ms: u64) -> MonoTime {
        MonoTime::from_elapsed(Duration::from_millis(ms))
    }

    /// Reports waiting in `subscription`, as (bytes, arrival, skipped) tuples.
    fn drained(subscription: &mut TapSubscription) -> Vec<(Vec<u8>, u64, u64)> {
        let mut buf = [0; HID_REPORT_SIZE];
        let mut out = Vec::new();
        while let Some(report) = subscription.pop(&mut buf) {
            out.push((report.bytes(&buf).to_vec(), report.at_ms, report.lost));
        }
        out
    }

    #[test]
    fn subscriber_receives_only_matching_reports_untouched() {
        let tap = HidTap::default();
        let mut client = tap.attach(device(), None, false).unwrap();
        let mut device = MockDevice::default();
        let mut subscription = tap
            .subscribe(SERIAL, only(vec![ByteMatch::at(0, 0xee)]))
            .unwrap();

        client.poll(&mut device, &[0xee, 1, 2, 3], at_ms(1500));
        client.poll(&mut device, &[0x03, 9, 9], at_ms(1501));
        client.poll(&mut device, &[], at_ms(1502));

        assert_eq!(
            drained(&mut subscription),
            vec![(vec![0xee, 1, 2, 3], 1500, 0)]
        );
        assert!(!subscription.is_ended());
        assert!(device.writes.is_empty());
    }

    #[test]
    fn mask_tests_compare_selected_bits() {
        let filter = only(vec![ByteMatch {
            offset: 1,
            mask: 0b1111_0000,
            value: 0xf0,
        }]);
        assert!(filter.matches(&[0, 0xf3]));
        assert!(filter.matches(&[0, 0xff, 9]));
        assert!(!filter.matches(&[0, 0x3f]));
        assert!(!filter.matches(&[0]));
    }

    #[test]
    fn slow_subscriber_loses_reports_instead_of_stalling() {
        let tap = HidTap::default();
        let mut client = tap.attach(device(), None, false).unwrap();
        let mut device = MockDevice::default();
        let mut every = tap.subscribe(SERIAL, ReportFilter::default()).unwrap();
        let mut other = tap
            .subscribe(SERIAL, only(vec![ByteMatch::at(0, 0xdd)]))
            .unwrap();

        // One more report than the queue holds; the last one cannot be delivered.
        for _ in 0..=SUBSCRIBER_CAPACITY {
            client.poll(&mut device, &[0xee; 8], MonoTime::ZERO);
        }

        let delivered = drained(&mut every);
        assert_eq!(delivered.len(), SUBSCRIBER_CAPACITY);
        assert_eq!(delivered.iter().map(|(_, _, lost)| lost).sum::<u64>(), 0);
        client.poll(&mut device, &[0xee; 8], MonoTime::ZERO);
        assert_eq!(drained(&mut every), vec![(vec![0xee; 8], 0, 1)]);
        assert!(drained(&mut other).is_empty());
    }

    #[test]
    fn paced_subscription_delivers_its_rate_and_counts_the_rest() {
        let tap = HidTap::default();
        let mut client = tap.attach(device(), None, false).unwrap();
        let mut device = MockDevice::default();
        let mut paced = tap
            .subscribe(
                SERIAL,
                ReportFilter {
                    max_per_second: Some(50),
                    ..ReportFilter::default()
                },
            )
            .unwrap();
        // A full 64-byte report exercises the widest slot copy.
        let report = [0xee; HID_REPORT_SIZE];

        // The burst holds two seconds of the rate.
        for _ in 0..150 {
            client.poll(&mut device, &report, MonoTime::ZERO);
        }
        let delivered = drained(&mut paced);
        assert_eq!(delivered.len(), 100);
        assert_eq!(delivered.iter().map(|(_, _, lost)| lost).sum::<u64>(), 0);

        // 20 ms refill one report; a second in the same instant is paced away.
        client.poll(&mut device, &report, at_ms(20));
        client.poll(&mut device, &report, at_ms(40));
        client.poll(&mut device, &report, at_ms(40));
        client.poll(&mut device, &report, at_ms(60));
        assert_eq!(
            drained(&mut paced)
                .into_iter()
                .map(|(bytes, at, lost)| (bytes.len(), at, lost))
                .collect::<Vec<_>>(),
            vec![
                (HID_REPORT_SIZE, 20, 50),
                (HID_REPORT_SIZE, 40, 0),
                (HID_REPORT_SIZE, 60, 1),
            ]
        );
        assert_eq!(
            tap.subscribe(
                SERIAL,
                ReportFilter {
                    max_per_second: Some(0),
                    ..ReportFilter::default()
                },
            )
            .err(),
            Some(TapError::InvalidRate)
        );
    }

    #[test]
    fn queued_output_is_written_in_order_and_reports_how() {
        let tap = HidTap::default();
        let mut client = tap.attach(device(), None, false).unwrap();
        let mut device = MockDevice::default();

        let mut first = tap.send(SERIAL, &[0, 0xf0, 3]).unwrap();
        let second = tap.send(SERIAL, &[0, 0xf0, 0xfe]).unwrap();
        assert!(
            device.writes.is_empty(),
            "the caller never writes to the device"
        );
        assert!(first.poll().is_none(), "nothing is written before the poll");

        client.poll(&mut device, &[], MonoTime::ZERO);
        assert_eq!(
            device.writes,
            vec![vec![0, 0xf0, 3]],
            "at most MAX_WRITES_PER_POLL report per receiver poll"
        );
        assert!(matches!(
            first.wait(Duration::ZERO),
            Some(TapWriteStatus::Written(3))
        ));
        client.poll(&mut device, &[], MonoTime::ZERO);
        assert_eq!(device.writes, vec![vec![0, 0xf0, 3], vec![0, 0xf0, 0xfe]]);
        assert!(matches!(
            second.wait(Duration::ZERO),
            Some(TapWriteStatus::Written(3))
        ));
    }

    #[test]
    fn timed_out_write_is_skipped_by_receiver_poll() {
        let tap = HidTap::default();
        let mut client = tap.attach(device(), None, false).unwrap();
        let mut device = MockDevice::default();

        let timed_out = tap.send(SERIAL, &[0, 0xf0, 1]).unwrap();
        let second = tap.send(SERIAL, &[0, 0xf0, 2]).unwrap();
        assert!(timed_out.wait(Duration::ZERO).is_none());

        client.poll(&mut device, &[], MonoTime::ZERO);
        assert_eq!(device.writes, vec![vec![0, 0xf0, 2]]);
        assert!(matches!(
            second.wait(Duration::ZERO),
            Some(TapWriteStatus::Written(3))
        ));
    }

    #[test]
    fn rejected_write_reaches_its_sender() {
        let tap = HidTap::default();
        let mut client = tap.attach(device(), None, false).unwrap();
        let mut device = MockDevice {
            reject_writes: true,
            ..MockDevice::default()
        };

        let mut write = tap.send(SERIAL, &[0, 0xf0, 3]).unwrap();
        client.poll(&mut device, &[], MonoTime::ZERO);

        assert!(
            matches!(write.poll(), Some(TapWriteStatus::Failed(_))),
            "the receiver thread reports the device's answer"
        );
        assert!(device.writes.is_empty());
    }

    #[test]
    fn send_rejects_unknown_receivers_and_malformed_reports() {
        let tap = HidTap::default();
        assert_eq!(
            tap.send("missing", &[0]).err(),
            Some(TapError::DeviceClosed)
        );

        let mut client = tap.attach(device(), None, false).unwrap();
        let mut device = MockDevice::default();
        assert_eq!(tap.send(SERIAL, &[]).err(), Some(TapError::InvalidReport));
        assert_eq!(
            tap.send(SERIAL, &[0; MAX_OUTPUT_REPORT_SIZE + 1]).err(),
            Some(TapError::InvalidReport)
        );
        assert_eq!(
            tap.send(SERIAL, &[0xfe, 0x01, 0xe0, 0]).err(),
            Some(TapError::InvalidReport)
        );
        // A legacy 65-byte report carrying Report ID 0 followed by the host event
        // subscription command is normalized and refused as well.
        let mut legacy_prefixed = vec![0x00, 0xfe, 0x01, 0xe0, 0];
        legacy_prefixed.resize(MAX_OUTPUT_REPORT_SIZE, 0);
        assert_eq!(
            tap.send(SERIAL, &legacy_prefixed).err(),
            Some(TapError::InvalidReport)
        );
        assert_eq!(
            tap.send(
                SERIAL,
                &dangofbt_protocol::hid::Command::subscribe_tracker_events(1, 0x1f).encode()
            )
            .err(),
            Some(TapError::InvalidReport)
        );
        // Sequence byte 0xE0 with a different command op is not the host event sub.
        let mut non_event_seq_e0 = tap.send(SERIAL, &[0xfe, 0xe0, 0x01]).unwrap();
        client.poll(&mut device, &[], MonoTime::ZERO);
        assert!(matches!(
            non_event_seq_e0.poll(),
            Some(TapWriteStatus::Written(3))
        ));
        // A pure USB payload starting with 0x00 (e.g. V3 seq=0) must not be
        // stripped a second time and misidentified as a 0xFE/0xE0 command.
        let mut v3_seq_zero = tap.send(SERIAL, &[0x00, 0xfe, 0x01, 0xe0]).unwrap();
        client.poll(&mut device, &[], MonoTime::ZERO);
        assert!(matches!(
            v3_seq_zero.poll(),
            Some(TapWriteStatus::Written(4))
        ));
        let mut legacy_65_seq_zero = [0u8; MAX_OUTPUT_REPORT_SIZE];
        legacy_65_seq_zero[1..5].copy_from_slice(&[0x00, 0xfe, 0x01, 0xe0]);
        let mut legacy_seq_zero = tap.send(SERIAL, &legacy_65_seq_zero).unwrap();
        client.poll(&mut device, &[], MonoTime::ZERO);
        assert!(matches!(
            legacy_seq_zero.poll(),
            Some(TapWriteStatus::Written(64))
        ));
        // A pure 64-byte payload starting with 0 is not stripped.
        let mut starts_zero = tap.send(SERIAL, &[0; HID_REPORT_SIZE]).unwrap();
        client.poll(&mut device, &[], MonoTime::ZERO);
        assert!(matches!(
            starts_zero.poll(),
            Some(TapWriteStatus::Written(64))
        ));
        assert_eq!(device.writes.last().map(Vec::len), Some(HID_REPORT_SIZE));
        // A legacy 65-byte report with leading Report ID 0 strips to its 64-byte payload.
        let mut legacy_payload = [0u8; MAX_OUTPUT_REPORT_SIZE];
        legacy_payload[1] = 0xaa;
        let mut legacy_write = tap.send(SERIAL, &legacy_payload).unwrap();
        client.poll(&mut device, &[], MonoTime::ZERO);
        assert!(matches!(
            legacy_write.poll(),
            Some(TapWriteStatus::Written(64))
        ));
        assert_eq!(device.writes.last().map(|write| write[0]), Some(0xaa));
        assert_eq!(device.writes.last().map(Vec::len), Some(HID_REPORT_SIZE));
        // A 65-byte report with any other leading byte has no Report ID to strip.
        let mut bad_wide = [0u8; MAX_OUTPUT_REPORT_SIZE];
        bad_wide[0] = 1;
        assert_eq!(
            tap.send(SERIAL, &bad_wide).err(),
            Some(TapError::InvalidReport)
        );
        device.writes.clear();

        let mut writes = Vec::new();
        for _ in 0..OUTPUT_CAPACITY {
            writes.push(tap.send(SERIAL, &[0; MAX_OUTPUT_REPORT_SIZE]).unwrap());
        }
        assert_eq!(tap.send(SERIAL, &[0]).err(), Some(TapError::OutputFull));

        for step in 1..=OUTPUT_CAPACITY {
            client.poll(&mut device, &[], MonoTime::ZERO);
            assert_eq!(device.writes.len(), step);
        }
        assert!(
            writes
                .iter_mut()
                .all(|write| matches!(write.poll(), Some(TapWriteStatus::Written(_))))
        );
        // The queue has room again, and the next write waits for the next poll.
        let mut spare = tap.send(SERIAL, &[0]).unwrap();
        assert!(spare.poll().is_none());
    }

    #[test]
    fn closing_the_receiver_ends_subscriptions_and_drops_queued_output() {
        let tap = HidTap::default();
        let client = tap.attach(device(), None, false).unwrap();
        let device = MockDevice::default();
        let mut subscription = tap.subscribe(SERIAL, ReportFilter::default()).unwrap();
        let write = tap.send(SERIAL, &[0]).unwrap();

        let listed = tap.devices();
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].serial.as_ref(), SERIAL);
        assert_eq!(listed[0].dongle, None);

        client.set_dongle("dongle-7");
        assert_eq!(tap.devices()[0].dongle.as_deref(), Some("dongle-7"));

        drop(client);

        assert!(subscription.is_ended());
        assert!(drained(&mut subscription).is_empty());
        assert!(tap.devices().is_empty());
        assert_eq!(tap.send(SERIAL, &[0]).err(), Some(TapError::DeviceClosed));
        assert!(
            matches!(write.wait(Duration::ZERO), Some(TapWriteStatus::NotWritten)),
            "the report was never written"
        );
        assert!(device.writes.is_empty());
    }

    #[test]
    fn dropping_a_subscription_stops_its_delivery() {
        let tap = HidTap::default();
        let mut client = tap.attach(device(), None, false).unwrap();
        let mut device = MockDevice::default();
        let filter = only(vec![ByteMatch::at(0, 0xee)]);
        drop(tap.subscribe(SERIAL, filter.clone()).unwrap());

        client.poll(&mut device, &[0xee, 1], MonoTime::ZERO);
        let mut second = tap.subscribe(SERIAL, filter).unwrap();
        assert!(drained(&mut second).is_empty());

        client.poll(&mut device, &[0xee, 2], MonoTime::ZERO);
        assert_eq!(drained(&mut second).len(), 1);
    }

    #[test]
    fn subscription_limit_counts_every_open_subscription() {
        let tap = HidTap::default();
        let _client = tap.attach(device(), None, false).unwrap();
        let live: Vec<_> = (0..MAX_SUBSCRIPTIONS)
            .map(|_| tap.subscribe(SERIAL, ReportFilter::default()).unwrap())
            .collect();

        assert_eq!(
            tap.subscribe(SERIAL, ReportFilter::default()).err(),
            Some(TapError::TooManySubscriptions)
        );
        drop(live);
        assert!(tap.subscribe(SERIAL, ReportFilter::default()).is_ok());
    }

    #[test]
    fn allow_owner_writes_pass_without_head_of_line_blocking_behind_other_senders() {
        let tap = HidTap::default();
        let mut client = tap.attach(device(), None, false).unwrap();
        let mut device = MockDevice::default();
        let owner_a = tap.alloc_owner();
        let owner_b = tap.alloc_owner();

        let mut other = tap.send_as(owner_b, SERIAL, &[0, 0x10]).unwrap();
        let mut anon = tap.send(SERIAL, &[0, 0x11]).unwrap();
        let mut owned = tap.send_as(owner_a, SERIAL, &[0, 0x20]).unwrap();

        client.poll_with_writes(&mut device, &[], at_ms(100), WriteGate::AllowOwner(owner_a));
        assert_eq!(device.writes, vec![vec![0, 0x20]]);
        assert_eq!(client.last_write(), Some((Some(owner_a), at_ms(100))));
        assert!(matches!(owned.poll(), Some(TapWriteStatus::Written(2))));
        assert!(other.poll().is_none());
        assert!(anon.poll().is_none());

        // DeferAll leaves remaining queued reports untouched.
        client.poll_with_writes(&mut device, &[], at_ms(200), WriteGate::DeferAll);
        assert_eq!(device.writes.len(), 1);

        // Once all writes are allowed again, deferred senders drain in order.
        client.poll_with_writes(&mut device, &[], at_ms(300), WriteGate::AllowAll);
        assert_eq!(device.writes, vec![vec![0, 0x20], vec![0, 0x10]]);
        assert!(matches!(other.poll(), Some(TapWriteStatus::Written(2))));
        client.poll_with_writes(&mut device, &[], at_ms(400), WriteGate::AllowAll);
        assert_eq!(
            device.writes,
            vec![vec![0, 0x20], vec![0, 0x10], vec![0, 0x11]]
        );
        assert!(matches!(anon.poll(), Some(TapWriteStatus::Written(2))));
    }

    #[test]
    fn cancelled_write_is_skipped_without_touching_device() {
        let tap = HidTap::default();
        let mut client = tap.attach(device(), None, false).unwrap();
        let mut device = MockDevice::default();

        let mut cancelled = tap.send(SERIAL, &[0xf0, 1]).unwrap();
        let mut kept = tap.send(SERIAL, &[0xf0, 2]).unwrap();
        cancelled.cancel();

        client.poll(&mut device, &[], MonoTime::ZERO);
        assert_eq!(device.writes, vec![vec![0xf0, 2]]);
        assert!(matches!(kept.poll(), Some(TapWriteStatus::Written(2))));
        assert!(matches!(cancelled.poll(), Some(TapWriteStatus::NotWritten)));
    }

    #[test]
    fn input_only_receiver_fails_queued_writes_without_touching_device() {
        let tap = HidTap::default();
        let mut client = tap.attach(device(), None, true).unwrap();
        let mut device = MockDevice::default();

        let mut first = tap.send(SERIAL, &[0xf0, 1]).unwrap();
        let mut second = tap.send(SERIAL, &[0xf0, 2]).unwrap();
        client.poll(&mut device, &[], MonoTime::ZERO);

        assert!(device.writes.is_empty());
        assert_eq!(first.poll(), Some(TapWriteStatus::Failed(None)));
        assert_eq!(second.poll(), Some(TapWriteStatus::Failed(None)));
    }

    #[test]
    fn cancelled_writes_are_pruned_before_reporting_output_full() {
        let tap = HidTap::default();
        let mut client = tap.attach(device(), None, false).unwrap();
        let mut device = MockDevice::default();

        let mut writes: Vec<_> = (0..OUTPUT_CAPACITY)
            .map(|i| tap.send(SERIAL, &[0xf0, i as u8]).unwrap())
            .collect();
        assert_eq!(
            tap.send(SERIAL, &[0xf0, 0xff]).err(),
            Some(TapError::OutputFull)
        );

        // Cancel a queued write while the receiver defers all writes (e.g. OTA
        // quiet period): send() must reclaim its slot instead of failing full.
        writes[0].cancel();
        client.poll_with_writes(&mut device, &[], MonoTime::ZERO, WriteGate::DeferAll);
        assert!(device.writes.is_empty());

        let mut replacement = tap.send(SERIAL, &[0xaa, 0xbb]).unwrap();
        assert_eq!(writes[0].poll(), Some(TapWriteStatus::NotWritten));
        for write in &mut writes[1..] {
            write.cancel();
        }
        client.poll_with_writes(&mut device, &[], MonoTime::ZERO, WriteGate::AllowAll);
        assert_eq!(device.writes, vec![vec![0xaa, 0xbb]]);
        assert_eq!(replacement.poll(), Some(TapWriteStatus::Written(2)));
    }

    #[test]
    fn drain_lost_counts_buffered_reports_and_their_prior_losses() {
        let tap = HidTap::default();
        let mut client = tap.attach(device(), None, false).unwrap();
        let mut device = MockDevice::default();
        let mut sub = tap.subscribe(SERIAL, ReportFilter::default()).unwrap();

        // Fill the ring and drop 1 report (ring.lost = 1).
        for _ in 0..=SUBSCRIBER_CAPACITY {
            client.poll(&mut device, &[0xee, 1], MonoTime::ZERO);
        }
        // Pop 1 report and push 1 more so the lost count moves onto the tail slot
        // and ring.lost returns to 0.
        let mut buf = [0; HID_REPORT_SIZE];
        assert!(sub.pop(&mut buf).is_some());
        client.poll(&mut device, &[0xee, 2], MonoTime::ZERO);

        assert_eq!(sub.drain_lost(), (SUBSCRIBER_CAPACITY as u64) + 1);
        assert!(!sub.has_pending());
        assert_eq!(sub.drain_lost(), 0);
    }
}
