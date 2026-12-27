//! Each USB handle is owned by one blocking thread. Only bounded messages
//! and a wakeup cross into the network loop. No write survives a reconnect.
use dangofbt_domain::{CaptureTime, MonoTime, PoseTime};
use dangofbt_host_core::IngressPort;
use dangofbt_protocol::hid::{HID_REPORT_SIZE, HidProtocolVersion};
use dangofbt_protocol::hid_forward::{Classifier, Descriptor, Frame, Report, WriteStatus};
use dangofbt_transport_slimenrf::{
    DongleLease, FirmwareRoutes, HidDeviceTransport, HidReceiverLoop, HidRouting, HidTap,
    ReportTiming,
};
use std::collections::VecDeque;
use std::io;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{
    Arc, Mutex,
    mpsc::{self, Receiver, SyncSender, TryRecvError},
};
use std::thread;
use std::time::{Duration, Instant};

use crate::Forwarding;

pub(crate) const MAX_UNACKED: usize = 8;
const INPUT_QUEUE_CAPACITY: usize = 512;
const MOTION_QUEUE_LIMIT: usize = 192;
const RELAY_MOTION_QUEUE_LIMIT: usize = 256;
const RELAY_HARD_QUEUE_LIMIT: usize = 512;
const POLL: Duration = Duration::from_millis(2);
const ACK_TIMEOUT: Duration = Duration::from_secs(2);

pub(crate) struct InputSender {
    tx: SyncSender<InReport>,
    queued: Arc<AtomicUsize>,
}

pub(crate) struct InputReceiver {
    rx: Receiver<InReport>,
    queued: Arc<AtomicUsize>,
}

pub(crate) fn input_channel() -> (InputSender, InputReceiver) {
    let (tx, rx) = mpsc::sync_channel(INPUT_QUEUE_CAPACITY);
    let queued = Arc::new(AtomicUsize::new(0));
    (
        InputSender {
            tx,
            queued: Arc::clone(&queued),
        },
        InputReceiver { rx, queued },
    )
}

impl InputSender {
    pub(crate) fn send_reliable(
        &self,
        report: InReport,
    ) -> Result<(), mpsc::TrySendError<InReport>> {
        self.queued.fetch_add(1, Ordering::AcqRel);
        self.tx.try_send(report).inspect_err(|_| {
            self.queued.fetch_sub(1, Ordering::AcqRel);
        })
    }

    pub(crate) fn send_motion(&self, report: InReport) -> Result<(), mpsc::TrySendError<InReport>> {
        if self.queued.load(Ordering::Acquire) >= MOTION_QUEUE_LIMIT {
            return Err(mpsc::TrySendError::Full(report));
        }
        self.send_reliable(report)
    }
}

impl InputReceiver {
    pub(crate) fn recv_timeout(
        &self,
        timeout: Duration,
    ) -> Result<InReport, mpsc::RecvTimeoutError> {
        let report = self.rx.recv_timeout(timeout)?;
        self.queued.fetch_sub(1, Ordering::AcqRel);
        Ok(report)
    }

    #[cfg(test)]
    pub(crate) fn try_recv(&self) -> Result<InReport, TryRecvError> {
        let report = self.rx.try_recv()?;
        self.queued.fetch_sub(1, Ordering::AcqRel);
        Ok(report)
    }
}

pub(crate) fn micros(duration: Duration) -> u64 {
    duration.as_micros().try_into().unwrap_or(u64::MAX)
}
pub(crate) fn time(us: u64) -> MonoTime {
    MonoTime::from_elapsed(Duration::from_micros(us))
}

pub(crate) enum UsbEvent {
    Input(Report),
    Ack(u32, WriteStatus),
    Detach(u8),
}

struct RelayQueue {
    events: VecDeque<UsbEvent>,
    inputs: usize,
    mode: HidProtocolVersion,
    sender_closed: bool,
    receiver_closed: bool,
}

pub(crate) struct RelaySender {
    queue: Arc<Mutex<RelayQueue>>,
}

pub(crate) struct RelayReceiver {
    queue: Arc<Mutex<RelayQueue>>,
}

pub(crate) fn relay_channel() -> (RelaySender, RelayReceiver) {
    let queue = Arc::new(Mutex::new(RelayQueue {
        events: VecDeque::with_capacity(RELAY_MOTION_QUEUE_LIMIT),
        inputs: 0,
        mode: HidProtocolVersion::DetectingFirstReport,
        sender_closed: false,
        receiver_closed: false,
    }));
    (
        RelaySender {
            queue: Arc::clone(&queue),
        },
        RelayReceiver { queue },
    )
}

impl RelaySender {
    pub(crate) fn send(&self, event: UsbEvent) -> io::Result<()> {
        let mut q = self.queue.lock().unwrap_or_else(|e| e.into_inner());
        if q.receiver_closed {
            return Err(io::Error::new(
                io::ErrorKind::BrokenPipe,
                "HID relay queue disconnected",
            ));
        }
        match event {
            UsbEvent::Ack(..) | UsbEvent::Detach(..) => q.events.push_back(event),
            UsbEvent::Input(report) => {
                let mode = q.mode;
                let replaceable = Classifier::is_replaceable_motion(mode, report.bytes());
                let evict_oldest_motion = |events: &mut VecDeque<UsbEvent>| {
                    let pos = events.iter().position(|queued| {
                        matches!(
                            queued,
                            UsbEvent::Input(r) if Classifier::is_replaceable_motion(mode, r.bytes())
                        )
                    })?;
                    events.remove(pos)
                };
                if replaceable {
                    if q.inputs >= RELAY_MOTION_QUEUE_LIMIT {
                        // Drop the oldest queued motion report so brief mobile/background
                        // scheduling stalls keep the freshest pose instead of breaking USB.
                        if evict_oldest_motion(&mut q.events).is_some() {
                            q.events.push_back(UsbEvent::Input(report));
                        }
                    } else {
                        q.events.push_back(UsbEvent::Input(report));
                        q.inputs += 1;
                    }
                } else if q.inputs >= RELAY_HARD_QUEUE_LIMIT {
                    if evict_oldest_motion(&mut q.events).is_some() {
                        q.events.push_back(UsbEvent::Input(report));
                    } else {
                        return Err(io::Error::new(
                            io::ErrorKind::BrokenPipe,
                            "HID relay queue full",
                        ));
                    }
                } else {
                    q.events.push_back(UsbEvent::Input(report));
                    q.inputs += 1;
                }
            }
        }
        Ok(())
    }
}

impl Drop for RelaySender {
    fn drop(&mut self) {
        self.queue
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .sender_closed = true;
    }
}

impl RelayReceiver {
    pub(crate) fn set_protocol_mode(&self, mode: HidProtocolVersion) {
        self.queue.lock().unwrap_or_else(|e| e.into_inner()).mode = mode;
    }

    pub(crate) fn try_recv(&self) -> Result<UsbEvent, TryRecvError> {
        let mut q = self.queue.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(event) = q.events.pop_front() {
            if matches!(event, UsbEvent::Input(_)) {
                q.inputs = q.inputs.saturating_sub(1);
            }
            Ok(event)
        } else if q.sender_closed {
            Err(TryRecvError::Disconnected)
        } else {
            Err(TryRecvError::Empty)
        }
    }
}

impl Drop for RelayReceiver {
    fn drop(&mut self) {
        self.queue
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .receiver_closed = true;
    }
}

pub(crate) struct UsbOpen {
    pub descriptor: Descriptor,
    pub events: RelayReceiver,
    pub writes: SyncSender<(u32, [u8; 64])>,
    pub stopped: Arc<AtomicBool>,
}

impl UsbOpen {
    pub(crate) fn set_protocol_mode(&self, mode: HidProtocolVersion) {
        self.events.set_protocol_mode(mode);
    }
}

impl Drop for UsbOpen {
    fn drop(&mut self) {
        self.stopped.store(true, Ordering::Release);
    }
}

impl HidRouting for Forwarding {
    fn forwarding(&self) -> bool {
        self.relay.load(Ordering::Acquire)
    }
    fn local_lease(&self) -> DongleLease {
        self.owners.local()
    }

    fn forward(
        &self,
        device: &mut dyn HidDeviceTransport,
        stop: &mut dyn FnMut() -> bool,
    ) -> io::Result<()> {
        let (vid, pid) = device
            .usb_ids()
            .ok_or_else(|| io::Error::other("missing HID USB IDs"))?;
        let descriptor = Descriptor {
            vid,
            pid,
            serial: device.serial_number().map(str::to_owned),
            product: device.product_string().map(str::to_owned),
            manufacturer: device.manufacturer_string().map(str::to_owned),
        };
        if !descriptor.supported(true) {
            return Err(io::Error::other("unsupported HID device"));
        }
        let descriptor = descriptor.normalized_for_wire();
        let direct = descriptor.is_direct_tracker();
        let (tx, events) = relay_channel();
        let (writes, rx) = mpsc::sync_channel(MAX_UNACKED);
        let stopped = Arc::new(AtomicBool::new(false));
        let usb = UsbOpen {
            descriptor,
            events,
            writes,
            stopped: stopped.clone(),
        };
        let mut usb = Some(usb);
        // Do not even start reading until the host has been authenticated.
        while !stop() {
            let sender = self.lock().usb.clone();
            if let Some(sender) = sender {
                if sender.try_send(usb.take().expect("first attach")).is_err() {
                    return Ok(());
                }
                self.wake();
                break;
            }
            thread::sleep(Duration::from_millis(30));
        }
        let send = |event| -> io::Result<()> {
            tx.send(event)?;
            self.wake();
            Ok(())
        };
        let mut last = Instant::now();
        let mut ota_until = last;
        let mut buf = [0; HID_REPORT_SIZE];
        let mut last_seq = 0;
        'device: while !stop() && !stopped.load(Ordering::Acquire) {
            while let Ok((seq, bytes)) = rx.try_recv() {
                if stopped.load(Ordering::Acquire) || stop() {
                    break 'device;
                }
                if seq <= last_seq {
                    return Err(io::Error::other("repeated USB write sequence"));
                }
                last_seq = seq;
                let status = match device.write_report(&bytes) {
                    Ok(HID_REPORT_SIZE) => WriteStatus::Ok,
                    Err(e) if e.kind() == io::ErrorKind::Unsupported => WriteStatus::Unsupported,
                    _ => WriteStatus::IoError,
                };
                send(UsbEvent::Ack(seq, status))?;
                if status == WriteStatus::IoError {
                    send(UsbEvent::Detach(1))?;
                    return Ok(());
                }
            }
            let len = match device.read_report(&mut buf, POLL) {
                Ok(n) => n,
                Err(e)
                    if matches!(
                        e.kind(),
                        io::ErrorKind::WouldBlock
                            | io::ErrorKind::TimedOut
                            | io::ErrorKind::Interrupted
                    ) =>
                {
                    0
                }
                Err(e) => {
                    let _ = send(UsbEvent::Detach(0));
                    return Err(e);
                }
            };
            let now = Instant::now();
            if len == 0 {
                if !direct && now >= ota_until && now.duration_since(last) >= Duration::from_secs(3)
                {
                    break;
                }
                continue;
            }
            let bytes = buf
                .get(..len)
                .ok_or_else(|| io::Error::other("oversized USB report"))?;
            if bytes.chunks(16).any(|slot| slot.first() == Some(&0xf4)) {
                ota_until = now + Duration::from_secs(15);
            }
            last = now;
            let report = Report::new(micros(now.duration_since(self.started)), bytes)
                .map_err(io::Error::other)?;
            send(UsbEvent::Input(report))?;
        }
        let _ = send(UsbEvent::Detach(if stop() { 2 } else { 0 }));
        Ok(())
    }
}

pub(crate) struct InReport {
    pub report: Report,
    pub timing: ReportTiming,
}

impl InReport {
    pub(crate) fn new(report: Report, arrival: u64, pose: Option<u64>) -> Self {
        Self {
            report,
            timing: ReportTiming {
                captured_at: CaptureTime(time(arrival)),
                pose_time: pose.map(|us| PoseTime(time(us))),
            },
        }
    }
}

pub(crate) enum HostEvent {
    Write(Frame),
    Identified(String),
}

pub(crate) struct HostPort {
    pub lease: DongleLease,
    pub inputs: InputSender,
    pub acks: SyncSender<(u32, WriteStatus)>,
    pub events: Receiver<HostEvent>,
}

impl HostPort {
    pub(crate) fn start(
        service: &Arc<Forwarding>,
        descriptor: Descriptor,
        ingress: IngressPort,
        firmware: Arc<FirmwareRoutes>,
        tap: HidTap,
    ) -> io::Result<Self> {
        let (inputs, rx) = input_channel();
        let (acks, ack) = mpsc::sync_channel(MAX_UNACKED);
        let (tx, events) = mpsc::sync_channel(32);
        let (control_routes, hid_log) = {
            let state = service.lock();
            let runtime = state.runtime.as_ref().expect("registered service");
            (runtime.control_routes.clone(), runtime.hid_log.clone())
        };
        let waker = service.waker.lock().expect("HID waker").clone();
        let lease = service.owners.spawn_remote(move |lease| {
            let transport = RemoteHidTransport {
                descriptor,
                rx,
                ack,
                tx,
                waker,
                seq: 0,
                lease: lease.clone(),
            };
            let mut receiver = HidReceiverLoop::from_ingress(ingress)
                .with_remote_forwarded(true)
                .with_empty_read_limit(None)
                .with_ownership(lease)
                .with_firmware_routes(firmware)
                .with_hid_tap(tap);
            if let Some(routes) = control_routes {
                receiver = receiver.with_control_routes(routes);
            }
            if let Some(log) = hid_log {
                receiver = receiver.with_hid_log(log);
            }
            let _ = receiver.run(transport, || false);
        })?;
        Ok(Self {
            lease,
            inputs,
            acks,
            events,
        })
    }
}

/// A remote USB session uses exactly the same decoder and firmware routes as
/// a local device. One synchronous outstanding write is a strict bound on
/// *unacknowledged* writes and also probes input-only v2 receivers correctly.
pub(crate) struct RemoteHidTransport {
    descriptor: Descriptor,
    rx: InputReceiver,
    ack: Receiver<(u32, WriteStatus)>,
    tx: SyncSender<HostEvent>,
    waker: Option<Arc<mio::Waker>>,
    seq: u32,
    lease: DongleLease,
}

fn disconnected() -> io::Error {
    io::Error::new(
        io::ErrorKind::BrokenPipe,
        "HID link lost, outstanding write outcome indeterminate",
    )
}

impl RemoteHidTransport {
    fn send(&self, event: HostEvent) -> io::Result<()> {
        if self.lease.stopped() {
            return Err(disconnected());
        }
        self.tx.try_send(event).map_err(|_| disconnected())?;
        if let Some(waker) = &self.waker {
            waker.wake()?;
        }
        Ok(())
    }

    fn next(
        &self,
        buf: &mut [u8; 64],
        timeout: Duration,
    ) -> io::Result<Option<(usize, ReportTiming)>> {
        if self.lease.stopped() {
            return Err(disconnected());
        }
        match self.rx.recv_timeout(timeout) {
            Ok(input) if !self.lease.stopped() => {
                let bytes = input.report.bytes();
                buf[..bytes.len()].copy_from_slice(bytes);
                Ok(Some((bytes.len(), input.timing)))
            }
            Err(mpsc::RecvTimeoutError::Timeout) => Ok(None),
            _ => Err(disconnected()),
        }
    }
}

impl HidDeviceTransport for RemoteHidTransport {
    fn read_report(&mut self, buf: &mut [u8; 64], timeout: Duration) -> io::Result<usize> {
        Ok(self.next(buf, timeout)?.map_or(0, |v| v.0))
    }

    fn read_report_timed(
        &mut self,
        buf: &mut [u8; 64],
        timeout: Duration,
        now: &dyn Fn() -> CaptureTime,
    ) -> io::Result<(usize, ReportTiming)> {
        Ok(self
            .next(buf, timeout)?
            .unwrap_or_else(|| (0, now().into())))
    }

    fn write_report(&mut self, buf: &[u8]) -> io::Result<usize> {
        if buf.is_empty() || buf.len() > HID_REPORT_SIZE {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "expected a 1..=64-byte USB output report",
            ));
        }
        let mut bytes = [0u8; HID_REPORT_SIZE];
        bytes[..buf.len()].copy_from_slice(buf);
        self.seq = self.seq.checked_add(1).ok_or_else(disconnected)?;
        self.send(HostEvent::Write(Frame::Out {
            seq: self.seq,
            bytes,
        }))?;
        let deadline = Instant::now() + ACK_TIMEOUT;
        while !self.lease.stopped() {
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                self.lease.stop();
                return Err(io::Error::new(
                    io::ErrorKind::TimedOut,
                    "USB write outcome indeterminate",
                ));
            }
            match self
                .ack
                .recv_timeout(remaining.min(Duration::from_millis(20)))
            {
                Ok((seq, status)) if seq == self.seq => {
                    return match status {
                        WriteStatus::Ok => Ok(buf.len()),
                        WriteStatus::Unsupported => Err(io::ErrorKind::Unsupported.into()),
                        WriteStatus::IoError => Err(io::Error::other("remote USB output failed")),
                    };
                }
                Err(mpsc::RecvTimeoutError::Timeout) => continue,
                _ => break,
            }
        }
        Err(disconnected())
    }
    fn set_protocol_mode(&mut self, mode: HidProtocolVersion) -> io::Result<()> {
        self.send(HostEvent::Write(Frame::Mode(mode)))
    }
    fn dongle_identified(&self, id: &str) {
        let _ = self.send(HostEvent::Identified(id.to_owned()));
    }
    fn usb_ids(&self) -> Option<(u16, u16)> {
        Some((self.descriptor.vid, self.descriptor.pid))
    }
    fn serial_number(&self) -> Option<&str> {
        self.descriptor.serial.as_deref()
    }
    fn product_string(&self) -> Option<&str> {
        self.descriptor.product.as_deref()
    }
    fn manufacturer_string(&self) -> Option<&str> {
        self.descriptor.manufacturer.as_deref()
    }
}

pub(crate) fn next_usb(usb: &UsbOpen) -> io::Result<Option<UsbEvent>> {
    match usb.events.try_recv() {
        Ok(event) => Ok(Some(event)),
        Err(TryRecvError::Empty) => Ok(None),
        Err(TryRecvError::Disconnected) => Err(disconnected()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn relay_queue_drops_oldest_motion_under_stall_and_preserves_reliable_events() {
        let (tx, rx) = relay_channel();
        rx.set_protocol_mode(HidProtocolVersion::LegacyV2);

        let mut reg = [0u8; 64];
        reg[0] = 255;
        reg[1] = 1;
        tx.send(UsbEvent::Input(Report::new(1, &reg).unwrap()))
            .unwrap();

        for i in 0u64..400 {
            let mut motion = [1u8; 64];
            motion[1..9].copy_from_slice(&i.to_le_bytes());
            tx.send(UsbEvent::Input(Report::new(10 + i, &motion).unwrap()))
                .unwrap();
        }
        tx.send(UsbEvent::Ack(7, WriteStatus::Ok)).unwrap();
        tx.send(UsbEvent::Detach(0)).unwrap();

        let mut saw_reg = false;
        let mut saw_ack = false;
        let mut saw_detach = false;
        let mut motion_ids = Vec::new();
        while let Ok(event) = rx.try_recv() {
            match event {
                UsbEvent::Input(report) if report.bytes()[0] == 255 => saw_reg = true,
                UsbEvent::Input(report) => {
                    motion_ids.push(u64::from_le_bytes(report.bytes()[1..9].try_into().unwrap()));
                }
                UsbEvent::Ack(7, WriteStatus::Ok) => saw_ack = true,
                UsbEvent::Detach(0) => saw_detach = true,
                _ => panic!("unexpected event"),
            }
        }
        assert!(saw_reg);
        assert!(saw_ack);
        assert!(saw_detach);
        assert_eq!(motion_ids.len(), RELAY_MOTION_QUEUE_LIMIT - 1);
        assert_eq!(motion_ids.last().copied(), Some(399));
        assert!(motion_ids.windows(2).all(|w| w[0] < w[1]));
    }
}
