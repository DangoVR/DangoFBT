//! Ordered device-stream state and datagrams share a generation and epoch.
use std::collections::VecDeque;
use std::io;

use dangofbt_protocol::hid::HidProtocolVersion;
use dangofbt_protocol::hid_forward::{
    BatchSender, Classifier, ClockSync, Datagram, Delivery, Descriptor, Frame, LinkStats,
    MotionReceiver, Redundancy,
};
use dangofbt_transport_slimenrf::DongleLease;

use crate::device::{HostEvent, HostPort, InReport, MAX_UNACKED, UsbEvent, UsbOpen, next_usb};
use crate::streams::{Stream, protocol};
use crate::{RedundancyPolicy, RemoteDongleStatus};

pub(crate) struct Device {
    pub generation: u32,
    pub status: RemoteDongleStatus,
    pub direct: bool,
    pub side: Side,
}

pub(crate) enum Side {
    Host(Box<Receiving>),
    Relay(Box<Sending>),
}

pub(crate) struct Receiving {
    port: HostPort,
    motion: MotionReceiver,
    epoch: u32,
    clock_floor: u64,
    next_feedback: u64,
    previous: LinkStats,
    redundancy: Redundancy,
    policy: RedundancyPolicy,
    last_write: u32,
    acked: u32,
}

pub(crate) struct Sending {
    usb: UsbOpen,
    classifier: Classifier,
    epoch: u32,
    batch: BatchSender,
    last_write: u32,
    acked: u32,
    detached: bool,
}

impl Device {
    pub(crate) fn host(generation: u32, d: Descriptor, port: HostPort) -> Self {
        let status = RemoteDongleStatus {
            generation,
            product: d.product.clone().unwrap_or_default(),
            ..Default::default()
        };
        let direct = d.is_direct_tracker();
        Self {
            generation,
            status,
            direct,
            side: Side::Host(Box::new(Receiving {
                port,
                motion: MotionReceiver::default(),
                epoch: 0,
                clock_floor: 0,
                next_feedback: 0,
                previous: LinkStats::default(),
                redundancy: Redundancy::Off,
                policy: RedundancyPolicy::Auto,
                last_write: 0,
                acked: 0,
            })),
        }
    }

    pub(crate) fn relay(generation: u32, usb: UsbOpen) -> Self {
        let d = &usb.descriptor;
        let status = RemoteDongleStatus {
            generation,
            product: d.product.clone().unwrap_or_default(),
            dongle_id: d.serial.clone(),
            ..Default::default()
        };
        Self {
            generation,
            status,
            direct: d.is_direct_tracker(),
            side: Side::Relay(Box::new(Sending {
                usb,
                classifier: Classifier::default(),
                epoch: 0,
                batch: BatchSender::default(),
                last_write: 0,
                acked: 0,
                detached: false,
            })),
        }
    }

    /// Stop accepting writes and let the USB owner send any in-flight ACK
    /// before its terminal Detach. The driver bounds this drain on shutdown.
    pub(crate) fn request_detach(&self) {
        if let Side::Relay(tx) = &self.side {
            tx.usb
                .stopped
                .store(true, std::sync::atomic::Ordering::Release);
        }
    }

    pub(crate) fn lease(&self) -> Option<DongleLease> {
        if let Side::Host(rx) = &self.side {
            Some(rx.port.lease.clone())
        } else {
            None
        }
    }

    pub(crate) fn deadline(&self) -> Option<u64> {
        match &self.side {
            Side::Host(rx) => Some(
                rx.motion
                    .deadline()
                    .unwrap_or(u64::MAX)
                    .min(rx.next_feedback),
            ),
            Side::Relay(tx) => tx.batch.deadline(),
        }
    }

    pub(crate) fn feedback(
        &mut self,
        loss_permille: u16,
        jitter_us: u32,
        redundancy: u8,
    ) -> io::Result<()> {
        let Side::Relay(tx) = &mut self.side else {
            return Err(protocol());
        };
        self.status.loss_permille = loss_permille;
        self.status.jitter_us = jitter_us;
        self.status.redundancy = redundancy;
        tx.batch.high_jitter = jitter_us >= 2_000;
        tx.batch.redundancy = match redundancy {
            0 => Redundancy::Off,
            1 => Redundancy::Copy1,
            2 => Redundancy::Copy2,
            _ => return Err(protocol()),
        };
        Ok(())
    }

    pub(crate) fn receive(
        &mut self,
        frame: Frame,
        arrival: u64,
        clock: &ClockSync,
    ) -> io::Result<()> {
        match (&mut self.side, frame) {
            (Side::Host(rx), Frame::Reliable { epoch, report }) => {
                if epoch < rx.epoch || epoch > rx.epoch.saturating_add(1) {
                    return Err(protocol());
                }
                let pose = rx.pose_us(report.us, arrival, clock);
                rx.port
                    .inputs
                    .send_reliable(InReport::new(report, arrival, pose))
                    .map_err(|_| protocol())?;
                self.status.reliable += 1;
                // This queue has a single consumer. A released datagram can
                // never overtake the reliable report that enabled its epoch.
                rx.epoch = epoch;
                rx.motion.apply(epoch, arrival);
                rx.dispatch(None, arrival, clock, &mut self.status)?;
            }
            (Side::Host(rx), Frame::Ack { seq, status })
                if seq == rx.last_write && seq > rx.acked =>
            {
                rx.acked = seq;
                rx.port
                    .acks
                    .try_send((seq, status))
                    .map_err(|_| protocol())?;
            }
            (Side::Relay(tx), Frame::Mode(mode)) => {
                tx.classifier.set_mode(mode);
                tx.usb.set_protocol_mode(mode);
            }
            (Side::Relay(tx), Frame::Out { seq, bytes })
                if tx.last_write.checked_add(1) == Some(seq)
                    && (seq - tx.acked) as usize <= MAX_UNACKED =>
            {
                tx.last_write = seq;
                if !tx.detached && !tx.usb.stopped.load(std::sync::atomic::Ordering::Acquire) {
                    tx.usb
                        .writes
                        .try_send((seq, bytes))
                        .map_err(|_| protocol())?;
                }
            }
            _ => return Err(protocol()),
        }
        Ok(())
    }

    pub(crate) fn datagram(
        &mut self,
        data: Datagram,
        arrival: u64,
        clock: &ClockSync,
    ) -> io::Result<()> {
        let Side::Host(rx) = &mut self.side else {
            return Err(protocol());
        };
        rx.dispatch(Some(data), arrival, clock, &mut self.status)
    }

    /// Returns false if the host should reset this device only.
    pub(crate) fn poll(
        &mut self,
        now: u64,
        clock: &ClockSync,
        policy: RedundancyPolicy,
        stream: &mut Stream,
        control: &mut Stream,
        packets: &mut VecDeque<Datagram>,
    ) -> io::Result<bool> {
        match &mut self.side {
            Side::Host(rx) => {
                if rx.port.lease.stopped() {
                    return Ok(false);
                }
                loop {
                    use std::sync::mpsc::TryRecvError;
                    let event = match rx.port.events.try_recv() {
                        Ok(event) => event,
                        Err(TryRecvError::Empty) => break,
                        Err(TryRecvError::Disconnected) => return Ok(false),
                    };
                    match event {
                        HostEvent::Identified(id) => self.status.dongle_id = Some(id),
                        HostEvent::Write(frame) => {
                            match &frame {
                                Frame::Mode(mode) => rx.motion.v3 = *mode == HidProtocolVersion::V3,
                                Frame::Out { seq, .. } => rx.last_write = *seq,
                                _ => return Err(protocol()),
                            }
                            stream.queue(frame)?;
                        }
                    }
                }
                rx.dispatch(None, now, clock, &mut self.status)?;
                if now >= rx.next_feedback {
                    rx.policy = policy;
                    let s = rx.motion.stats;
                    let delta = LinkStats {
                        observed: s.observed - rx.previous.observed,
                        missing: s.missing - rx.previous.missing,
                        bursts: s.bursts - rx.previous.bursts,
                        ..LinkStats::default()
                    };
                    if delta.observed > 0 {
                        // Smooth the short feedback window so isolated losses
                        // don't switch redundancy off on the very next tick.
                        self.status.loss_permille =
                            (self.status.loss_permille * 3 + delta.loss_permille()) / 4;
                        rx.redundancy = rx
                            .redundancy
                            .update(self.status.loss_permille, delta.bursts != 0);
                    }
                    let effective = policy.resolve(rx.redundancy);
                    self.status.recovered = s.recovered;
                    self.status.lost = s.lost;
                    self.status.jitter_us = s.jitter_us;
                    self.status.redundancy = effective as u8;
                    control.queue(Frame::Link {
                        generation: self.generation,
                        loss_permille: self.status.loss_permille,
                        bursts: delta.bursts.min(255) as u8,
                        jitter_us: s.jitter_us,
                        redundancy: self.status.redundancy,
                    })?;
                    rx.previous = s;
                    rx.next_feedback = now.saturating_add(200_000);
                } else if rx.policy != policy {
                    rx.policy = policy;
                    let effective = policy.resolve(rx.redundancy);
                    self.status.redundancy = effective as u8;
                    control.queue(Frame::Link {
                        generation: self.generation,
                        loss_permille: self.status.loss_permille,
                        bursts: 0,
                        jitter_us: self.status.jitter_us,
                        redundancy: self.status.redundancy,
                    })?;
                }
            }
            Side::Relay(tx) => {
                if tx.detached {
                    return Ok(true);
                }
                for _ in 0..128 {
                    let Some(event) = next_usb(&tx.usb)? else {
                        break;
                    };
                    match event {
                        UsbEvent::Input(report) => match tx.classifier.classify(report.bytes()) {
                            Delivery::Motion => {
                                if tx.batch.must_flush(report.us) {
                                    tx.flush(self.generation, packets)
                                }
                                tx.batch.push(report).map_err(|_| protocol())?;
                                if tx.batch.due(now) {
                                    tx.flush(self.generation, packets)
                                }
                                self.status.motion += 1;
                            }
                            Delivery::Reliable { changes_state } => {
                                tx.flush(self.generation, packets);
                                if changes_state {
                                    tx.epoch = tx.epoch.checked_add(1).ok_or_else(protocol)?;
                                }
                                stream.queue(Frame::Reliable {
                                    epoch: tx.epoch,
                                    report,
                                })?;
                                self.status.reliable += 1;
                            }
                        },
                        UsbEvent::Ack(seq, status) => {
                            stream.queue(Frame::Ack { seq, status })?;
                            tx.acked = seq;
                        }
                        UsbEvent::Detach(reason) => {
                            tx.flush(self.generation, packets);
                            tx.detached = true;
                            stream.queue(Frame::Detach(reason))?;
                            break;
                        }
                    }
                }
                if tx.batch.due(now) {
                    tx.flush(self.generation, packets)
                }
            }
        }
        Ok(true)
    }
}

impl Sending {
    fn flush(&mut self, generation: u32, packets: &mut VecDeque<Datagram>) {
        if let Some(batch) = self.batch.flush(generation, self.epoch) {
            if packets.len() >= 32 {
                packets.pop_front();
            }
            packets.push_back(batch);
        }
    }
}

impl Receiving {
    fn pose_us(&mut self, relay_us: u64, arrival: u64, clock: &ClockSync) -> Option<u64> {
        match clock.pose_us(relay_us, arrival) {
            Some(raw) => Some(raw.max(self.clock_floor)),
            None => {
                self.clock_floor = self.clock_floor.max(arrival);
                None
            }
        }
    }

    fn dispatch(
        &mut self,
        data: Option<Datagram>,
        now: u64,
        clock: &ClockSync,
        status: &mut RemoteDongleStatus,
    ) -> io::Result<()> {
        let mut result = Ok(());
        let clock_floor = &mut self.clock_floor;
        let inputs = &self.port.inputs;
        let emit = |batch: dangofbt_protocol::hid_forward::Batch, arrival: u64| {
            for report in batch.reports {
                if clock.stale(report.us, arrival) {
                    continue;
                }
                let pose = match clock.pose_us(report.us, arrival) {
                    Some(raw) => {
                        status.owd_us = Some(arrival.saturating_sub(raw));
                        Some(raw.max(*clock_floor))
                    }
                    None => {
                        *clock_floor = (*clock_floor).max(arrival);
                        None
                    }
                };
                match inputs.send_motion(InReport::new(report, arrival, pose)) {
                    Ok(()) => status.motion += 1,
                    // Lossy motion may be discarded under decoder pressure.
                    // Never tear down other devices or starve reliable frames.
                    Err(std::sync::mpsc::TrySendError::Full(_)) => break,
                    Err(std::sync::mpsc::TrySendError::Disconnected(_)) => {
                        result = Err(protocol());
                        break;
                    }
                }
            }
        };
        if let Some(Datagram::Motion { primary, copy, .. }) = data {
            self.motion.receive(primary, copy, now, emit);
        } else {
            self.motion.drain(now, emit);
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dangofbt_protocol::hid_forward::WriteStatus;
    use std::sync::{Arc, atomic::AtomicBool, mpsc};

    #[test]
    fn outstanding_write_bound_includes_writes_already_taken_by_usb() {
        let (sender, events) = crate::device::relay_channel();
        let (writes, usb) = mpsc::sync_channel(MAX_UNACKED);
        let mut device = Device::relay(
            1,
            UsbOpen {
                descriptor: Descriptor {
                    serial: None,
                    product: None,
                    manufacturer: None,
                    vid: 0x1209,
                    pid: 0x7690,
                },
                events,
                writes,
                stopped: Arc::new(AtomicBool::new(false)),
            },
        );
        let clock = ClockSync::default();
        let out = |seq| Frame::Out {
            seq,
            bytes: [0; 64],
        };
        let limit = MAX_UNACKED as u32;
        for seq in 1..=limit {
            device.receive(out(seq), 0, &clock).unwrap();
            assert_eq!(usb.try_recv().unwrap().0, seq);
        }
        assert!(device.receive(out(limit + 1), 0, &clock).is_err());
        sender.send(UsbEvent::Ack(1, WriteStatus::Ok)).unwrap();
        device
            .poll(
                1,
                &clock,
                RedundancyPolicy::Auto,
                &mut Stream::default(),
                &mut Stream::default(),
                &mut VecDeque::new(),
            )
            .unwrap();
        device.receive(out(limit + 1), 1, &clock).unwrap();
        assert!(device.receive(out(limit + 2), 1, &clock).is_err());
    }

    #[test]
    fn full_motion_backlog_still_admits_reliable_reports_and_avoids_clock_rewind() {
        use crate::device::input_channel;
        use dangofbt_protocol::hid_forward::{Batch, Report};
        let (inputs, rx) = input_channel();
        let (acks, _ack_rx) = mpsc::sync_channel(MAX_UNACKED);
        let (_event_tx, events) = mpsc::sync_channel(8);
        let port = HostPort {
            lease: dangofbt_transport_slimenrf::DongleArbitrator::default().local(),
            inputs,
            acks,
            events,
        };
        let mut device = Device::host(
            1,
            Descriptor {
                serial: Some("rx".into()),
                product: None,
                manufacturer: None,
                vid: 0x1209,
                pid: 0x7690,
            },
            port,
        );
        let mut clock = ClockSync::default();
        // Send an unconverged motion report at arrival = 200_000 us.
        let report = |us| Report::new(us, &[1; 64]).unwrap();
        device
            .datagram(
                Datagram::Motion {
                    generation: 1,
                    primary: Batch {
                        epoch: 0,
                        seq: 0,
                        reports: vec![report(200_000)],
                    },
                    copy: None,
                },
                200_000,
                &clock,
            )
            .unwrap();
        let first = rx.try_recv().unwrap();
        assert_eq!(first.timing.pose_time, None);

        // Converge the clock with 20 ms OWD (40 ms RTT, 0 offset).
        for i in 0..3 {
            let t1 = i * 100_000;
            let Datagram::Ping { id, t1 } = clock.probe(t1).unwrap() else {
                panic!()
            };
            clock.observe(id, t1, t1 + 20_000, t1 + 20_000, t1 + 40_000);
        }

        // Next fresh report arrives at 204_000 (raw pose = 184_000 < 200_000 floor)
        // and must stay >= 200_000 while reporting the true 20 ms OWD.
        device
            .datagram(
                Datagram::Motion {
                    generation: 1,
                    primary: Batch {
                        epoch: 0,
                        seq: 1,
                        reports: vec![report(184_000)],
                    },
                    copy: None,
                },
                204_000,
                &clock,
            )
            .unwrap();
        let converged = rx.try_recv().unwrap();
        assert_eq!(
            converged.timing.pose_time.map(|t| t.0.as_duration()),
            Some(std::time::Duration::from_micros(200_000))
        );
        assert_eq!(device.status.owd_us, Some(20_000));

        // Flood more than 256 motion reports without draining rx, then send Reliable.
        for seq in 2..300u32 {
            let arrival = 220_000 + u64::from(seq) * 1_000;
            device
                .datagram(
                    Datagram::Motion {
                        generation: 1,
                        primary: Batch {
                            epoch: 0,
                            seq,
                            reports: vec![report(arrival - 20_000)],
                        },
                        copy: None,
                    },
                    arrival,
                    &clock,
                )
                .unwrap();
        }
        device
            .receive(
                Frame::Reliable {
                    epoch: 1,
                    report: Report::new(500_000, &[0xf0; 64]).unwrap(),
                },
                520_000,
                &clock,
            )
            .unwrap();
        assert_eq!(device.status.reliable, 1);
    }

    #[test]
    fn forced_redundancy_policy_overrides_adaptive_mode_immediately() {
        use crate::device::input_channel;
        let (inputs, _rx) = input_channel();
        let (acks, _ack_rx) = mpsc::sync_channel(MAX_UNACKED);
        let (_event_tx, events) = mpsc::sync_channel(8);
        let port = HostPort {
            lease: dangofbt_transport_slimenrf::DongleArbitrator::default().local(),
            inputs,
            acks,
            events,
        };
        let mut device = Device::host(
            1,
            Descriptor {
                serial: Some("rx".into()),
                product: None,
                manufacturer: None,
                vid: 0x1209,
                pid: 0x7690,
            },
            port,
        );
        let clock = ClockSync::default();
        let mut stream = Stream::default();
        let mut control = Stream::default();
        let mut packets = VecDeque::new();

        // Initial poll at t = 10_000 with Auto keeps redundancy at Off (0).
        device
            .poll(
                10_000,
                &clock,
                RedundancyPolicy::Auto,
                &mut stream,
                &mut control,
                &mut packets,
            )
            .unwrap();
        assert_eq!(device.status.redundancy, 0);

        // Policy change to Copy2 emits immediately even before the 200 ms feedback deadline.
        device
            .poll(
                20_000,
                &clock,
                RedundancyPolicy::Copy2,
                &mut stream,
                &mut control,
                &mut packets,
            )
            .unwrap();
        assert_eq!(device.status.redundancy, 2);

        device
            .poll(
                30_000,
                &clock,
                RedundancyPolicy::Copy1,
                &mut stream,
                &mut control,
                &mut packets,
            )
            .unwrap();
        assert_eq!(device.status.redundancy, 1);

        device
            .poll(
                40_000,
                &clock,
                RedundancyPolicy::Off,
                &mut stream,
                &mut control,
                &mut packets,
            )
            .unwrap();
        assert_eq!(device.status.redundancy, 0);
    }
}
