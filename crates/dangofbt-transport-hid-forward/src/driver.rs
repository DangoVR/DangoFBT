//! Single-threaded QUIC endpoint. The packet pump is shared by UDP and
//! deterministic loss/reordering tests. Never run blocking HID I/O here.
use std::collections::{HashMap, VecDeque};
use std::io;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, ToSocketAddrs};
use std::sync::atomic::Ordering;
use std::sync::{Arc, mpsc};
use std::thread;
use std::time::{Duration, Instant};

use bytes::BytesMut;
use dangofbt_domain::{ActiveStatus, TrackerStatus};
use dangofbt_host_core::CoreHandle;
use dangofbt_transport_slimenrf::DongleLease;
use mio::{Events, Interest, Poll, Token, Waker, net::UdpSocket};
use quinn_proto::{
    ClientConfig, Connection, ConnectionHandle, DatagramEvent, Endpoint, EndpointConfig, Transmit,
};
use socket2::{Domain, Protocol, Socket, Type};

use crate::{
    Mode,
    auth::Admissions,
    device::micros,
    identity::Identity,
    session::{Context, Peer, Resources},
};

const SOCKET: Token = Token(0);
const WAKE: Token = Token(1);
const MTU: usize = 1200;
const MAX_OUTPUT: usize = 128;
const MAX_PEERS: usize = 16;

pub(crate) struct Packet {
    pub addr: SocketAddr,
    pub bytes: Vec<u8>,
}

struct Network {
    endpoint: Endpoint,
    peers: HashMap<ConnectionHandle, Peer>,
    output: VecDeque<Packet>,
    host: bool,
    last_error: Option<io::Error>,
}

fn queue(output: &mut VecDeque<Packet>, tx: Transmit, mut buf: Vec<u8>) {
    debug_assert!(tx.segment_size.is_none());
    debug_assert!(tx.size <= MTU);
    if tx.size <= MTU && output.len() < MAX_OUTPUT {
        buf.truncate(tx.size);
        output.push_back(Packet {
            addr: tx.destination,
            bytes: buf,
        });
    }
}

fn transmit(conn: &mut Connection, now: Instant, output: &mut VecDeque<Packet>) {
    while output.len() < MAX_OUTPUT {
        let mut buf = Vec::new();
        let Some(tx) = conn.poll_transmit(now, 1, &mut buf) else {
            break;
        };
        queue(output, tx, buf);
    }
}

impl Network {
    fn new(
        host: bool,
        identity: &Identity,
        now: Instant,
        remote: Option<SocketAddr>,
    ) -> io::Result<Self> {
        let mut cfg = EndpointConfig::default();
        cfg.max_udp_payload_size(MTU as u16)
            .map_err(io::Error::other)?;
        #[cfg(test)]
        cfg.rng_seed(Some([if host { 11 } else { 22 }; 32]));
        let server = if host {
            Some(Arc::new(identity.server()?))
        } else {
            None
        };
        let endpoint = Endpoint::new(Arc::new(cfg), server, false, None);
        let peers = HashMap::new();
        let mut network = Self {
            endpoint,
            peers,
            output: VecDeque::new(),
            host,
            last_error: None,
        };
        if let Some(remote) = remote {
            network.connect(now, identity.client()?, remote)?;
        }
        Ok(network)
    }

    fn connect(
        &mut self,
        now: Instant,
        config: ClientConfig,
        remote: SocketAddr,
    ) -> io::Result<()> {
        let (id, conn) = self
            .endpoint
            .connect(now, config, remote, "dangofbt.local")
            .map_err(io::Error::other)?;
        self.peers.insert(id, Peer::new(conn, false, now));
        Ok(())
    }

    fn input(
        &mut self,
        now: Instant,
        us: u64,
        addr: SocketAddr,
        packet: &[u8],
        ctx: &mut Context<'_>,
    ) {
        if packet.len() > MTU {
            return;
        }
        let mut buf = Vec::new();
        match self
            .endpoint
            .handle(now, addr, None, None, BytesMut::from(packet), &mut buf)
        {
            Some(DatagramEvent::ConnectionEvent(id, event)) => {
                if let Some(peer) = self.peers.get_mut(&id) {
                    peer.conn.handle_event(event);
                    if let Err(error) = peer.events(now, us, ctx) {
                        self.last_error = Some(peer.fail(now, ctx, error));
                    }
                }
            }
            Some(DatagramEvent::NewConnection(incoming)) => {
                if !self.host || self.peers.len() >= MAX_PEERS {
                    self.endpoint.ignore(incoming);
                    return;
                }
                match self.endpoint.accept(incoming, now, &mut buf, None) {
                    Ok((id, conn)) => {
                        self.peers.insert(id, Peer::new(conn, true, now));
                    }
                    Err(e) => {
                        if let Some(tx) = e.response {
                            queue(&mut self.output, tx, buf)
                        }
                    }
                }
            }
            Some(DatagramEvent::Response(tx)) => queue(&mut self.output, tx, buf),
            None => {}
        }
    }

    fn drive(&mut self, now: Instant, us: u64, ctx: &mut Context<'_>) -> Instant {
        let mut next = now + Duration::from_millis(100);
        self.peers.retain(|id, peer| {
            if let Err(error) = peer.drive(now, us, ctx) {
                self.last_error = Some(peer.fail(now, ctx, error));
            }
            while let Some(event) = peer.conn.poll_endpoint_events() {
                if let Some(event) = self.endpoint.handle_event(*id, event) {
                    peer.conn.handle_event(event);
                }
            }
            transmit(&mut peer.conn, now, &mut self.output);
            if !peer.conn.is_closed() && self.output.len() < MAX_OUTPUT {
                if let Err(error) = peer.send_datagrams(us) {
                    self.last_error = Some(peer.fail(now, ctx, error));
                }
                transmit(&mut peer.conn, now, &mut self.output);
            }
            if let Some(due) = peer.deadline(now, us) {
                next = next.min(due);
            }
            if peer.conn.is_drained() {
                peer.close(now, ctx);
                false
            } else {
                true
            }
        });
        next
    }

    fn stop(&mut self, now: Instant, ctx: &mut Context<'_>) {
        self.output.clear();
        for peer in self.peers.values_mut() {
            if !peer.conn.is_closed() {
                peer.conn.close(now, 0u8.into(), Default::default());
            }
            peer.close(now, ctx);
            transmit(&mut peer.conn, now, &mut self.output);
        }
    }
}

struct Udp {
    socket: UdpSocket,
    dual: bool,
    blocked: bool,
}

impl Udp {
    fn bind(
        poll: &Poll,
        port: u16,
        loopback: bool,
        remote: Option<SocketAddr>,
    ) -> io::Result<Self> {
        let v6 = remote.map_or(!loopback, |a| a.is_ipv6());
        let open = |v6| -> io::Result<UdpSocket> {
            let addr = if v6 {
                IpAddr::V6(if loopback {
                    Ipv6Addr::LOCALHOST
                } else {
                    Ipv6Addr::UNSPECIFIED
                })
            } else {
                IpAddr::V4(if loopback {
                    Ipv4Addr::LOCALHOST
                } else {
                    Ipv4Addr::UNSPECIFIED
                })
            };
            let socket = Socket::new(
                if v6 { Domain::IPV6 } else { Domain::IPV4 },
                Type::DGRAM,
                Some(Protocol::UDP),
            )?;
            if v6 {
                socket.set_only_v6(false)?;
            }
            socket.set_nonblocking(true)?;
            socket.bind(&SocketAddr::new(addr, port).into())?;
            Ok(UdpSocket::from_std(socket.into()))
        };
        let (mut socket, dual) = match open(v6) {
            Ok(socket) => (socket, v6),
            Err(_) if v6 && remote.is_none() => (open(false)?, false),
            Err(e) => return Err(e),
        };
        poll.registry()
            .register(&mut socket, SOCKET, Interest::READABLE)?;
        Ok(Self {
            socket,
            dual,
            blocked: false,
        })
    }

    fn send(&mut self, poll: &Poll, output: &mut VecDeque<Packet>) -> io::Result<()> {
        while let Some(packet) = output.front() {
            let addr = match (self.dual, packet.addr) {
                (true, SocketAddr::V4(a)) => {
                    SocketAddr::new(a.ip().to_ipv6_mapped().into(), a.port())
                }
                _ => packet.addr,
            };
            match self.socket.send_to(&packet.bytes, addr) {
                Ok(n) if n == packet.bytes.len() => {
                    output.pop_front();
                }
                Ok(_) => return Err(io::ErrorKind::WriteZero.into()),
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => break,
                Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
                // Treat transient path/buffer errors (for example ICMP replies or
                // mobile Wi-Fi power-save blips) as packet loss so QUIC retransmits
                // or closes on idle timeout instead of tearing down USB immediately.
                Err(e) if transient_udp_error(&e) => {
                    output.pop_front();
                }
                Err(e) => return Err(e),
            }
        }
        if self.blocked == output.is_empty() {
            self.blocked = !output.is_empty();
            let interest = if self.blocked {
                Interest::READABLE | Interest::WRITABLE
            } else {
                Interest::READABLE
            };
            poll.registry()
                .reregister(&mut self.socket, SOCKET, interest)?;
        }
        Ok(())
    }
}

fn transient_udp_error(error: &io::Error) -> bool {
    let common = matches!(
        error.kind(),
        io::ErrorKind::ConnectionReset
            | io::ErrorKind::ConnectionRefused
            | io::ErrorKind::HostUnreachable
            | io::ErrorKind::NetworkUnreachable
            | io::ErrorKind::OutOfMemory
    );
    #[cfg(any(target_os = "linux", target_os = "android"))]
    {
        common || matches!(error.raw_os_error(), Some(100 | 105))
    }
    #[cfg(not(any(target_os = "linux", target_os = "android")))]
    {
        common
    }
}

fn clock(shared: &Resources, host: bool) -> u64 {
    if host {
        micros(shared.ingress.now().0.as_duration())
    } else {
        micros(shared.service.started.elapsed())
    }
}

fn publish(shared: &Resources, core: &CoreHandle, net: &mut Network, revision: u64) {
    let mut devices: Vec<_> = net.peers.values().flat_map(Peer::statuses).collect();
    devices.sort_by(|a, b| (&a.fingerprint, a.generation).cmp(&(&b.fingerprint, b.generation)));
    let mut packets = 0;
    let mut bytes = 0;
    for peer in net.peers.values().filter(|peer| peer.ready()) {
        let stats = peer.conn.stats();
        packets += stats.udp_tx.datagrams + stats.udp_rx.datagrams;
        bytes += stats.udp_tx.bytes + stats.udp_rx.bytes;
    }
    if net.host && !devices.is_empty() {
        let overview = core.overview_snapshot();
        for device in &mut devices {
            if let Some(id) = &device.dongle_id {
                // Match receiverLinks on the dongle detail page. Sleeping
                // and disconnected trackers can retain stale loss counters.
                let (sum, count) = overview
                    .trackers
                    .iter()
                    .filter(|row| {
                        row.dongle_id.as_ref().is_some_and(|d| d.0.as_ref() == id)
                            && matches!(
                                row.status,
                                TrackerStatus::Active(ActiveStatus::Ok) | TrackerStatus::Occluded
                            )
                    })
                    .filter_map(|row| row.packet_loss_pct)
                    .fold((0.0_f64, 0_u32), |(sum, n), loss| {
                        (sum + f64::from(loss), n + 1)
                    });
                device.esb_loss_permille = (count != 0)
                    .then(|| (sum / f64::from(count) * 1000.0).round().clamp(0.0, 1000.0) as u16);
            }
        }
    }
    let connected = net.peers.values().any(Peer::ready);
    let mut state = shared.service.lock();
    if shared.service.revision.load(Ordering::Acquire) != revision {
        return;
    }
    state.status.udp_packets = packets;
    state.status.udp_payload_bytes = bytes;
    state.status.devices = devices;
    state.status.connected = connected;
    if let Some(err) = net.last_error.take() {
        state.status.error = Some(err.to_string())
    } else if connected {
        state.status.error = None
    }
}

fn wait(poll: &mut Poll, events: &mut Events, timeout: Duration) -> io::Result<()> {
    match poll.poll(events, Some(timeout)) {
        Err(e) if e.kind() == io::ErrorKind::Interrupted => Ok(()),
        other => other,
    }
}

/// System DNS can block for seconds, including for an absent .local host.
/// Keep at most one lookup per service across Stop/Start. The OS resolver
/// never owns a socket from the driver, a key or a handle to the server.
pub(crate) type Lookup = mpsc::Receiver<io::Result<Vec<SocketAddr>>>;

fn resolve(
    service: &crate::Forwarding,
    target: &str,
    cancelled: impl Fn() -> bool,
) -> io::Result<Option<Vec<SocketAddr>>> {
    if let Ok(addr) = target.parse::<SocketAddr>() {
        return Ok(Some(vec![addr]));
    }
    let mut pending = service.lock().lookup.take();
    loop {
        let stale = pending.is_some();
        let lookup = if let Some(existing) = pending.take() {
            existing
        } else {
            let (send, result) = mpsc::sync_channel(1);
            let name = target.to_owned();
            thread::Builder::new()
                .name("dangofbt-hid-dns".into())
                .spawn(move || {
                    let _ = send.send(name.to_socket_addrs().map(Iterator::collect));
                })?;
            result
        };
        loop {
            if cancelled() {
                service.lock().lookup = Some(lookup);
                return Ok(None);
            }
            match lookup.recv_timeout(Duration::from_millis(50)) {
                Err(mpsc::RecvTimeoutError::Timeout) => continue,
                Err(mpsc::RecvTimeoutError::Disconnected) => {
                    return Err(io::Error::other("HID name lookup failed"));
                }
                // An answer from a previously cancelled connection is obsolete,
                // even for the same name. Resolve again on the current network.
                Ok(_) if stale => break,
                Ok(result) => return result.map(Some),
            }
        }
    }
}

/// A new socket, fresh TLS exporter and new USB channels are mandatory when
/// the local route changes.
fn active(
    poll: &mut Poll,
    events: &mut Events,
    core: &CoreHandle,
    shared: &Resources,
    ctx: &mut Context<'_>,
    attempt: usize,
) -> io::Result<()> {
    let config = shared.service.lock().config.clone();
    let host = config.mode == Mode::Host;
    let loopback = shared.control.bind_loopback_only();
    let remote = if host {
        None
    } else {
        let Some(mut addresses) = resolve(&shared.service, &config.target, || {
            shared.control.is_stopping()
                || shared.service.revision.load(Ordering::Acquire) != ctx.revision
        })?
        else {
            return Ok(());
        };
        addresses.retain(|addr| {
            !addr.ip().is_unspecified()
                && !addr.ip().is_multicast()
                && (!loopback || addr.ip().is_loopback())
        });
        if addresses.is_empty() {
            return Err(io::Error::other("no usable HID host address"));
        }
        Some(addresses[attempt % addresses.len()])
    };
    let mut udp = Udp::bind(poll, if host { config.port } else { 0 }, loopback, remote)?;
    let mut net = Network::new(host, ctx.identity, Instant::now(), remote)?;
    let initial_addresses = if host {
        if loopback {
            vec![crate::LocalAddress {
                interface: "loopback".into(),
                address: SocketAddr::from((Ipv4Addr::LOCALHOST, config.port)).to_string(),
            }]
        } else {
            let lan = dangofbt_host_core::mdns::local_ipv4().ok();
            crate::discovery::local_addresses(config.port, lan)
        }
    } else {
        Vec::new()
    };
    {
        let mut state = shared.service.lock();
        if shared.service.revision.load(Ordering::Acquire) != ctx.revision {
            return Ok(());
        }
        state.status.listening = host;
        if host {
            state.status.local_address = initial_addresses.first().map(|a| a.address.clone());
            state.status.local_addresses = initial_addresses;
        }
    }
    let mut next_status = Instant::now();
    let mut next_log = Instant::now() + Duration::from_secs(10);
    // Winsock reports a truncated datagram as an error. Read the entire
    // packet into one reusable buffer and enforce our MTU in Network::input.
    let mut buffer = vec![0u8; usize::from(u16::MAX)];
    let result = (|| -> io::Result<()> {
        let mut shutdown = None;
        loop {
            if shared.control.is_stopping()
                || shared.service.revision.load(Ordering::Acquire) != ctx.revision
            {
                if host || !net.peers.values().any(Peer::detaching) {
                    break;
                }
                // Preserve final reliable IN and USB acknowledgements on a
                // normal role switch. Never wait indefinitely for a dead path.
                let until = shutdown.get_or_insert_with(|| {
                    shared.service.lock().usb = None;
                    for peer in net.peers.values_mut() {
                        peer.request_detach();
                    }
                    Instant::now() + Duration::from_millis(500)
                });
                if Instant::now() >= *until {
                    break;
                }
            }
            let mut drained = false;
            for _ in 0..128 {
                match udp.socket.recv_from(&mut buffer) {
                    Ok((len, addr)) => {
                        let now = Instant::now();
                        let us = clock(shared, host);
                        let addr = if let IpAddr::V4(ip) = addr.ip().to_canonical() {
                            SocketAddr::new(ip.into(), addr.port())
                        } else {
                            addr
                        };
                        net.input(now, us, addr, &buffer[..len], ctx);
                    }
                    Err(e) if e.kind() == io::ErrorKind::WouldBlock => {
                        drained = true;
                        break;
                    }
                    Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
                    // UDP can surface a prior send's ICMP error or a transient
                    // Wi-Fi power-save error on the next read.
                    Err(e) if transient_udp_error(&e) => continue,
                    Err(e) => return Err(e),
                }
            }
            let now = Instant::now();
            let next = net.drive(now, clock(shared, host), ctx);
            udp.send(poll, &mut net.output)?;
            if !host
                && let Some(denied) = net
                    .last_error
                    .take_if(|e| e.kind() == io::ErrorKind::PermissionDenied)
            {
                shared.service.rejected(ctx.revision, &denied)?;
                break;
            }
            if now >= next_status || net.last_error.is_some() {
                publish(shared, core, &mut net, ctx.revision);
                next_status = now + Duration::from_millis(200);
            }
            if now >= next_log {
                let status = shared.service.status();
                for d in status.devices {
                    shared.control.logs().info("hid-forward", format!(
                        "device {} RTT {} us, OWD {:?} us, jitter {} us, network loss {}‰, ESB loss {:?}‰, copy {}, recovered {}, reliable {}, motion {}, session UDP {} packets {} payload bytes",
                        d.generation, d.rtt_us, d.owd_us, d.jitter_us, d.loss_permille, d.esb_loss_permille,
                        d.redundancy, d.recovered, d.reliable, d.motion, status.udp_packets, status.udp_payload_bytes
                    ));
                }
                next_log = now + Duration::from_secs(10);
            }
            ctx.retired.retain(|lease| {
                if lease.finished() {
                    lease.join();
                    false
                } else {
                    true
                }
            });
            if !host && net.peers.values().all(|peer| peer.conn.is_closed()) {
                break;
            }
            if drained {
                let timeout = next
                    .min(next_status)
                    .min(shutdown.unwrap_or(next))
                    .saturating_duration_since(Instant::now());
                wait(poll, events, timeout)?;
            }
        }
        Ok(())
    })();
    net.stop(Instant::now(), ctx);
    let _ = udp.send(poll, &mut net.output);
    let _ = poll.registry().deregister(&mut udp.socket);
    let mut state = shared.service.lock();
    state.status.listening = false;
    state.status.connected = false;
    state.status.local_address = None;
    state.status.local_addresses.clear();
    state.status.devices.clear();
    state.status.udp_packets = 0;
    state.status.udp_payload_bytes = 0;
    state.usb = None;
    result
}

pub(crate) fn run(shared: Resources, core: CoreHandle) -> io::Result<()> {
    let mut poll = Poll::new()?;
    let mut events = Events::with_capacity(32);
    let waker = Arc::new(Waker::new(poll.registry(), WAKE)?);
    *shared.service.waker.lock().expect("HID waker") = Some(waker);
    let mut retired: Vec<DongleLease> = Vec::new();
    let mut admissions = Admissions::default();
    let mut attempt = 0;
    while !shared.control.is_stopping() {
        let revision = shared.service.revision.load(Ordering::Acquire);
        let identity = {
            let state = shared.service.lock();
            if !state.enabled() {
                break;
            }
            if state.config.mode == Mode::Off {
                None
            } else {
                state.identity.clone()
            }
        };
        if let Some(identity) = identity {
            let mut ctx = Context {
                service: &shared.service,
                receivers: &shared,
                identity: &identity,
                revision,
                admissions: &mut admissions,
                retired: &mut retired,
            };
            let result = active(&mut poll, &mut events, &core, &shared, &mut ctx, attempt);
            if let Err(e) = result {
                let mut state = shared.service.lock();
                if shared.service.revision.load(Ordering::Acquire) == revision {
                    if state.status.error.as_deref() != Some(&e.to_string()) {
                        shared
                            .control
                            .logs()
                            .warn("hid-forward", format!("HID link unavailable: {e}"));
                    }
                    state.status.error = Some(e.to_string());
                }
            }
        }
        for lease in retired.drain(..) {
            lease.join();
        }
        if shared.service.revision.load(Ordering::Acquire) != revision {
            attempt = 0;
            continue;
        }
        attempt = attempt.wrapping_add(1);
        if !shared.control.is_stopping() {
            wait(&mut poll, &mut events, Duration::from_millis(500))?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;
