//! HID forwarding over the desktop IPC stream: what one connected client keeps
//! open, driven by the IPC loop. `dangofbt_protocol::ipc_hid` has the frames.

use std::sync::Arc;

use dangofbt_host_core::{
    HID_TAP_REPORT_SIZE, HidTapBridge, HidTapByteTest, HidTapDevice, HidTapError,
    HidTapSubscription, HidTapWrite, HidTapWriteStatus,
};
use dangofbt_protocol::ipc_hid::{self, Reject, ReportsFrame, Request, code, op, status};

/// Subscriptions one connection keeps open.
const MAX_SUBSCRIPTIONS: usize = 32;
/// Sends of one connection waiting for their receiver thread.
const MAX_PENDING_SENDS: usize = 32;
/// Longest serial number or dongle ID a frame carries.
const MAX_TEXT_LEN: usize = u8::MAX as usize;

/// The HID forwarding state of one desktop IPC client. It holds nothing until
/// the client sends its first request.
#[derive(Debug)]
pub(crate) struct HidTapLink {
    tap: Option<Arc<dyn HidTapBridge>>,
    owner: u64,
    subscriptions: Vec<(u32, Box<dyn HidTapSubscription>)>,
    sends: Vec<(u32, Box<dyn HidTapWrite>)>,
    next_id: u32,
}

impl HidTapLink {
    pub(crate) fn new() -> Self {
        Self {
            tap: None,
            owner: 0,
            subscriptions: Vec::new(),
            sends: Vec::new(),
            next_id: 1,
        }
    }

    /// Picks up the transport's raw HID registry once it is registered.
    pub(crate) fn refresh(&mut self, engine: &dangofbt_host_core::CoreHandle) {
        if self.tap.is_none()
            && let Some(tap) = engine.hid_tap_hook()
        {
            self.owner = tap.alloc_owner();
            self.tap = Some(tap);
        }
    }

    /// Whether a subscription or a queued write still waits on a receiver thread.
    pub(crate) fn has_work(&self) -> bool {
        !(self.subscriptions.is_empty() && self.sends.is_empty())
    }

    /// Whether a queued `SEND` write is still waiting for its `SENT` outcome.
    pub(crate) fn has_pending_sends(&self) -> bool {
        !self.sends.is_empty()
    }

    /// Whether any open subscription still has buffered input reports or a closing
    /// `REPORTS_CLOSED` frame waiting to be flushed.
    pub(crate) fn has_pending_reports(&self) -> bool {
        self.subscriptions
            .iter()
            .any(|(_, subscription)| subscription.has_pending() || subscription.is_ended())
    }

    /// Answers the HID forwarding request in `payload`, and reports whether it
    /// is one.
    pub(crate) fn handle(&mut self, payload: &[u8], out: &mut Vec<u8>) -> bool {
        if !ipc_hid::is_frame(payload) {
            return false;
        }
        let op = payload[ipc_hid::MAGIC.len()];
        match ipc_hid::decode_request(payload) {
            Ok(request) => self.answer(request, out),
            Err(reject) => ipc_hid::encode_rejected(out, op, reject),
        }
        true
    }

    /// Delivers completed `SEND` write outcomes (`SENT` frames).
    pub(crate) fn flush_sends(&mut self, out: &mut Vec<u8>) {
        self.sends.retain_mut(|(tag, write)| match write.poll() {
            Some(HidTapWriteStatus::Written(bytes)) => {
                ipc_hid::encode_sent(out, *tag, status::WRITTEN, bytes);
                false
            }
            Some(HidTapWriteStatus::Failed(code)) => {
                ipc_hid::encode_sent(
                    out,
                    *tag,
                    status::FAILED,
                    code.map_or(0, |code| code as u32),
                );
                false
            }
            Some(HidTapWriteStatus::NotWritten) => {
                ipc_hid::encode_sent(out, *tag, status::NOT_WRITTEN, 0);
                false
            }
            None => true,
        });
    }

    /// Delivers waiting input reports (`REPORTS` frames).
    pub(crate) fn flush_reports(&mut self, out: &mut Vec<u8>) {
        let mut buf = [0; HID_TAP_REPORT_SIZE];
        self.subscriptions.retain_mut(|(id, subscription)| {
            let mut reports = ReportsFrame::start(out, *id);
            let mut lost = 0;
            for _ in 0..ipc_hid::REPORTS_PER_FRAME {
                let Some(report) = subscription.pop(&mut buf) else {
                    break;
                };
                lost += report.lost;
                reports.push(report.bytes(&buf));
            }
            // The last frame of a subscription tells the client it ended.
            let ended = subscription.is_ended();
            if ended {
                lost += subscription.drain_lost();
            }
            reports.finish(lost, ended);
            !ended
        });
    }

    /// Ends every subscription of a client that stopped sending while keeping
    /// pending `SEND` operations alive so their `SENT` answers still arrive.
    pub(crate) fn close_subscriptions(&mut self, out: &mut Vec<u8>) {
        for (id, subscription) in &self.subscriptions {
            ReportsFrame::start(out, *id).finish(subscription.drain_lost(), true);
        }
        self.subscriptions.clear();
    }

    /// Drops every subscription and cancels queued sends of a client that can no longer read.
    pub(crate) fn forget(&mut self) {
        self.subscriptions.clear();
        for (_, write) in &mut self.sends {
            write.cancel();
        }
        self.sends.clear();
    }

    fn answer(&mut self, request: Request<'_>, out: &mut Vec<u8>) {
        match request {
            Request::List => ipc_hid::encode_devices(
                out,
                self.tap
                    .as_ref()
                    .map(|tap| tap.devices())
                    .unwrap_or_default()
                    .iter()
                    // A request cannot name a longer serial number.
                    .filter(|device| device.serial.len() <= MAX_TEXT_LEN)
                    .map(device_from_hook),
            ),
            Request::Subscribe {
                tag,
                serial,
                tests,
                test_count,
            } => {
                let refused = |code| Reject { tag, code };
                if self.subscriptions.len() >= MAX_SUBSCRIPTIONS {
                    ipc_hid::encode_rejected(
                        out,
                        op::SUBSCRIBE,
                        refused(code::TOO_MANY_SUBSCRIPTIONS),
                    );
                    return;
                }
                let mut byte_tests = [HidTapByteTest {
                    offset: 0,
                    mask: 0,
                    value: 0,
                }; ipc_hid::MAX_TESTS];
                for (out, test) in byte_tests[..test_count]
                    .iter_mut()
                    .zip(&tests[..test_count])
                {
                    *out = HidTapByteTest {
                        offset: test.offset,
                        mask: test.mask,
                        value: test.value,
                    };
                }
                let Some(tap) = self.tap.as_ref() else {
                    ipc_hid::encode_rejected(out, op::SUBSCRIBE, refused(code::UNKNOWN_DEVICE));
                    return;
                };
                // A local process reads at the device's rate; it wakes the loop
                // instead of waiting for the next poll.
                match tap.subscribe(serial, &byte_tests[..test_count], true) {
                    Ok(subscription) => {
                        let id = self.next_id;
                        self.next_id = self.next_id.wrapping_add(1);
                        self.subscriptions.push((id, subscription));
                        ipc_hid::encode_subscribed(out, tag, id);
                    }
                    Err(error) => {
                        ipc_hid::encode_rejected(out, op::SUBSCRIBE, refused(rejection(error)))
                    }
                }
            }
            Request::Unsubscribe { id } => {
                match self.subscriptions.iter().position(|(open, _)| *open == id) {
                    Some(at) => {
                        self.subscriptions.swap_remove(at);
                        ipc_hid::encode_unsubscribed(out, id);
                    }
                    None => ipc_hid::encode_rejected(
                        out,
                        op::UNSUBSCRIBE,
                        Reject {
                            tag: 0,
                            code: code::UNKNOWN_SUBSCRIPTION,
                        },
                    ),
                }
            }
            Request::Send {
                tag,
                serial,
                report,
            } => {
                let refused = |code| Reject { tag, code };
                if self.sends.len() >= MAX_PENDING_SENDS {
                    ipc_hid::encode_rejected(out, op::SEND, refused(code::TOO_MANY_SENDS));
                    return;
                }
                let Some(tap) = self.tap.as_ref() else {
                    ipc_hid::encode_rejected(out, op::SEND, refused(code::UNKNOWN_DEVICE));
                    return;
                };
                match tap.send_as(self.owner, serial, report, true) {
                    Ok(write) => self.sends.push((tag, write)),
                    Err(error) => {
                        ipc_hid::encode_rejected(out, op::SEND, refused(rejection(error)));
                    }
                }
            }
        }
    }
}

impl Drop for HidTapLink {
    fn drop(&mut self) {
        self.forget();
    }
}

/// One listed receiver in the wire layout.
fn device_from_hook(device: &HidTapDevice) -> ipc_hid::Device<'_> {
    ipc_hid::Device {
        serial: device.serial.as_ref(),
        dongle: device
            .dongle
            .as_deref()
            .filter(|dongle| dongle.len() <= MAX_TEXT_LEN),
        vendor_id: device.vendor_id,
        product_id: device.product_id,
        protocol: device.protocol,
    }
}

/// The wire code for a call the forwarding registry refused.
fn rejection(error: HidTapError) -> u8 {
    match error {
        HidTapError::DeviceClosed => code::UNKNOWN_DEVICE,
        HidTapError::OutputFull => code::OUTPUT_FULL,
        HidTapError::InvalidReport => code::INVALID_REPORT,
        HidTapError::TooManySubscriptions => code::TOO_MANY_SUBSCRIPTIONS,
    }
}
