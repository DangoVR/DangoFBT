//! Protocol-agnostic trait hooks decoupling core runtime from transport and OTA crates.

use std::fmt;
use std::sync::{Arc, mpsc};
use std::time::Duration;

use dangofbt_protocol::FirmwareInfo;

/// Maximum raw HID input report length without a leading Report ID.
pub const HID_TAP_REPORT_SIZE: usize = 64;

/// One byte test selecting raw HID input reports delivered to a tap subscription.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HidTapByteTest {
    pub offset: u8,
    pub mask: u8,
    pub value: u8,
}

/// One open HID receiver listed by a [`HidTapBridge`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HidTapDevice {
    /// USB serial number: the key every tap call takes.
    pub serial: Arc<str>,
    /// Dongle ID the receiver announced to the engine, when it has.
    pub dongle: Option<Arc<str>>,
    /// USB vendor ID, when the transport reports one.
    pub vendor_id: Option<u16>,
    /// USB product ID, when the transport reports one.
    pub product_id: Option<u16>,
    /// SlimeNRF HID protocol generation the receiver settled on.
    pub protocol: u8,
}

/// One raw input report delivered to a tap subscription.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HidTapReport {
    /// Length of the valid bytes copied into the caller's buffer.
    pub len: u8,
    /// Arrival time in milliseconds since the server epoch.
    pub at_ms: u64,
    /// Reports skipped before this one: paced away, or dropped because the
    /// subscriber fell behind.
    pub lost: u64,
}

impl HidTapReport {
    /// The report's bytes inside the buffer passed to [`HidTapSubscription::pop`].
    #[must_use]
    pub fn bytes<'a>(&self, buf: &'a [u8; HID_TAP_REPORT_SIZE]) -> &'a [u8] {
        &buf[..usize::from(self.len)]
    }
}

/// Why a raw HID tap call did not take effect.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HidTapError {
    /// No open receiver has this USB serial number.
    DeviceClosed,
    /// The receiver's output queue is full.
    OutputFull,
    /// The report is empty or longer than the transport writes.
    InvalidReport,
    /// Too many subscriptions are open at once.
    TooManySubscriptions,
}

/// Outcome of one queued raw HID output report.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HidTapWriteStatus {
    /// The device took this many bytes.
    Written(u32),
    /// The device rejected the report with this OS error code, when one exists.
    Failed(Option<i32>),
    /// The receiver closed before the report was written.
    NotWritten,
}

/// One live subscription to raw input reports of a receiver.
pub trait HidTapSubscription: Send + fmt::Debug {
    /// Copies the oldest waiting report into `buf`.
    fn pop(&mut self, buf: &mut [u8; HID_TAP_REPORT_SIZE]) -> Option<HidTapReport>;

    /// Whether at least one buffered input report is still waiting to be read.
    fn has_pending(&self) -> bool;

    /// Whether the receiver closed and this subscription has nothing left to read.
    fn is_ended(&self) -> bool;

    /// Takes any unreported dropped-report count when closing a subscription.
    fn drain_lost(&self) -> u64;

    /// The USB serial number of the subscribed receiver.
    fn serial(&self) -> &str;
}

/// One queued raw HID output report awaiting its receiver thread.
pub trait HidTapWrite: Send + fmt::Debug {
    /// Reads the outcome without waiting. `None` while the report is still queued.
    fn poll(&mut self) -> Option<HidTapWriteStatus>;

    /// Marks the queued report cancelled so the receiver thread skips it if not yet written.
    fn cancel(&mut self);

    /// Waits up to `timeout` for the outcome.
    fn wait(self: Box<Self>, timeout: Duration) -> Option<HidTapWriteStatus>;
}

/// Raw HID tap registry hook implemented by the SlimeNRF HID transport.
pub trait HidTapBridge: Send + Sync + fmt::Debug {
    /// Lists the currently open receivers, sorted by USB serial number.
    fn devices(&self) -> Vec<HidTapDevice>;

    /// Allocates a distinct sender identity for correlating OTA sessions.
    fn alloc_owner(&self) -> u64;

    /// Subscribes to the input reports of `serial` that pass every byte test.
    ///
    /// `waking` requests waking the desktop IPC loop for each delivered report.
    fn subscribe(
        &self,
        serial: &str,
        tests: &[HidTapByteTest],
        waking: bool,
    ) -> Result<Box<dyn HidTapSubscription>, HidTapError>;

    /// Queues one output report payload for `serial` on behalf of `owner`.
    ///
    /// `waking` requests waking the desktop IPC loop once the write completes or the receiver closes.
    fn send_as(
        &self,
        owner: u64,
        serial: &str,
        report: &[u8],
        waking: bool,
    ) -> Result<Box<dyn HidTapWrite>, HidTapError>;
}

/// Observes live UDP tracker handshake sequence and online state after an OTA reboot.
pub trait OtaDeviceObserver: Send + Sync {
    /// Returns the latest observed UDP handshake sequence for `device_id`, if tracked.
    fn peer_handshake_seq(&self, device_id: &str) -> Option<u64>;

    /// Returns `true` if `device_id` is currently online in the tracking overview.
    fn device_online(&self, device_id: &str) -> bool;
}

/// Read-only firmware query bridge registered by the SlimeNRF HID transport.
pub trait HidFirmwareBridge: Send + Sync + fmt::Debug {
    /// Returns whether `serial` currently has a live SlimeNRF v2 receiver session.
    fn supports(&self, serial: &str) -> bool;

    /// Queries firmware metadata for the receiver (`None`) or a paired tracker `(slot, addr)`.
    fn query(
        &self,
        serial: &str,
        tracker: Option<(u8, [u8; 6])>,
    ) -> Option<mpsc::Receiver<FirmwareInfo>>;
}
