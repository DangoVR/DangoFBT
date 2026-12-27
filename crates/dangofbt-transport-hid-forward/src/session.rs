//! One authenticated peer. All stream and datagram processing stays on the
//! QUIC driver thread. Device workers never own or lock a Connection.
use std::collections::{BTreeMap, VecDeque};
use std::io;
use std::net::SocketAddr;
use std::sync::{Arc, mpsc};
use std::time::{Duration, Instant};

use dangofbt_host_core::{Control, IngressPort};
use dangofbt_protocol::hid_forward::{ClockSync, Datagram, Descriptor, Frame, MAX_DATAGRAM};
use dangofbt_transport_slimenrf::{DongleLease, FirmwareRoutes, HidTap};
use quinn_proto::{Connection, Dir, Event, SendDatagramError, Side, StreamEvent, StreamId};

use crate::auth::{Admissions, Auth};
use crate::device::{HostPort, UsbOpen, micros};
use crate::identity::{Binding, Identity};
use crate::link::Device;
use crate::settings::MAX_DEVICES;
use crate::streams::{Stream, protocol};
use crate::{Forwarding, RedundancyPolicy, RemoteDongleStatus};

pub(crate) struct Resources {
    pub service: Arc<Forwarding>,
    pub ingress: IngressPort,
    pub firmware: Arc<FirmwareRoutes>,
    pub tap: HidTap,
    pub control: Arc<Control>,
}

/// The QUIC endpoint can be driven with a pair of bounded test channels in
/// place of the engine's hardware receiver, without changing wire behavior.
pub(crate) trait Receivers {
    fn trackers_over_hid(&self) -> bool;
    fn attach(&self, descriptor: Descriptor) -> io::Result<HostPort>;
}

impl Receivers for Resources {
    fn trackers_over_hid(&self) -> bool {
        self.control.trackers_over_hid()
    }

    fn attach(&self, descriptor: Descriptor) -> io::Result<HostPort> {
        HostPort::start(
            &self.service,
            descriptor,
            self.ingress.clone(),
            self.firmware.clone(),
            self.tap.clone(),
        )
    }
}

pub(crate) struct Context<'a> {
    pub service: &'a Arc<Forwarding>,
    pub receivers: &'a dyn Receivers,
    pub identity: &'a Identity,
    pub revision: u64,
    pub admissions: &'a mut Admissions,
    pub retired: &'a mut Vec<DongleLease>,
}

fn control_id() -> StreamId {
    StreamId::new(Side::Client, Dir::Bi, 0)
}

pub(crate) struct Peer {
    pub conn: Connection,
    pub host: bool,
    remote: SocketAddr,
    auth: Option<Auth>,
    expires: Instant,
    ready: bool,
    control: Stream,
    streams: BTreeMap<StreamId, Stream>,
    devices: BTreeMap<StreamId, Device>,
    usb: Option<mpsc::Receiver<UsbOpen>>,
    pending: Option<UsbOpen>,
    clock: ClockSync,
    packets: VecDeque<Datagram>,
    next_generation: u32,
    generations: BTreeMap<StreamId, u32>,
    retired_through: u64,
}

impl Peer {
    pub(crate) fn new(conn: Connection, host: bool, now: Instant) -> Self {
        Self {
            host,
            remote: conn.remote_address(),
            conn,
            auth: None,
            expires: now + Duration::from_secs(10),
            ready: false,
            control: Stream::default(),
            streams: BTreeMap::new(),
            devices: BTreeMap::new(),
            usb: None,
            pending: None,
            clock: ClockSync::default(),
            packets: VecDeque::new(),
            next_generation: 0,
            generations: BTreeMap::new(),
            retired_through: 0,
        }
    }

    pub(crate) fn ready(&self) -> bool {
        self.ready && !self.conn.is_closed()
    }

    pub(crate) fn statuses(&self) -> impl Iterator<Item = RemoteDongleStatus> + '_ {
        self.devices.values().map(|device| {
            let mut status = device.status.clone();
            status.rtt_us = micros(self.conn.rtt());
            if let Some(auth) = &self.auth {
                status.peer = auth.name.clone();
                status.fingerprint = auth.fingerprint();
            }
            status
        })
    }

    pub(crate) fn deadline(&mut self, now: Instant, us: u64) -> Option<Instant> {
        let quic = self.conn.poll_timeout();
        if self.conn.is_closed() {
            return quic;
        }
        let app = if self.ready {
            let probe = self.host.then(|| self.clock.next_probe());
            self.devices
                .values()
                .filter_map(Device::deadline)
                .chain(probe)
                .min()
                .map(|due| now + Duration::from_micros(due.saturating_sub(us)))
        } else {
            self.auth
                .as_ref()
                .and_then(Auth::deadline)
                .or(Some(self.expires))
        };
        quic.into_iter().chain(app).min()
    }

    pub(crate) fn fail(
        &mut self,
        now: Instant,
        ctx: &mut Context<'_>,
        error: io::Error,
    ) -> io::Error {
        if error.kind() == io::ErrorKind::PermissionDenied && !self.conn.is_closed() {
            self.conn.close(now, 2u8.into(), Default::default());
        }
        self.close(now, ctx);
        error
    }

    pub(crate) fn close(&mut self, now: Instant, ctx: &mut Context<'_>) {
        if !self.conn.is_closed() {
            self.conn
                .close(now, 1u8.into(), b"HID session closed".as_slice().into());
        }
        self.ready = false;
        if !self.host {
            ctx.service.lock().usb = None;
        }
        self.auth = None;
        self.usb = None;
        self.pending = None;
        self.packets.clear();
        for (_, device) in std::mem::take(&mut self.devices) {
            if let Some(lease) = device.lease() {
                lease.stop();
                ctx.retired.push(lease);
            }
        }
        self.streams.clear();
    }

    pub(crate) fn request_detach(&mut self) {
        self.usb = None;
        self.pending = None;
        for device in self.devices.values() {
            device.request_detach();
        }
    }

    pub(crate) fn detaching(&self) -> bool {
        self.ready() && !self.streams.is_empty()
    }

    fn authorized(&mut self, ctx: &Context<'_>) {
        if self.ready || !self.auth.as_ref().is_some_and(Auth::ready) {
            return;
        }
        self.ready = true;
        if self.host {
            self.conn
                .set_max_concurrent_streams(Dir::Bi, ((MAX_DEVICES + 1) as u32).into());
        } else {
            let (tx, rx) = mpsc::sync_channel(MAX_DEVICES);
            let mut state = ctx.service.lock();
            if ctx
                .service
                .revision
                .load(std::sync::atomic::Ordering::Acquire)
                == ctx.revision
            {
                state.usb = Some(tx);
                self.usb = Some(rx);
            }
        }
    }

    fn reset(&mut self, id: StreamId, ctx: &mut Context<'_>) -> io::Result<()> {
        if id == control_id() {
            return Err(protocol());
        }
        if let Some(device) = self.devices.remove(&id) {
            if let Some(lease) = device.lease() {
                lease.stop();
                ctx.retired.push(lease);
                self.control.queue(Frame::Preempt {
                    generation: device.generation,
                    reason: 1,
                })?;
            }
            self.packets.retain(|packet|!matches!(packet,Datagram::Motion{generation,..} if *generation==device.generation));
        }
        if self.streams.remove(&id).is_some() {
            let _ = self.conn.send_stream(id).reset(1u8.into());
            let _ = self.conn.recv_stream(id).stop(1u8.into());
        }
        Ok(())
    }

    fn control_frame(
        &mut self,
        frame: Frame,
        now: Instant,
        ctx: &mut Context<'_>,
    ) -> io::Result<()> {
        if !self.ready {
            let auth = self.auth.as_mut().ok_or_else(protocol)?;
            if let Some(reply) = auth.receive(frame, now, ctx.admissions)? {
                self.control.queue(reply)?;
            }
            self.authorized(ctx);
            return Ok(());
        }
        match frame {
            Frame::Preempt { generation, .. } if !self.host => {
                if let Some(id) = self.by_generation(generation) {
                    self.reset(id, ctx)?;
                }
            }
            Frame::Link {
                generation,
                loss_permille,
                jitter_us,
                redundancy,
                ..
            } if !self.host => {
                if let Some(id) = self.by_generation(generation)
                    && let Some(device) = self.devices.get_mut(&id)
                {
                    device.feedback(loss_permille, jitter_us, redundancy)?;
                }
            }
            _ => return Err(protocol()),
        }
        Ok(())
    }

    fn by_generation(&self, generation: u32) -> Option<StreamId> {
        self.devices
            .iter()
            .find_map(|(&id, d)| (d.generation == generation).then_some(id))
    }

    fn receive_stream(
        &mut self,
        id: StreamId,
        now: Instant,
        us: u64,
        ctx: &mut Context<'_>,
    ) -> io::Result<()> {
        if id == control_id() {
            let frames = self
                .control
                .read(&mut self.conn, id)?
                .ok_or_else(protocol)?;
            if self.control.received_fin {
                return Err(protocol());
            }
            for frame in frames {
                self.control_frame(frame, now, ctx)?;
            }
            return Ok(());
        }
        if !self.ready {
            return Err(protocol());
        }
        let Some(stream) = self.streams.get_mut(&id) else {
            return Ok(());
        };
        let Some(frames) = stream.read(&mut self.conn, id)? else {
            return self.reset(id, ctx);
        };
        let fin = stream.received_fin;
        for frame in frames {
            match frame {
                Frame::Attach {
                    generation,
                    descriptor,
                } if self.host && !self.devices.contains_key(&id) => {
                    // Streams may arrive in any order. Compare their monotonically
                    // increasing stream ordinals, never packet arrival order.
                    if id.index() <= self.retired_through
                        || self.generations.iter().any(|(other, g)| {
                            (*other < id && *g >= generation) || (*other > id && *g <= generation)
                        })
                    {
                        return Err(protocol());
                    }
                    self.generations.insert(id, generation);
                    if self.generations.len() > 64
                        && let Some((old, _)) = self.generations.pop_first()
                    {
                        self.retired_through = old.index();
                    }
                    if !descriptor.supported(ctx.receivers.trackers_over_hid())
                        || self.devices.len() >= MAX_DEVICES
                    {
                        self.control.queue(Frame::Preempt {
                            generation,
                            reason: 2,
                        })?;
                        return self.reset(id, ctx);
                    }
                    let port = ctx.receivers.attach(descriptor.clone())?;
                    let device = Device::host(generation, descriptor, port);
                    self.devices.insert(id, device);
                }
                Frame::Detach(_) if self.host && self.devices.contains_key(&id) => {}
                frame => {
                    let device = self.devices.get_mut(&id).ok_or_else(protocol)?;
                    if device.receive(frame, us, &self.clock).is_err() {
                        return self.reset(id, ctx);
                    }
                }
            }
        }
        if fin {
            let Some(stream) = self.streams.get_mut(&id) else {
                return Ok(());
            };
            if (self.host && !stream.detached) || (!self.host && !stream.finishing) {
                return self.reset(id, ctx);
            }
            stream.finishing = true;
            if let Some(device) = self.devices.remove(&id)
                && let Some(lease) = device.lease()
            {
                // Closing the sender drains the last reliable reports before SessionClosed.
                ctx.retired.push(lease);
            }
        }
        Ok(())
    }

    fn read_datagrams(&mut self, us: u64, ctx: &mut Context<'_>) -> io::Result<()> {
        while let Some(data) = self.conn.datagrams().recv() {
            // The first clock probe can race the final AuthResult. Discard
            // unauthorised datagrams without decoding them or replying.
            if !self.ready {
                continue;
            }
            let packet = Datagram::decode(&data).map_err(io::Error::other)?;
            match packet {
                Datagram::Ping { id, t1 } if !self.host => {
                    if self.packets.len() >= 32 {
                        continue;
                    }
                    self.packets.push_back(Datagram::Pong {
                        id,
                        t1,
                        t2: us,
                        t3: us,
                    });
                }
                Datagram::Pong { id, t1, t2, t3 } if self.host => {
                    self.clock.observe(id, t1, t2, t3, us)
                }
                Datagram::Motion { generation, .. } if self.host => {
                    if let Some(id) = self.by_generation(generation)
                        && let Some(device) = self.devices.get_mut(&id)
                        && device.datagram(packet, us, &self.clock).is_err()
                    {
                        self.reset(id, ctx)?;
                    }
                }
                _ => return Err(protocol()),
            }
        }
        Ok(())
    }

    fn open_devices(&mut self) -> io::Result<()> {
        let Some(usb) = &self.usb else { return Ok(()) };
        while self.devices.len() < MAX_DEVICES {
            let Some(device) = self.pending.take().or_else(|| usb.try_recv().ok()) else {
                break;
            };
            let Some(id) = self.conn.streams().open(Dir::Bi) else {
                self.pending = Some(device);
                break;
            };
            self.next_generation = self.next_generation.checked_add(1).ok_or_else(protocol)?;
            let generation = self.next_generation;
            let mut stream = Stream::default();
            stream.queue(Frame::Attach {
                generation,
                descriptor: device.descriptor.normalized_for_wire(),
            })?;
            self.streams.insert(id, stream);
            self.devices.insert(id, Device::relay(generation, device));
        }
        Ok(())
    }

    /// Process events immediately after each UDP read, preserving the socket
    /// arrival clock even when the decoder is still replaying its negotiation buffer.
    pub(crate) fn events(
        &mut self,
        now: Instant,
        us: u64,
        ctx: &mut Context<'_>,
    ) -> io::Result<()> {
        if self.remote != self.conn.remote_address() {
            self.remote = self.conn.remote_address();
            self.clock.reset();
        }
        while let Some(event) = self.conn.poll() {
            match event {
                Event::Connected => {
                    let binding = Binding::new(&self.conn, ctx.identity.fp, self.host)?;
                    let (auth, hello) =
                        Auth::start(ctx.service.clone(), ctx.revision, binding, now)?;
                    self.auth = Some(auth);
                    if let Some(hello) = hello {
                        if self.conn.streams().open(Dir::Bi) != Some(control_id()) {
                            return Err(protocol());
                        }
                        self.control.queue(hello)?;
                    }
                }
                Event::Stream(StreamEvent::Opened { dir: Dir::Bi }) => {
                    if !self.host {
                        return Err(protocol());
                    }
                    while let Some(id) = self.conn.streams().accept(Dir::Bi) {
                        if id != control_id() {
                            if !self.ready || self.streams.len() >= MAX_DEVICES {
                                return Err(protocol());
                            }
                            self.streams.insert(id, Stream::default());
                        }
                        self.receive_stream(id, now, us, ctx)?;
                    }
                }
                Event::Stream(StreamEvent::Readable { id }) => {
                    self.receive_stream(id, now, us, ctx)?
                }
                Event::Stream(StreamEvent::Stopped { id, .. }) => self.reset(id, ctx)?,
                Event::Stream(StreamEvent::Opened { dir: Dir::Uni }) => return Err(protocol()),
                Event::DatagramReceived => self.read_datagrams(us, ctx)?,
                Event::ConnectionLost { reason } => {
                    self.close(now, ctx);
                    // Never reflect peer-provided close text into the UI or logs.
                    return match reason {
                        quinn_proto::ConnectionError::ApplicationClosed(close)
                            if close.error_code.into_inner() == 0 =>
                        {
                            Ok(())
                        }
                        quinn_proto::ConnectionError::ApplicationClosed(close)
                            if close.error_code.into_inner() == 2 =>
                        {
                            Err(io::Error::new(
                                io::ErrorKind::PermissionDenied,
                                "HID pairing denied",
                            ))
                        }
                        quinn_proto::ConnectionError::TimedOut => Err(io::Error::new(
                            io::ErrorKind::TimedOut,
                            "HID connection timed out",
                        )),
                        _ => Err(io::Error::other("HID connection closed by peer")),
                    };
                }
                Event::HandshakeDataReady | Event::DatagramsUnblocked | Event::Stream(_) => {}
            }
        }
        Ok(())
    }

    pub(crate) fn drive(&mut self, now: Instant, us: u64, ctx: &mut Context<'_>) -> io::Result<()> {
        if self.conn.poll_timeout().is_some_and(|due| due <= now) {
            self.conn.handle_timeout(now);
        }
        self.events(now, us, ctx)?;
        if self.conn.is_closed() {
            return Ok(());
        }
        if let Some(auth) = &mut self.auth {
            if auth.revoked() {
                // The other end needs a terminal rejection, while the operator
                // who chose Forget can keep listening without an error banner.
                self.conn.close(now, 2u8.into(), Default::default());
                self.close(now, ctx);
                return Ok(());
            }
            if let Some(message) = auth.poll(now)? {
                self.control.queue(message)?;
            }
            self.authorized(ctx);
        } else if now >= self.expires {
            return Err(io::Error::new(
                io::ErrorKind::TimedOut,
                "HID connection timed out",
            ));
        }
        if self.ready {
            if self.host {
                if let Some(probe) = self.clock.probe(us) {
                    self.packets.push_back(probe);
                }
            } else {
                self.open_devices()?;
            }
            let policy = RedundancyPolicy::from_u8(
                ctx.service
                    .redundancy_policy
                    .load(std::sync::atomic::Ordering::Acquire),
            );
            let mut reset = Vec::new();
            for (&id, device) in &mut self.devices {
                let stream = self.streams.get_mut(&id).ok_or_else(protocol)?;
                if (device.direct && !ctx.receivers.trackers_over_hid())
                    || !device
                        .poll(
                            us,
                            &self.clock,
                            policy,
                            stream,
                            &mut self.control,
                            &mut self.packets,
                        )
                        .unwrap_or(false)
                {
                    reset.push(id);
                }
            }
            for id in reset {
                self.reset(id, ctx)?;
            }
        }
        // Submit reliable data first. Poll QUIC for transmit before allowing
        // datagrams on the next pass, even if write() accepted the whole frame.
        if self.control.pending() {
            self.control.write(&mut self.conn, control_id())?;
        }
        let mut failed = Vec::new();
        for (&id, stream) in &mut self.streams {
            if stream.write(&mut self.conn, id).is_err() {
                failed.push(id);
            }
        }
        for id in failed {
            self.reset(id, ctx)?;
        }
        self.streams.retain(|_, s| !s.received_fin || !s.sent_fin);
        Ok(())
    }

    /// Called after polling reliable transmissions. Keep only fresh batches
    /// and remove piggyback copies before discarding a primary under pressure.
    pub(crate) fn send_datagrams(&mut self, us: u64) -> io::Result<()> {
        if !self.ready() || self.control.pending() || self.streams.values().any(Stream::pending) {
            return Ok(());
        }
        let Some(limit) = self.conn.datagrams().max_size() else {
            return Err(protocol());
        };
        let limit = limit.min(MAX_DATAGRAM);
        while let Some(mut packet) = self.packets.pop_front() {
            if let Datagram::Motion { primary, .. } = &packet
                && primary
                    .reports
                    .first()
                    .is_none_or(|r| us.saturating_sub(r.us) > 30_000)
            {
                continue;
            }
            if let Datagram::Pong { t3, .. } = &mut packet {
                *t3 = us;
            }
            let mut encoded = packet.encode().map_err(io::Error::other)?;
            if (encoded.len() > limit || encoded.len() > self.conn.datagrams().send_buffer_space())
                && let Datagram::Motion { copy, .. } = &mut packet
                && copy.take().is_some()
            {
                encoded = packet.encode().map_err(io::Error::other)?;
            }
            if encoded.len() > limit {
                continue;
            }
            match self.conn.datagrams().send(encoded.into(), false) {
                Ok(()) => {}
                Err(SendDatagramError::Blocked(_)) => {
                    if let Datagram::Motion { copy, .. } = &mut packet {
                        *copy = None;
                    }
                    // One queued primary per device. Prefer the newest report.
                    if let Datagram::Motion { generation, .. } = &packet
                        && !self
                            .packets
                            .iter()
                            .any(|p| matches!(p,Datagram::Motion{generation:g,..} if g==generation))
                    {
                        self.packets.push_front(packet);
                        break;
                    }
                }
                Err(_) => return Err(protocol()),
            }
        }
        Ok(())
    }
}
