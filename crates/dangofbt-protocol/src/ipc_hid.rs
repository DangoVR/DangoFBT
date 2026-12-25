//! Raw HID forwarding frames inside the desktop `DangoFBTRpc` stream.
//!
//! A frame whose payload starts with [`MAGIC`] is a HID forwarding message;
//! every other payload belongs to the SolarXR driver session. Integers are
//! little-endian. A text is its byte length as `u8` followed by UTF-8 bytes.
//!
//! ```text
//! request  LIST        0x01
//! request  SUBSCRIBE   0x02  tag u32, serial text, count u8, count x (offset u8, mask u8, value u8)
//! request  UNSUBSCRIBE 0x03  id u32
//! request  SEND        0x04  tag u32, serial text, report (rest of the frame, 1..=64 pure USB payload bytes without Report ID; a 65-byte legacy frame with leading Report ID 0x00 is also accepted and stripped to 64 payload bytes)
//! answer   DEVICES     0x81  count u8, count x (serial text, dongle text, vendor_id u16, product_id u16, protocol u8)
//! answer   SUBSCRIBED  0x82  tag u32, id u32
//! answer   UNSUBSCRIBED 0x83 id u32
//! answer   SENT        0x84  tag u32, status u8, detail u32
//! event    REPORTS     0x85  id u32, flags u8, lost u32, count u8, count x (len u8, report[len])
//! answer   REJECTED    0x8F  tag u32, op u8, code u8
//! ```
//!
//! `tag` is chosen by the client and echoed, so it matches answers to requests.
//! An empty `dongle` text means the receiver announced no dongle ID; zero USB
//! IDs mean the transport reports none.

/// Marks a HID forwarding frame inside the desktop IPC stream.
pub const MAGIC: [u8; 4] = *b"DFH1";

/// Raw input report length without a leading Report ID.
const HID_INPUT_REPORT_SIZE: usize = 64;

/// Maximum output report length accepted by `SEND`: Report ID `0x00` + 64-byte payload.
pub const MAX_OUTPUT_REPORT_SIZE: usize = HID_INPUT_REPORT_SIZE + 1;

/// Operation codes.
pub mod op {
    /// Lists the open receivers.
    pub const LIST: u8 = 0x01;
    /// Subscribes to the input reports of one receiver.
    pub const SUBSCRIBE: u8 = 0x02;
    /// Ends a subscription.
    pub const UNSUBSCRIBE: u8 = 0x03;
    /// Queues one output report for one receiver.
    pub const SEND: u8 = 0x04;

    /// Answers and events carry this bit.
    const ANSWER: u8 = 0x80;

    /// The answer to [`LIST`].
    pub const DEVICES: u8 = ANSWER | LIST;
    /// The answer to [`SUBSCRIBE`].
    pub const SUBSCRIBED: u8 = ANSWER | SUBSCRIBE;
    /// The answer to [`UNSUBSCRIBE`].
    pub const UNSUBSCRIBED: u8 = ANSWER | UNSUBSCRIBE;
    /// The answer to [`SEND`], once the receiver thread wrote the report.
    pub const SENT: u8 = ANSWER | SEND;
    /// Input reports of one subscription.
    pub const REPORTS: u8 = ANSWER | 0x05;
    /// A request the server refused.
    pub const REJECTED: u8 = 0x8f;
}

/// `status` of a [`op::SENT`] answer.
pub mod status {
    /// The device took the report; `detail` is the byte count.
    pub const WRITTEN: u8 = 1;
    /// The device rejected it; `detail` is the OS error code, or 0.
    pub const FAILED: u8 = 2;
    /// The receiver closed before the report was written.
    pub const NOT_WRITTEN: u8 = 3;
}

/// `code` of a [`op::REJECTED`] answer.
pub mod code {
    /// The frame does not parse.
    pub const MALFORMED: u8 = 1;
    /// No open receiver has the serial number.
    pub const UNKNOWN_DEVICE: u8 = 2;
    /// Too many subscriptions are open.
    pub const TOO_MANY_SUBSCRIPTIONS: u8 = 3;
    /// The receiver's output queue is full.
    pub const OUTPUT_FULL: u8 = 4;
    /// The report is empty, longer than 65 bytes, or touches a host-reserved command.
    pub const INVALID_REPORT: u8 = 5;
    /// No subscription of this connection has the ID.
    pub const UNKNOWN_SUBSCRIPTION: u8 = 6;
    /// Too many sends of this connection wait for their receiver.
    pub const TOO_MANY_SENDS: u8 = 7;
}

/// `flags` of a [`op::REPORTS`] frame: the receiver closed, and no report
/// follows this frame.
pub const REPORTS_CLOSED: u8 = 1;

/// Byte tests one subscription may state.
pub const MAX_TESTS: usize = 16;
/// Reports one [`op::REPORTS`] frame carries.
pub const REPORTS_PER_FRAME: usize = 64;

/// One byte test of a subscribe request.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ByteTest {
    /// Zero-based offset of the byte inside the input report.
    pub offset: u8,
    /// Bits of that byte which must equal `value`.
    pub mask: u8,
    /// Required value of the selected bits.
    pub value: u8,
}

/// A HID forwarding request.
#[derive(Debug, PartialEq, Eq)]
pub enum Request<'a> {
    /// Lists the open receivers.
    List,
    /// Subscribes to the input reports of `serial` that pass every test.
    Subscribe {
        /// Echoed by the answer.
        tag: u32,
        /// USB serial number of an open receiver.
        serial: &'a str,
        tests: [ByteTest; MAX_TESTS],
        test_count: usize,
    },
    /// Ends the subscription with this ID.
    Unsubscribe {
        /// ID of a subscription this connection opened.
        id: u32,
    },
    /// Queues `report` for the receiver with this serial number.
    Send {
        /// Echoed by the answer.
        tag: u32,
        /// USB serial number of an open receiver.
        serial: &'a str,
        /// Bytes going to the device as given.
        report: &'a [u8],
    },
}

impl Request<'_> {
    /// The byte tests of a subscribe request; empty for every other request.
    #[must_use]
    pub fn tests(&self) -> &[ByteTest] {
        match self {
            Self::Subscribe {
                tests, test_count, ..
            } => &tests[..*test_count],
            _ => &[],
        }
    }
}

/// Why the server refused a request.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Reject {
    /// The request's tag, or 0 when it has none or could not be read.
    pub tag: u32,
    /// A [`code`].
    pub code: u8,
}

/// Whether a desktop IPC payload carries the HID forwarding magic and an
/// operation code (request or answer).
#[must_use]
pub fn is_frame(payload: &[u8]) -> bool {
    payload.len() > MAGIC.len() && payload.starts_with(&MAGIC)
}

/// Parses a HID forwarding request.
///
/// # Errors
///
/// Returns a [`Reject`] with [`code::MALFORMED`] or [`code::INVALID_REPORT`]
/// for a request the server cannot act on.
pub fn decode_request(payload: &[u8]) -> Result<Request<'_>, Reject> {
    Reader::new(payload).parse()
}

struct Reader<'a> {
    payload: &'a [u8],
    op: u8,
    rest: &'a [u8],
}

impl<'a> Reader<'a> {
    fn new(payload: &'a [u8]) -> Self {
        Self {
            payload,
            op: payload.get(MAGIC.len()).copied().unwrap_or(0),
            rest: payload.get(MAGIC.len() + 1..).unwrap_or(&[]),
        }
    }

    /// The refusal of this request. Subscribe and send requests echo a tag.
    fn reject(&self, code: u8) -> Reject {
        let tag = matches!(self.op, op::SUBSCRIBE | op::SEND)
            .then(|| {
                self.payload
                    .get(MAGIC.len() + 1..MAGIC.len() + 5)
                    .and_then(|tag| tag.try_into().ok())
                    .map_or(0, u32::from_le_bytes)
            })
            .unwrap_or(0);
        Reject { tag, code }
    }

    fn u8(&mut self) -> Result<u8, Reject> {
        let (&value, rest) = self
            .rest
            .split_first()
            .ok_or_else(|| self.reject(code::MALFORMED))?;
        self.rest = rest;
        Ok(value)
    }

    fn u32(&mut self) -> Result<u32, Reject> {
        let (bytes, rest) = self
            .rest
            .split_first_chunk::<4>()
            .ok_or_else(|| self.reject(code::MALFORMED))?;
        self.rest = rest;
        Ok(u32::from_le_bytes(*bytes))
    }

    fn text(&mut self) -> Result<&'a str, Reject> {
        let len = usize::from(self.u8()?);
        let Some((bytes, rest)) = self.rest.split_at_checked(len) else {
            return Err(self.reject(code::MALFORMED));
        };
        self.rest = rest;
        std::str::from_utf8(bytes).map_err(|_| self.reject(code::MALFORMED))
    }

    fn parse(&mut self) -> Result<Request<'a>, Reject> {
        let request = match self.op {
            op::LIST => Request::List,
            op::SUBSCRIBE => {
                let tag = self.u32()?;
                let serial = self.text()?;
                let count = usize::from(self.u8()?);
                if serial.is_empty() || count == 0 || count > MAX_TESTS {
                    return Err(self.reject(code::MALFORMED));
                }
                let mut tests = [ByteTest {
                    offset: 0,
                    mask: 0,
                    value: 0,
                }; MAX_TESTS];
                for test in &mut tests[..count] {
                    *test = ByteTest {
                        offset: self.u8()?,
                        mask: self.u8()?,
                        value: self.u8()?,
                    };
                }
                if tests[..count]
                    .iter()
                    .any(|test| usize::from(test.offset) >= HID_INPUT_REPORT_SIZE)
                {
                    return Err(self.reject(code::MALFORMED));
                }
                Request::Subscribe {
                    tag,
                    serial,
                    tests,
                    test_count: count,
                }
            }
            op::UNSUBSCRIBE => Request::Unsubscribe { id: self.u32()? },
            op::SEND => {
                let tag = self.u32()?;
                let serial = self.text()?;
                if serial.is_empty() {
                    return Err(self.reject(code::MALFORMED));
                }
                // The report runs to the end of the frame (1..=65 bytes for output).
                let report = std::mem::take(&mut self.rest);
                if report.is_empty() || report.len() > MAX_OUTPUT_REPORT_SIZE {
                    return Err(self.reject(code::INVALID_REPORT));
                }
                Request::Send {
                    tag,
                    serial,
                    report,
                }
            }
            _ => return Err(self.reject(code::MALFORMED)),
        };
        if !self.rest.is_empty() {
            return Err(self.reject(code::MALFORMED));
        }
        Ok(request)
    }
}

/// One listed receiver.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Device<'a> {
    /// USB serial number: the key of the other requests.
    pub serial: &'a str,
    /// Dongle ID the receiver announced, when it has one.
    pub dongle: Option<&'a str>,
    /// USB vendor ID, when the transport reports one.
    pub vendor_id: Option<u16>,
    /// USB product ID, when the transport reports one.
    pub product_id: Option<u16>,
    /// SlimeNRF HID protocol generation the receiver settled on.
    pub protocol: u8,
}

/// Appends the answer to a list request. Entries with serial numbers longer
/// than 255 bytes are skipped and dongle IDs longer than 255 bytes are omitted;
/// at most 255 receivers are listed.
pub fn encode_devices<'a>(out: &mut Vec<u8>, devices: impl IntoIterator<Item = Device<'a>>) {
    let mut frame = Frame::start(out, op::DEVICES);
    let count_at = frame.body;
    frame.u8(0);
    let mut count = 0;
    for device in devices {
        if count == u8::MAX {
            break;
        }
        if device.serial.len() > usize::from(u8::MAX) {
            continue;
        }
        let dongle = device
            .dongle
            .filter(|dongle| dongle.len() <= usize::from(u8::MAX))
            .unwrap_or("");
        frame.text(device.serial);
        frame.text(dongle);
        frame.u16(device.vendor_id.unwrap_or(0));
        frame.u16(device.product_id.unwrap_or(0));
        frame.u8(device.protocol);
        count += 1;
    }
    frame.out[count_at] = count;
    frame.finish();
}

/// Appends the answer to an accepted subscribe request.
pub fn encode_subscribed(out: &mut Vec<u8>, tag: u32, id: u32) {
    let mut frame = Frame::start(out, op::SUBSCRIBED);
    frame.u32(tag);
    frame.u32(id);
    frame.finish();
}

/// Appends the answer to an accepted unsubscribe request.
pub fn encode_unsubscribed(out: &mut Vec<u8>, id: u32) {
    let mut frame = Frame::start(out, op::UNSUBSCRIBED);
    frame.u32(id);
    frame.finish();
}

/// Appends the answer to a send request, once its write ended.
pub fn encode_sent(out: &mut Vec<u8>, tag: u32, status: u8, detail: u32) {
    let mut frame = Frame::start(out, op::SENT);
    frame.u32(tag);
    frame.u8(status);
    frame.u32(detail);
    frame.finish();
}

/// Appends the refusal of a request.
pub fn encode_rejected(out: &mut Vec<u8>, op: u8, reject: Reject) {
    let mut frame = Frame::start(out, op::REJECTED);
    frame.u32(reject.tag);
    frame.u8(op);
    frame.u8(reject.code);
    frame.finish();
}

/// A reports frame being filled from one subscription.
#[derive(Debug)]
pub struct ReportsFrame<'a> {
    frame: Frame<'a>,
    /// Where `flags`, `lost` and `count` wait for their values.
    counts_at: usize,
    /// Reports appended so far, fewer than [`REPORTS_PER_FRAME`].
    count: usize,
}

impl<'a> ReportsFrame<'a> {
    /// Starts the reports of subscription `id`.
    pub fn start(out: &'a mut Vec<u8>, id: u32) -> Self {
        let mut frame = Frame::start(out, op::REPORTS);
        frame.u32(id);
        let counts_at = frame.body + 4;
        frame.out.extend_from_slice(&[0; 6]);
        Self {
            frame,
            counts_at,
            count: 0,
        }
    }

    /// Appends one input report, of 1..=64 bytes.
    ///
    /// # Panics
    ///
    /// Panics if more than [`REPORTS_PER_FRAME`] reports are pushed or `report`
    /// is empty or exceeds 64 bytes.
    pub fn push(&mut self, report: &[u8]) {
        assert!(self.count < REPORTS_PER_FRAME);
        assert!(!report.is_empty() && report.len() <= HID_INPUT_REPORT_SIZE);
        self.frame.u8(report.len() as u8);
        self.frame.out.extend_from_slice(report);
        self.count += 1;
    }

    /// Completes the frame. Reports skipped before these ones are `lost`;
    /// `closed` marks the last frame of a subscription whose receiver closed.
    /// Nothing is written when the frame holds no report and stays open.
    pub fn finish(mut self, lost: u64, closed: bool) -> Option<u8> {
        if self.count == 0 && !closed {
            self.frame.out.truncate(self.frame.start);
            return None;
        }
        let out = &mut *self.frame.out;
        out[self.counts_at] = u8::from(closed);
        let lost = lost.min(u64::from(u32::MAX)) as u32;
        out[self.counts_at + 1..][..4].copy_from_slice(&lost.to_le_bytes());
        let count = self.count as u8;
        out[self.counts_at + 5] = count;
        self.frame.seal();
        Some(count)
    }
}

/// A frame being written with its desktop IPC length prefix.
#[derive(Debug)]
struct Frame<'a> {
    out: &'a mut Vec<u8>,
    /// Position of the length prefix.
    start: usize,
    /// Position of the first body byte.
    body: usize,
}

impl<'a> Frame<'a> {
    fn start(out: &'a mut Vec<u8>, op: u8) -> Self {
        let start = out.len();
        out.extend_from_slice(&[0; 4]);
        out.extend_from_slice(&MAGIC);
        out.push(op);
        Self {
            out,
            start,
            body: start + 4 + MAGIC.len() + 1,
        }
    }

    fn u8(&mut self, value: u8) {
        self.out.push(value);
    }

    fn u16(&mut self, value: u16) {
        self.out.extend_from_slice(&value.to_le_bytes());
    }

    fn u32(&mut self, value: u32) {
        self.out.extend_from_slice(&value.to_le_bytes());
    }

    fn text(&mut self, text: &str) {
        assert!(text.len() <= usize::from(u8::MAX));
        self.u8(text.len() as u8);
        self.out.extend_from_slice(text.as_bytes());
    }

    /// Writes the length prefix of a frame whose body is complete.
    fn seal(&mut self) {
        let total = self.out.len() - self.start;
        debug_assert!(total <= crate::ipc::DESKTOP_IPC_MAX_FRAME_BYTES);
        self.out[self.start..][..4].copy_from_slice(&(total as u32).to_le_bytes());
    }

    fn finish(mut self) {
        self.seal();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frame(op: u8, body: &[u8]) -> Vec<u8> {
        let mut payload = MAGIC.to_vec();
        payload.push(op);
        payload.extend_from_slice(body);
        payload
    }

    fn text(value: &str) -> Vec<u8> {
        let mut bytes = vec![value.len() as u8];
        bytes.extend_from_slice(value.as_bytes());
        bytes
    }

    fn request(payload: &[u8]) -> Request<'_> {
        decode_request(payload).expect("a well-formed request")
    }

    #[test]
    fn foreign_payloads_are_not_frames() {
        assert!(is_frame(&frame(op::LIST, &[])));
        assert!(is_frame(&frame(op::DEVICES, &[])));
        assert!(!is_frame(b"{\"type\":\"heartbeat\"}"));
        assert!(!is_frame(b""));
        assert!(!is_frame(b"DFH"));
        assert!(!is_frame(&MAGIC), "an operation code is part of the marker");
        assert!(!is_frame(b"DFH2\x01"));
    }

    #[test]
    fn encode_devices_skips_overlong_serials_and_omits_overlong_dongles() {
        let too_long = "x".repeat(usize::from(u8::MAX) + 1);
        let mut out = Vec::new();
        encode_devices(
            &mut out,
            [
                Device {
                    serial: &too_long,
                    dongle: Some("ok"),
                    vendor_id: Some(1),
                    product_id: Some(2),
                    protocol: 2,
                },
                Device {
                    serial: "s1",
                    dongle: Some(&too_long),
                    vendor_id: Some(0x1209),
                    product_id: Some(0x7690),
                    protocol: 3,
                },
            ],
        );
        let (payload, tail) = crate::ipc::split(&out).unwrap().unwrap();
        assert!(tail.is_empty());
        assert_eq!(payload[..5], [b'D', b'F', b'H', b'1', op::DEVICES]);
        assert_eq!(
            &payload[5..],
            &[1, 2, b's', b'1', 0, 0x09, 0x12, 0x90, 0x76, 3]
        );
    }

    #[test]
    fn requests_decode() {
        let mut subscribe = 7u32.to_le_bytes().to_vec();
        subscribe.extend(text("dongle-a"));
        subscribe.extend_from_slice(&[2, 0, 255, 12, 3, 240, 160]);
        let mut send = 9u32.to_le_bytes().to_vec();
        send.extend(text("dongle-a"));
        send.extend_from_slice(&[0, 0xf0, 3]);

        let subscribe_frame = frame(op::SUBSCRIBE, &subscribe);
        assert_eq!(request(&frame(op::LIST, &[])), Request::List);
        assert_eq!(request(&frame(op::LIST, &[])).tests(), &[]);
        let Request::Subscribe {
            tag,
            serial,
            test_count,
            ..
        } = request(&subscribe_frame)
        else {
            panic!("expected a subscribe request");
        };
        assert_eq!((tag, serial, test_count), (7, "dongle-a", 2));
        assert_eq!(
            request(&frame(op::SUBSCRIBE, &subscribe)).tests(),
            &[
                ByteTest {
                    offset: 0,
                    mask: 255,
                    value: 12
                },
                ByteTest {
                    offset: 3,
                    mask: 240,
                    value: 160
                },
            ]
        );
        assert_eq!(
            request(&frame(op::UNSUBSCRIBE, &0x8000_0002u32.to_le_bytes())),
            Request::Unsubscribe { id: 0x8000_0002 }
        );
        assert_eq!(
            request(&frame(op::SEND, &send)),
            Request::Send {
                tag: 9,
                serial: "dongle-a",
                report: &[0, 0xf0, 3],
            }
        );
        let mut widest = vec![9, 0, 0, 0];
        widest.extend(text("a"));
        widest.extend_from_slice(&[0x01; 64]);
        assert!(matches!(
            request(&frame(op::SEND, &widest)),
            Request::Send { report, .. } if report.len() == 64
        ));
    }

    #[test]
    fn malformed_requests_are_rejected_with_their_tag() {
        let rejected = |payload: &[u8], tag: u32, code: u8| {
            assert_eq!(
                decode_request(payload),
                Err(Reject { tag, code }),
                "{payload:02x?}"
            );
        };
        let m = code::MALFORMED;

        rejected(&MAGIC, 0, m);
        rejected(&frame(0x05, &[]), 0, m);
        rejected(&frame(op::DEVICES, &[]), 0, m);
        rejected(&frame(op::LIST, &[0]), 0, m);
        // A truncated tag leaves the tag at 0; a complete one is echoed.
        rejected(&frame(op::SUBSCRIBE, &[1, 0, 0]), 0, m);
        rejected(&frame(op::SUBSCRIBE, &[1, 0, 0, 0]), 1, m);
        rejected(&frame(op::SUBSCRIBE, &[7, 0, 0, 0, 20, b'a']), 7, m);
        // A serial number cut short, or not UTF-8.
        rejected(&frame(op::SUBSCRIBE, &[7, 0, 0, 0, 3, b'a']), 7, m);
        rejected(&frame(op::SUBSCRIBE, &[7, 0, 0, 0, 2, 0xff, b'a', 0]), 7, m);
        rejected(&frame(op::SUBSCRIBE, &[7, 0, 0, 0, 1, b'a']), 7, m);
        // No test, too many tests, a test cut short, an offset outside a report.
        rejected(&frame(op::SUBSCRIBE, &[7, 0, 0, 0, 1, b'a', 0]), 7, m);
        rejected(&frame(op::SUBSCRIBE, &[7, 0, 0, 0, 1, b'a', 17]), 7, m);
        rejected(
            &frame(op::SUBSCRIBE, &[7, 0, 0, 0, 1, b'a', 1, 0, 255]),
            7,
            m,
        );
        rejected(
            &frame(op::SUBSCRIBE, &[7, 0, 0, 0, 1, b'a', 1, 64, 255, 1]),
            7,
            m,
        );
        rejected(
            &frame(op::SUBSCRIBE, &[7, 0, 0, 0, 1, b'a', 1, 0, 255, 1, 0]),
            7,
            m,
        );
        // Unsubscribe takes exactly one ID, and has no tag.
        rejected(&frame(op::UNSUBSCRIBE, &[1, 0, 0, 0, 0]), 0, m);
        rejected(&frame(op::UNSUBSCRIBE, &[]), 0, m);
        // Send reports its tag once the serial number is read.
        rejected(&frame(op::SEND, &[9, 0, 0, 0, 3, b'a']), 9, m);
        rejected(&frame(op::SEND, &[9, 0, 0, 0, 1, 0xff, 0]), 9, m);
        rejected(&frame(op::SEND, &[9, 0, 0, 0, 0]), 9, m);
        let invalid = code::INVALID_REPORT;
        rejected(&frame(op::SEND, &[9, 0, 0, 0, 1, b'a']), 9, invalid);
        let mut widest = 9u32.to_le_bytes().to_vec();
        widest.extend(text("a"));
        widest.extend_from_slice(&[0; 65]);
        assert!(decode_request(&frame(op::SEND, &widest)).is_ok());
        widest.push(1);
        rejected(&frame(op::SEND, &widest), 9, invalid);
    }

    #[test]
    fn answers_match_their_wire_layout() {
        let mut out = Vec::new();
        encode_devices(
            &mut out,
            [
                Device {
                    serial: "a1",
                    dongle: Some("dongle"),
                    vendor_id: Some(0x1209),
                    product_id: Some(0x7690),
                    protocol: 3,
                },
                Device {
                    serial: "b2",
                    dongle: None,
                    vendor_id: None,
                    product_id: None,
                    protocol: 2,
                },
            ],
        );
        assert_eq!(
            out,
            vec![
                0x22,
                0,
                0,
                0,
                b'D',
                b'F',
                b'H',
                b'1',
                op::DEVICES, //
                2,           //
                2,
                b'a',
                b'1',
                6,
                b'd',
                b'o',
                b'n',
                b'g',
                b'l',
                b'e',
                0x09,
                0x12,
                0x90,
                0x76,
                3, //
                2,
                b'b',
                b'2',
                0,
                0,
                0,
                0,
                0,
                2,
            ]
        );
        out.clear();
        encode_devices(&mut out, []);
        assert_eq!(
            out,
            vec![0xa, 0, 0, 0, b'D', b'F', b'H', b'1', op::DEVICES, 0]
        );

        out.clear();
        encode_subscribed(&mut out, 0x0102_0304, 0x8000_0002);
        assert_eq!(
            out,
            vec![
                0x11,
                0,
                0,
                0,
                b'D',
                b'F',
                b'H',
                b'1',
                op::SUBSCRIBED, //
                4,
                3,
                2,
                1,
                2,
                0,
                0,
                0x80
            ]
        );
        out.clear();
        encode_unsubscribed(&mut out, 0x8000_0002);
        assert_eq!(
            out,
            vec![
                0xd,
                0,
                0,
                0,
                b'D',
                b'F',
                b'H',
                b'1',
                op::UNSUBSCRIBED, //
                2,
                0,
                0,
                0x80
            ]
        );
        out.clear();
        encode_sent(&mut out, 9, status::FAILED, 31);
        assert_eq!(
            out,
            vec![
                0x12,
                0,
                0,
                0,
                b'D',
                b'F',
                b'H',
                b'1',
                op::SENT, //
                9,
                0,
                0,
                0,
                status::FAILED,
                31,
                0,
                0,
                0
            ]
        );
        out.clear();
        encode_rejected(
            &mut out,
            op::SUBSCRIBE,
            Reject {
                tag: 7,
                code: code::UNKNOWN_DEVICE,
            },
        );
        assert_eq!(
            out,
            vec![
                0xf,
                0,
                0,
                0,
                b'D',
                b'F',
                b'H',
                b'1',
                op::REJECTED, //
                7,
                0,
                0,
                0,
                op::SUBSCRIBE,
                code::UNKNOWN_DEVICE
            ]
        );
    }

    #[test]
    fn reports_frames_carry_their_counts_and_the_end_of_a_subscription() {
        let mut out = Vec::new();
        let mut reports = ReportsFrame::start(&mut out, 0x8000_0002);
        reports.push(&[0xee, 1, 2]);
        reports.push(&[0x03; 64]);
        assert_eq!(reports.finish(0x1_ffff_ffff, false), Some(2));
        assert_eq!(out.len(), 0x58);
        assert_eq!(
            &out[..19],
            &[
                0x58,
                0,
                0,
                0,
                b'D',
                b'F',
                b'H',
                b'1',
                op::REPORTS, //
                2,
                0,
                0,
                0x80,
                0,
                0xff,
                0xff,
                0xff,
                0xff,
                2
            ]
        );
        assert_eq!(&out[19..23], &[3, 0xee, 1, 2]);
        assert_eq!(out[23], 64);

        out.clear();
        let mut reports = ReportsFrame::start(&mut out, 5);
        reports.push(&[1]);
        reports.finish(1, true);
        assert_eq!(
            out,
            vec![
                0x15,
                0,
                0,
                0,
                b'D',
                b'F',
                b'H',
                b'1',
                op::REPORTS, //
                5,
                0,
                0,
                0,
                REPORTS_CLOSED,
                1,
                0,
                0,
                0,
                1,
                1,
                1
            ]
        );

        // An open subscription with nothing to say writes nothing; a closed one
        // announces the end.
        out.clear();
        ReportsFrame::start(&mut out, 5).finish(9, false);
        assert!(out.is_empty());
        ReportsFrame::start(&mut out, 5).finish(9, true);
        assert_eq!(
            out,
            vec![
                0x13,
                0,
                0,
                0,
                b'D',
                b'F',
                b'H',
                b'1',
                op::REPORTS, //
                5,
                0,
                0,
                0,
                REPORTS_CLOSED,
                9,
                0,
                0,
                0,
                0
            ]
        );
    }

    #[test]
    fn answers_split_like_every_desktop_ipc_frame() {
        let mut out = Vec::new();
        encode_devices(&mut out, []);
        encode_subscribed(&mut out, 1, 2);
        encode_unsubscribed(&mut out, 3);
        encode_sent(&mut out, 4, status::WRITTEN, 64);
        encode_rejected(&mut out, op::LIST, Reject { tag: 0, code: 1 });
        ReportsFrame::start(&mut out, 5).finish(0, true);
        let mut rest = out.as_slice();
        let mut heads = Vec::new();
        while let Some((payload, tail)) = crate::ipc::split(rest).unwrap() {
            assert_eq!(payload[..4], MAGIC);
            heads.push(payload[4]);
            rest = tail;
        }
        assert!(rest.is_empty());
        assert_eq!(
            heads,
            [
                op::DEVICES,
                op::SUBSCRIBED,
                op::UNSUBSCRIBED,
                op::SENT,
                op::REJECTED,
                op::REPORTS
            ]
        );
    }
}
