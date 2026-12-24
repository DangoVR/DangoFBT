//! Two production endpoints on a virtual clock. Only the UDP path and USB
//! device/decoder are replaced. The same stream, TLS, clock, admission, epoch,
//! link feedback and retransmission machinery runs here as on the wire.
use std::{cell::RefCell, collections::BTreeMap, fs, path::PathBuf, sync::mpsc};

use super::*;
use crate::{
    Forwarding,
    device::{HostEvent, HostPort, InputReceiver, UsbEvent, UsbOpen, input_channel},
    identity::{encode, random, transport},
    session::Receivers,
};
use dangofbt_protocol::{
    hid::HidProtocolVersion,
    hid_forward::{Descriptor, Frame, Report, WriteStatus},
};
use quinn_proto::congestion::BbrConfig;

const RELAY: &str = "192.0.2.1:32100";
const HOST: &str = "192.0.2.2:21120";

#[test]
fn stop_interrupts_dns_and_a_new_connection_discards_the_old_answer() {
    let node = Node::new(Instant::now(), None, false, false);
    let (tx, pending) = mpsc::sync_channel(1);
    node.service.lock().lookup = Some(pending);
    let service = &node.service;
    assert!(
        resolve(service, "localhost:21120", || true)
            .unwrap()
            .is_none()
    );
    // Numeric addresses bypass even a still-blocked resolver.
    let direct = resolve(service, HOST, || false).unwrap().unwrap();
    assert_eq!(direct, vec![HOST.parse::<SocketAddr>().unwrap()]);
    tx.send(Ok(direct)).unwrap();
    let fresh = resolve(service, "localhost:21120", || false)
        .unwrap()
        .unwrap();
    assert!(fresh.iter().any(|addr| addr.ip().is_loopback()));
    assert!(
        !fresh
            .iter()
            .any(|addr| *addr == HOST.parse::<SocketAddr>().unwrap())
    );
    assert!(service.lock().lookup.is_none());
}

struct Decoder {
    events: mpsc::SyncSender<HostEvent>,
    inputs: InputReceiver,
    acks: mpsc::Receiver<(u32, WriteStatus)>,
}

#[derive(Default)]
struct Hardware(RefCell<Option<Decoder>>);

impl Receivers for Hardware {
    fn trackers_over_hid(&self) -> bool {
        false
    }
    fn attach(&self, descriptor: Descriptor) -> io::Result<HostPort> {
        assert_eq!(descriptor.serial.as_deref(), Some("lab"));
        let (events, requests) = mpsc::sync_channel(32);
        let (inputs, reports) = input_channel();
        let (acks, replies) = mpsc::sync_channel(8);
        events
            .try_send(HostEvent::Write(Frame::Mode(HidProtocolVersion::LegacyV2)))
            .unwrap();
        let decoder = Decoder {
            events,
            inputs: reports,
            acks: replies,
        };
        assert!(self.0.replace(Some(decoder)).is_none());
        Ok(HostPort {
            inputs,
            acks,
            events: requests,
            lease: dangofbt_transport_slimenrf::DongleArbitrator::default().local(),
        })
    }
}

struct Node {
    dir: PathBuf,
    service: Arc<Forwarding>,
    identity: Arc<Identity>,
    addr: SocketAddr,
    net: Network,
    admissions: Admissions,
    hardware: Hardware,
}

impl Node {
    fn new(now: Instant, link: Option<&str>, bbr: bool, limited: bool) -> Self {
        let dir =
            std::env::temp_dir().join(format!("hid-sim-{}", encode(&random::<12>().unwrap())));
        let service = Arc::new(Forwarding::load(&dir));
        if let Some(uri) = link {
            service.connect(HOST, Some(uri), "relay").unwrap();
        } else {
            service.host(21120, "host").unwrap();
            service.lock().status.listening = true;
        }
        let identity = service.lock().identity.clone().unwrap();
        let host = link.is_none();
        let mut net = Network::new(host, &identity, now, None).unwrap();
        if !host {
            let mut client = identity.client().unwrap();
            let mut cfg = transport(false);
            if bbr {
                Arc::get_mut(&mut cfg)
                    .unwrap()
                    .congestion_controller_factory(Arc::new(BbrConfig::default()));
            }
            if limited {
                // Less than two 64-byte reliable reports. Force partial writes.
                Arc::get_mut(&mut cfg).unwrap().send_window(125);
            }
            client.transport_config(cfg);
            net.connect(now, client, HOST.parse().unwrap()).unwrap();
        }
        Self {
            dir,
            service,
            identity,
            net,
            addr: if host { HOST } else { RELAY }.parse().unwrap(),
            admissions: Admissions::default(),
            hardware: Hardware::default(),
        }
    }

    fn step(&mut self, now: Instant, us: u64, wire: &mut Wire) {
        let mut retired = Vec::new();
        let mut ctx = Context {
            service: &self.service,
            identity: &self.identity,
            receivers: &self.hardware,
            revision: self.service.revision.load(Ordering::Acquire),
            admissions: &mut self.admissions,
            retired: &mut retired,
        };
        while let Some((addr, packet)) = wire.receive(us) {
            if packet.addr == self.addr {
                self.net.input(now, us, addr, &packet.bytes, &mut ctx);
            }
        }
        self.net.drive(now, us, &mut ctx);
        assert!(
            self.net.last_error.is_none(),
            "at {us}: {:?}",
            self.net.last_error
        );
    }
}

impl Drop for Node {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.dir);
    }
}

#[derive(Clone, Copy, Debug, Default)]
struct Faults {
    loss: u32,
    burst: bool,
    reorder: bool,
    limited: bool,
    migrate: bool,
    bbr: bool,
}

#[derive(Default)]
struct Wire {
    transit: BTreeMap<(u64, usize), (SocketAddr, Packet)>,
    sent: usize,
    dropped: usize,
    delayed: usize,
    bytes: usize,
    available_us: u64,
    seed: u32,
}

impl Wire {
    fn send(&mut self, us: u64, node: &mut Node, faults: Faults) {
        for packet in node.net.output.drain(..) {
            assert!(packet.bytes.len() <= MTU);
            self.sent += 1;
            self.bytes += packet.bytes.len() + 28; // IPv4 + UDP, including ACKs
            self.seed = self
                .seed
                .wrapping_mul(1_664_525)
                .wrapping_add(1_013_904_223);
            let active = (1_000_000..5_000_000).contains(&us);
            if active && (self.seed % 100 < faults.loss || (faults.burst && self.sent % 89 < 2)) {
                self.dropped += 1;
                continue;
            }
            let mut due = us + 4_000;
            if faults.reorder && active && self.sent.is_multiple_of(17) {
                self.delayed += 1;
                due += 20_000;
            }
            if active && faults.limited {
                // 250 kbit/s with a 60 ms drop-tail queue.
                self.available_us = self.available_us.max(us);
                if self.available_us > us + 60_000 {
                    self.dropped += 1;
                    continue;
                }
                self.available_us += (packet.bytes.len() as u64 + 28) * 32;
                due += self.available_us - us;
            }
            self.transit.insert((due, self.sent), (node.addr, packet));
        }
    }

    fn receive(&mut self, us: u64) -> Option<(SocketAddr, Packet)> {
        if self.transit.first_key_value()?.0.0 > us {
            return None;
        }
        Some(self.transit.pop_first().unwrap().1)
    }
}

fn ack(n: u32) -> WriteStatus {
    if n == 1 {
        WriteStatus::Unsupported
    } else {
        WriteStatus::Ok
    }
}

fn run(faults: Faults) {
    let start = Instant::now();
    let mut host = Node::new(start, None, false, false);
    let link = host.service.pairing_link(HOST).unwrap();
    let mut relay = Node::new(start, Some(&link), faults.bbr, faults.limited);
    let mut up = Wire {
        seed: 123,
        ..Wire::default()
    };
    let mut down = Wire {
        seed: 456,
        ..Wire::default()
    };
    let (events, usb_rx) = mpsc::sync_channel(128);
    let (usb_tx, writes) = mpsc::sync_channel(8);
    let mut usb = Some(UsbOpen {
        descriptor: Descriptor {
            serial: Some("lab".into()),
            product: None,
            manufacturer: None,
            vid: 0x1209,
            pid: 0x7690,
        },
        events: usb_rx,
        writes: usb_tx,
        stopped: Arc::default(),
    });
    let mut expected = Vec::new();
    let mut received = Vec::new();
    let mut sent = 0;
    let mut written = 0;
    let mut acked = 0;
    let mut motion = 0;
    let mut delays = Vec::new();
    for ms in 0u64..8_000 {
        let us = ms * 1000;
        let now = start + Duration::from_micros(us);
        if faults.migrate && ms == 2_511 {
            relay.addr.set_port(41002);
        }
        if ms == 500 {
            let sender = relay.service.lock().usb.clone().expect("authenticated");
            sender.try_send(usb.take().unwrap()).unwrap();
        }
        if (1_000..5_000).contains(&ms) {
            if ms.is_multiple_of(200) {
                for kind in [0xf0, 0xf1, 0xfb, 0xee, 7] {
                    let mut bytes = [kind; 64];
                    bytes[1..9].copy_from_slice(&us.to_le_bytes());
                    let report = Report::new(us, &bytes).unwrap();
                    expected.push(report.clone());
                    events.try_send(UsbEvent::Input(report)).unwrap();
                }
            }
            if ms.is_multiple_of(4) || faults.limited {
                motion += 1;
                events
                    .try_send(UsbEvent::Input(Report::new(us, &[1; 64]).unwrap()))
                    .unwrap();
            }
        }
        if let Some(d) = &*host.hardware.0.borrow() {
            if sent == acked && sent < 24 && ms >= 1000 + u64::from(sent) * 100 {
                sent += 1;
                d.events
                    .try_send(HostEvent::Write(Frame::Out {
                        seq: sent,
                        bytes: [sent as u8; 64],
                    }))
                    .unwrap();
            }
            while let Ok(input) = d.inputs.try_recv() {
                if input.report.bytes()[0] == 1 {
                    delays.push(us - input.report.us);
                } else {
                    received.push(input.report);
                }
            }
            while let Ok((seq, result)) = d.acks.try_recv() {
                acked += 1;
                assert_eq!((seq, result), (acked, ack(acked)));
            }
        }
        while let Ok((seq, data)) = writes.try_recv() {
            written += 1;
            assert_eq!(seq, written);
            assert_eq!(data, [seq as u8; 64]);
            events.try_send(UsbEvent::Ack(seq, ack(seq))).unwrap();
        }
        relay.step(now, us, &mut down);
        host.step(now, us, &mut up);
        down.send(us, &mut host, faults);
        up.send(us, &mut relay, faults);
    }
    assert_eq!(
        received, expected,
        "reliable IN reordered or lost for {faults:?}"
    );
    assert_eq!((sent, written, acked), (24, 24, 24));
    let conn = host.net.peers.values().next().unwrap();
    assert_eq!(conn.conn.remote_address(), relay.addr);
    assert!(conn.ready());
    let status = conn.statuses().next().unwrap();
    assert!(status.owd_us.is_some());
    assert!(delays.len() > 100 && delays.len() <= motion);
    if faults.loss == 0 && !faults.burst && !faults.limited && !faults.migrate {
        assert_eq!(delays.len(), motion);
        assert_eq!(status.lost, 0);
    }
    if faults.reorder {
        assert!(up.delayed > 0)
    }
    if faults.limited || faults.loss > 0 || faults.burst {
        assert!(up.dropped > 0)
    }
    delays.sort_unstable();
    eprintln!(
        "{faults:?} UDP={} bytes={} dropped={} delayed={} motion={}/{} recovered={} lost={} p50={}us p95={}us",
        up.sent + down.sent,
        up.bytes + down.bytes,
        up.dropped + down.dropped,
        up.delayed + down.delayed,
        delays.len(),
        motion,
        status.recovered,
        status.lost,
        delays[delays.len() / 2],
        delays[delays.len() * 95 / 100]
    );
}

#[test]
fn reliable_usb_survives_loss_reordering_and_nat_rebinding() {
    for loss in [0, 2, 5] {
        run(Faults {
            loss,
            ..Faults::default()
        });
    }
    run(Faults {
        burst: true,
        ..Faults::default()
    });
    run(Faults {
        reorder: true,
        ..Faults::default()
    });
    run(Faults {
        migrate: true,
        ..Faults::default()
    });
}

#[test]
fn reliable_usb_survives_rate_limits_and_partial_writes_with_cubic_and_bbr() {
    for bbr in [false, true] {
        run(Faults {
            limited: true,
            bbr,
            ..Faults::default()
        });
    }
}
