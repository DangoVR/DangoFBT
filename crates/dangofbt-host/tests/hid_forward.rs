//! Real QUIC sockets, isolated machine identities, real engine and HID negotiation.
#![cfg(feature = "transport-hid-forward")]

use std::fs;
use std::io;
use std::net::{Ipv4Addr, UdpSocket};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use dangofbt_host::{
    HostOptions, RunningServer,
    hid_forward::{Forwarding, Mode},
};
use dangofbt_transport_slimenrf::{HidDeviceTransport, HidRouting};

struct Machine {
    server: Option<RunningServer>,
    service: Arc<Forwarding>,
    path: PathBuf,
}

impl Machine {
    fn new(usb: bool) -> Self {
        Self::with_network(usb, true)
    }
    fn with_network(usb: bool, loopback: bool) -> Self {
        static TAG: AtomicUsize = AtomicUsize::new(0);
        let path = std::env::temp_dir().join(format!(
            "dhid-test-{}-{}",
            std::process::id(),
            TAG.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).unwrap();
        let mut options = HostOptions::desktop_default(path.clone());
        options.udp_tracker_port = 0;
        options.solarxr_ws_port = None;
        options.solarxr_ws_compat_port = None;
        options.enable_desktop_ipc = false;
        options.enable_hid = usb;
        options.bind_loopback_only = loopback;
        options.auto_allow_unknown_udp = false;
        options.bindings_provider_auto_start = false;
        let server = RunningServer::start(options).unwrap();
        let service = server.handle().hid_forwarding();
        assert_eq!(service.status().mode, Mode::Off);
        assert!(!path.join("hid_forward_identity.der").exists());
        Self {
            server: Some(server),
            service,
            path,
        }
    }
    fn listen(&self) -> String {
        let port = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0))
            .unwrap()
            .local_addr()
            .unwrap()
            .port();
        self.service.host(port, "Host").unwrap();
        wait(&self.service, |s| s.listening);
        self.service
            .new_pairing_uri(Ipv4Addr::LOCALHOST.into())
            .unwrap()
    }
}
impl Drop for Machine {
    fn drop(&mut self) {
        if let Some(server) = self.server.take() {
            let _ = server.shutdown();
        }
        let _ = fs::remove_dir_all(&self.path);
    }
}

fn wait(svc: &Forwarding, check: impl Fn(&dangofbt_host::hid_forward::Status) -> bool) {
    let start = Instant::now();
    loop {
        let status = svc.status();
        if check(&status) {
            return;
        }
        assert!(
            start.elapsed() < Duration::from_secs(6),
            "HID wait failed: {status:?}"
        );
        thread::sleep(Duration::from_millis(10));
    }
}

struct InputOnly(Arc<AtomicUsize>);
impl HidDeviceTransport for InputOnly {
    fn usb_ids(&self) -> Option<(u16, u16)> {
        Some((0x1209, 0x7690))
    }
    fn serial_number(&self) -> Option<&str> {
        Some("input-only")
    }
    fn product_string(&self) -> Option<&str> {
        Some("Test USB")
    }
    fn read_report(&mut self, buf: &mut [u8; 64], timeout: Duration) -> io::Result<usize> {
        thread::sleep(timeout);
        buf.fill(0);
        buf[..2].copy_from_slice(&[1, 4]);
        buf[9] = 127;
        for slot in buf[16..].as_chunks_mut::<16>().0 {
            slot[..8].copy_from_slice(&[255, 4, 1, 2, 3, 4, 5, 6]);
        }
        Ok(64)
    }
    fn write_report(&mut self, buf: &[u8]) -> io::Result<usize> {
        assert_eq!(buf.len(), 64);
        assert_eq!(buf[1], 204);
        self.0.fetch_add(1, Ordering::Relaxed);
        Err(io::ErrorKind::Unsupported.into())
    }
}

#[test]
fn sas_requires_two_approvals_then_reconnects_and_revokes() {
    let host = Machine::new(false);
    let relay = Machine::new(false);
    let _ = host.listen();
    let addr = format!("127.0.0.1:{}", host.service.status().port);
    relay.service.connect(&addr, None, "Relay").unwrap();
    wait(&host.service, |s| s.pending.len() == 1);
    wait(&relay.service, |s| s.pending.len() == 1);
    let a = &host.service.status().pending[0];
    let b = &relay.service.status().pending[0];
    assert_eq!(a.sas, b.sas);
    assert_ne!(a.fingerprint, b.fingerprint);
    host.service.confirm(&a.id, true).unwrap();
    thread::sleep(Duration::from_millis(100));
    assert!(host.service.status().peers.is_empty());
    assert!(!relay.service.status().connected);
    relay.service.confirm(&b.id, true).unwrap();
    wait(&relay.service, |s| s.connected);
    wait(&host.service, |s| s.connected);
    assert_eq!(relay.service.status().peers[0].fingerprint, b.fingerprint);
    relay.service.disable().unwrap();
    wait(&host.service, |s| !s.connected);
    relay.service.connect(&addr, None, "Relay").unwrap();
    wait(&relay.service, |s| s.connected && s.pending.is_empty());
    wait(&host.service, |s| s.connected);
    host.service.revoke(&a.fingerprint).unwrap();
    wait(&host.service, |s| !s.connected);
    wait(&relay.service, |s| s.mode == Mode::Off && !s.connected);
    let status = host.service.status();
    assert!(status.listening && status.peers.is_empty());
    assert!(
        status.error.is_none(),
        "revoking trust is a normal host action: {:?}",
        status.error
    );
    assert!(Forwarding::load(&host.path).status().peers.is_empty());
}

#[test]
fn oversized_udp_input_does_not_interrupt_other_pairings() {
    let host = Machine::new(false);
    let first = Machine::new(false);
    let second = Machine::new(false);
    let uri = host.listen();
    let addr = format!("127.0.0.1:{}", host.service.status().port);
    first.service.connect(&addr, None, "first").unwrap();
    wait(&host.service, |s| s.pending.len() == 1);
    let pending = host.service.status().pending[0].id.clone();

    // Truncated UDP packets are reported as socket errors by Winsock.
    let sender = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    sender.send_to(&[0x55; 2400], &addr).unwrap();
    second.service.connect("", Some(&uri), "second").unwrap();
    wait(&second.service, |s| s.connected);
    let status = host.service.status();
    assert!(status.listening);
    assert_eq!(status.pending.len(), 1);
    assert_eq!(status.pending[0].id, pending);
    assert!(status.error.is_none());
}

#[test]
fn uri_binds_both_peers_probes_input_only_and_preserves_hid_identity() {
    let host = Machine::new(false);
    let relay = Machine::new(false);
    let uri = host.listen();
    relay.service.connect("", Some(&uri), "relay").unwrap();
    wait(&relay.service, |s| s.connected);
    assert_eq!(host.service.status().peers.len(), 1);
    assert!(
        !fs::read_to_string(host.path.join("hid_forward.json"))
            .unwrap()
            .contains(uri.split("&k=").nth(1).unwrap())
    );
    let stop = Arc::new(AtomicBool::new(false));
    let writes = Arc::new(AtomicUsize::new(0));
    let usb = thread::spawn({
        let svc = relay.service.clone();
        let writes = writes.clone();
        let stop = stop.clone();
        move || {
            svc.forward(&mut InputOnly(writes), &mut || {
                stop.load(Ordering::Acquire) || !svc.forwarding()
            })
        }
    });
    wait(&host.service, |s| {
        s.devices.iter().any(|d| {
            d.motion > 10 && d.owd_us.is_some() && d.dongle_id.as_deref() == Some("input-only")
        })
    });
    let engine = host.server.as_ref().unwrap().handle();
    assert!(!engine.supports_hid_firmware("input-only"));
    assert_eq!(writes.load(Ordering::Relaxed), 1);
    let overview = engine.overview_snapshot();
    assert_eq!(overview.trackers.len(), 1);
    assert_eq!(
        overview.trackers[0].dongle_id.as_ref().unwrap().0.as_ref(),
        "input-only"
    );
    assert!(matches!(
        overview.trackers[0].identity,
        dangofbt_domain::TrackerIdentity::Persistent(
            dangofbt_domain::HardwareTrackerId::HidRadio { .. }
        )
    ));
    stop.store(true, Ordering::Release);
    usb.join().unwrap().unwrap();
    wait(&host.service, |s| s.devices.is_empty() && s.connected);
}

#[test]
fn invitations_and_machine_trust_stay_out_of_profile_and_device_exports() {
    let host = Machine::new(false);
    let relay = Machine::new(false);
    let profiles = dangofbt_state::ConfigStore::new(&host.path);
    let devices = host.path.join("devices.json");
    let before = fs::read(&devices).unwrap();
    let uri = host.listen();
    let secret = uri.split_once("&k=").unwrap().1;
    assert!(
        !serde_json::to_string(&host.service.status())
            .unwrap()
            .contains(secret)
    );
    let export = profiles.raw_config().unwrap();
    assert!(export.contains("[devices.json]"));
    assert!(!export.contains("hid_forward") && !export.contains(secret));

    relay.service.connect("", Some(&uri), "USB relay").unwrap();
    wait(&relay.service, |s| s.connected);
    let peer = &host.service.status().peers[0].fingerprint;
    assert!(!profiles.raw_config().unwrap().contains(peer));
    assert!(fs::read(&devices).unwrap() == before);
    // Loading and saving a different wearable profile must not transfer the
    // host identity, a certificate pin or a live invitation in either direction.
    let identity = host.path.join("hid_forward_identity.der");
    let key = fs::read(&identity).unwrap();
    let other = dangofbt_state::ConfigStore::new(host.path.join("imported"));
    other.save(&profiles.load().unwrap()).unwrap();
    let imported = Forwarding::load(other.directory()).status();
    assert!(imported.peers.is_empty() && !imported.pairing_available);
    assert!(!other.directory().join("hid_forward_identity.der").exists());
    profiles.save(&other.load().unwrap()).unwrap();
    assert!(fs::read(&identity).unwrap() == key);
    assert!(
        Forwarding::load(&host.path)
            .status()
            .peers
            .iter()
            .any(|p| p.fingerprint == *peer)
    );
}

#[test]
fn wrong_key_never_falls_back_to_a_prompt() {
    let host = Machine::new(false);
    let relay = Machine::new(false);
    let uri = host.listen();
    let wrong = format!(
        "{}&k=AAAAAAAAAAAAAAAAAAAAAA",
        uri.split("&k=").next().unwrap()
    );
    relay.service.connect("", Some(&wrong), "relay").unwrap();
    wait(&host.service, |s| s.error.is_some());
    assert!(host.service.status().peers.is_empty());
    assert!(host.service.status().pending.is_empty());
    wait(&relay.service, |s| s.mode == Mode::Off && s.error.is_some());
    assert!(!relay.service.status().connected);
}

#[test]
fn a_saved_address_cannot_silently_switch_host_identity() {
    let host = Machine::new(false);
    let relay = Machine::new(false);
    let uri = host.listen();
    let port = host.service.status().port;
    let address = format!("127.0.0.1:{port}");
    relay.service.connect("", Some(&uri), "Relay").unwrap();
    wait(&relay.service, |s| s.connected);
    let fp = relay.service.status().peers[0].fingerprint.clone();
    relay.service.disable().unwrap();
    drop(host);
    let replacement = Machine::new(false);
    replacement.service.host(port, "Replacement").unwrap();
    wait(&replacement.service, |s| s.listening);
    let second = replacement
        .service
        .new_pairing_uri(Ipv4Addr::LOCALHOST.into())
        .unwrap();
    assert!(relay.service.connect("", Some(&second), "Relay").is_err());
    relay.service.connect(&address, None, "Relay").unwrap();
    wait(&relay.service, |s| {
        s.mode == Mode::Off && s.error.as_deref() == Some("saved host fingerprint changed")
    });
    assert_eq!(relay.service.status().peers[0].fingerprint, fp);
    assert!(replacement.service.status().peers.is_empty());
    assert!(replacement.service.status().pending.is_empty());
}

#[test]
fn rejected_sas_stops_the_relay_and_closes_the_prompt() {
    let host = Machine::new(false);
    let relay = Machine::new(false);
    let _ = host.listen();
    relay
        .service
        .connect(
            &format!("127.0.0.1:{}", host.service.status().port),
            None,
            "Relay",
        )
        .unwrap();
    wait(&relay.service, |s| !s.pending.is_empty());
    let id = host.service.status().pending[0].id.clone();
    host.service.confirm(&id, false).unwrap();
    wait(&relay.service, |s| {
        s.mode == Mode::Off && s.pending.is_empty() && s.error.is_some()
    });
    assert!(host.service.status().peers.is_empty());
    assert!(!relay.service.forwarding());
}

#[cfg(feature = "hid")]
#[test]
#[ignore = "opens a real attached receiver and performs normal host negotiation"]
fn physical_receiver_over_loopback() {
    let host = Machine::new(false);
    // Optional external network emulator. It only sees QUIC ciphertext.
    // Listen on 127.0.0.1:proxy and return traffic to 127.0.0.1:(proxy+1).
    let uri = if let Ok(port) = std::env::var("DANGOFBT_TEST_HID_PROXY_PORT") {
        let port = port.parse::<u16>().unwrap();
        host.service
            .host(port.checked_add(1).unwrap(), "Host")
            .unwrap();
        wait(&host.service, |s| s.listening);
        host.service
            .pairing_link(&format!("127.0.0.1:{port}"))
            .unwrap()
    } else {
        host.listen()
    };
    let relay = Machine::new(true);
    relay.service.connect("", Some(&uri), "USB relay").unwrap();
    wait(&relay.service, |s| s.connected);
    wait(&host.service, |s| s.devices.iter().any(|d| d.reliable > 0));
    let engine = host.server.as_ref().unwrap().handle();
    wait(&host.service, |s| {
        s.devices.iter().any(|d| d.motion > 0 && d.owd_us.is_some())
    });
    let before = host.service.status();
    let started = Instant::now();
    let mut rtt = Vec::new();
    let mut owd = Vec::new();
    let mut jitter = Vec::new();
    for _ in 0..50 {
        thread::sleep(Duration::from_millis(200));
        for d in host.service.status().devices {
            rtt.push(d.rtt_us);
            owd.extend(d.owd_us);
            jitter.push(u64::from(d.jitter_us));
        }
    }
    let elapsed = started.elapsed().as_secs_f64();
    let after = host.service.status();
    let packets = after.udp_packets - before.udp_packets;
    let payload = after.udp_payload_bytes - before.udp_payload_bytes;
    eprintln!(
        "HID {elapsed:.2}s, {packets} UDP packets ({:.1}/s), {payload} payload bytes ({:.1} kbit/s with IPv4/UDP headers)",
        packets as f64 / elapsed,
        (payload + packets * 28) as f64 * 0.008 / elapsed
    );
    for (label, mut values) in [("RTT", rtt), ("OWD", owd), ("jitter", jitter)] {
        assert!(!values.is_empty(), "no {label} samples");
        values.sort_unstable();
        eprintln!(
            "{label} p50 {} us p95 {} us",
            values[values.len() / 2],
            values[values.len() * 95 / 100]
        );
    }
    let mut routed = Vec::new();
    for device in after.devices {
        eprintln!(
            "{} motion {} reliable {} RTT {} us OWD {:?} us jitter {} us, network loss {} permille, radio loss {:?} permille, recovered {} lost {} redundancy {}",
            device.product,
            device.motion,
            device.reliable,
            device.rtt_us,
            device.owd_us,
            device.jitter_us,
            device.loss_permille,
            device.esb_loss_permille,
            device.recovered,
            device.lost,
            device.redundancy
        );
        if let Some(serial) = device.dongle_id
            && engine.supports_hid_firmware(&serial)
        {
            let metadata = engine
                .query_hid_firmware(&serial, None)
                .and_then(|reply| reply.recv_timeout(Duration::from_secs(3)).ok());
            assert!(metadata.is_some(), "missing remote receiver metadata");
            routed.push(serial);
        }
    }
    let overview = engine.overview_snapshot();
    eprintln!(
        "host trackers: {}, relay trackers: {}",
        overview.trackers.len(),
        relay
            .server
            .as_ref()
            .unwrap()
            .handle()
            .overview_snapshot()
            .trackers
            .len()
    );
    assert!(!overview.trackers.is_empty());
    assert!(host.service.status().connected);
    let local = relay.server.as_ref().unwrap().handle();
    assert!(
        local
            .overview_snapshot()
            .trackers
            .iter()
            .all(|r| r.status.active().is_none())
    );
    relay.service.disable().unwrap();
    wait(&host.service, |s| !s.connected && s.devices.is_empty());
    // Let the same USB watcher switch back in place, with no unplug required.
    wait(&relay.service, |_| {
        local
            .overview_snapshot()
            .trackers
            .iter()
            .any(|t| t.status.active().is_some())
    });
    for serial in routed {
        assert!(!engine.supports_hid_firmware(&serial));
        wait(&relay.service, |_| local.supports_hid_firmware(&serial));
        let metadata = local
            .query_hid_firmware(&serial, None)
            .and_then(|r| r.recv_timeout(Duration::from_secs(3)).ok());
        assert!(metadata.is_some(), "missing local receiver metadata");
        eprintln!("Metadata query succeeded over QUIC and local USB");
    }
}

#[test]
#[ignore = "publishes a short-lived DNS-SD advertisement on the local network"]
fn discover_and_pair_without_oscquery() {
    let host = Machine::with_network(false, false);
    let relay = Machine::with_network(false, false);
    let uri = host.listen();
    let fp = uri.split_once("fp=").unwrap().1.split_once('&').unwrap().0;
    relay.service.browse(true).unwrap();
    wait(&relay.service, |s| {
        s.discovered.iter().any(|row| row.fingerprint == fp)
    });
    let row = relay
        .service
        .status()
        .discovered
        .into_iter()
        .find(|row| row.fingerprint == fp)
        .unwrap();
    assert_eq!(row.name, "Host");
    eprintln!("DNS-SD resolved host at {}", row.address);
    assert!(relay.service.status().peers.is_empty());
    relay.service.connect(&row.address, None, "Relay").unwrap();
    wait(&relay.service, |s| !s.pending.is_empty());
    wait(&host.service, |s| !s.pending.is_empty());
    let a = &host.service.status().pending[0];
    let b = &relay.service.status().pending[0];
    assert_eq!(a.sas, b.sas);
    host.service.confirm(&a.id, true).unwrap();
    relay.service.confirm(&b.id, true).unwrap();
    wait(&relay.service, |s| s.connected);
    wait(&host.service, |s| s.connected);
    host.service.disable().unwrap();
    wait(&relay.service, |s| !s.connected);
}

#[cfg(all(feature = "hid", unix))]
mod headless {
    use super::*;
    use std::io::{BufRead, BufReader, Write};
    use std::process::{Child, Command, Stdio};

    struct Process(Child);
    impl Drop for Process {
        fn drop(&mut self) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }

    impl Process {
        fn terminate(&mut self) {
            assert!(
                Command::new("kill")
                    .args(["-TERM", &self.0.id().to_string()])
                    .status()
                    .unwrap()
                    .success()
            );
            let t = Instant::now();
            loop {
                if let Some(status) = self.0.try_wait().unwrap() {
                    assert!(status.success());
                    break;
                }
                assert!(
                    t.elapsed() < Duration::from_secs(5),
                    "SIGTERM did not drain relay"
                );
                thread::sleep(Duration::from_millis(20));
            }
        }
    }

    #[test]
    fn headless_relay_can_stop_while_stdin_is_still_open() {
        let mut relay = Process(
            Command::new(env!("CARGO_BIN_EXE_dangofbt-server"))
                .args(["--forward-hid", "127.0.0.1:21120", "--pairing-uri", "-"])
                .env("DANGOFBT_DISABLE_HID", "1")
                .stdin(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()
                .unwrap(),
        );
        let mut line = String::new();
        BufReader::new(relay.0.stderr.take().unwrap())
            .read_line(&mut line)
            .unwrap();
        assert!(line.contains("stdin"));
        relay.terminate();
    }

    #[test]
    #[ignore = "opens physical receivers in a separate process"]
    fn headless_usb_relay_pairs_from_stdin_and_shuts_down() {
        let host = Machine::new(false);
        let uri = host.listen();
        let dir = host.path.join("headless");
        let addr = format!("127.0.0.1:{}", host.service.status().port);
        let mut relay = Process(
            Command::new(env!("CARGO_BIN_EXE_dangofbt-server"))
                .arg("--config-dir")
                .arg(&dir)
                .args([
                    "--forward-hid",
                    &addr,
                    "--pairing-uri",
                    "-",
                    "--relay-name",
                    "Headless",
                ])
                .env("DANGOFBT_BIND_LOOPBACK", "1")
                .stdin(Stdio::piped())
                .spawn()
                .unwrap(),
        );
        writeln!(relay.0.stdin.take().unwrap(), "{uri}").unwrap();
        wait(&host.service, |s| {
            s.connected && s.devices.iter().any(|d| d.reliable > 0 && d.motion > 0)
        });
        let stored = Forwarding::load(&dir).status();
        assert_eq!(stored.mode, Mode::Off);
        assert_eq!(stored.peers.len(), 1);
        relay.terminate();
        wait(&host.service, |s| !s.connected && s.devices.is_empty());
    }
}

struct Writable {
    version: u8,
    sequence: u8,
    serial: Option<&'static str>,
}

impl Writable {
    fn new(version: u8, serial: Option<&'static str>) -> Self {
        Self {
            version,
            sequence: 0,
            serial,
        }
    }
}

impl HidDeviceTransport for Writable {
    fn usb_ids(&self) -> Option<(u16, u16)> {
        Some((0x1209, 0x7690))
    }
    fn serial_number(&self) -> Option<&str> {
        self.serial
    }

    fn read_report(&mut self, buf: &mut [u8; 64], _: Duration) -> io::Result<usize> {
        thread::sleep(Duration::from_millis(4));
        let seq = self.sequence;
        self.sequence = seq.wrapping_add(1).max(1);
        buf.fill(0);
        if seq == 0 {
            buf[..17].copy_from_slice(&[
                0,
                205,
                1,
                13,
                1,
                2,
                3,
                4,
                5,
                6,
                7,
                8,
                1,
                1,
                2,
                1,
                self.version,
            ]);
            return Ok(17);
        }
        if self.version == 3 {
            if seq == 1 {
                buf[..13].copy_from_slice(&[seq, 208, 3, 9, 8, 7, 6, 5, 4, 3, 2, 1, 2]);
                return Ok(13);
            }
            buf[..11].copy_from_slice(&[seq, 9, 3, 0, 0, 0, 0, 0, 0, 255, 127]);
            return Ok(11);
        }
        buf[..2].copy_from_slice(&[1, 4]);
        buf[9] = 127;
        for slot in buf[16..].as_chunks_mut::<16>().0 {
            slot[..8].copy_from_slice(&[255, 4, 1, 2, 3, 4, 5, 6]);
        }
        Ok(64)
    }
    fn write_report(&mut self, buf: &[u8]) -> io::Result<usize> {
        assert_eq!(buf.len(), 64);
        Ok(64)
    }
}

fn remote_open(relay: &Machine, device: Writable) -> thread::JoinHandle<()> {
    let service = relay.service.clone();
    thread::spawn(move || {
        let mut device = device;
        let _ = service.forward(&mut device, &mut || !service.forwarding());
    })
}

fn handoff(version: u8) {
    use dangofbt_domain::{Bone, Command, TrackerIdentity};
    use dangofbt_transport_slimenrf::HidReceiverLoop;
    let host = Machine::new(false);
    let relay = Machine::new(false);
    let uri = host.listen();
    relay.service.connect("", Some(&uri), "relay").unwrap();
    wait(&relay.service, |s| s.connected);
    let server = host.server.as_ref().unwrap();
    let engine = server.handle();
    let id = if version == 2 {
        "v2"
    } else {
        "0807060504030201"
    };
    let serial = (version == 2).then_some("v2");
    let remote = remote_open(&relay, Writable::new(version, serial));
    let ready = |s: &dangofbt_host::hid_forward::Status| {
        s.devices.len() == 1
            && s.devices[0].dongle_id.as_deref() == Some(id)
            && s.devices[0].motion >= 6
            && engine
                .overview_snapshot()
                .trackers
                .iter()
                .any(|t| t.status.active().is_some())
            && engine.supports_hid_firmware(id) == (version == 2)
    };
    wait(&host.service, ready);
    let before = engine.overview_snapshot();
    assert_eq!(before.trackers.len(), 1);
    let row = &before.trackers[0];
    let TrackerIdentity::Persistent(hardware) = &row.identity else {
        panic!()
    };
    engine
        .submit(Command::AssignTracker {
            tracker: row.key,
            epoch: before.profile_epoch,
            bone: Some(Bone::Hip),
        })
        .unwrap()
        .wait_blocking()
        .unwrap();
    engine
        .submit(Command::RenameTracker {
            id: hardware.to_string().into(),
            name: Some("Test hip".into()),
        })
        .unwrap()
        .wait_blocking()
        .unwrap();

    // A local v3 open reports a different serial. Only the Basic hardware ID
    // may match it to the remote with no serial at all.
    let local = HidReceiverLoop::new(server).with_ownership(host.service.local_lease());
    let done = Arc::new(AtomicBool::new(false));
    let stop = done.clone();
    let worker = thread::spawn(move || {
        local
            .run(Writable::new(version, serial.or(Some("usb-local"))), || {
                stop.load(Ordering::Acquire)
            })
            .unwrap();
    });
    wait(&host.service, |s| {
        s.devices.is_empty()
            && s.connected
            && engine.supports_hid_firmware(id) == (version == 2)
            && engine
                .overview_snapshot()
                .trackers
                .iter()
                .any(|t| t.status.active().is_some())
    });
    remote.join().unwrap();
    assert_eq!(engine.overview_snapshot().trackers.len(), 1);
    if version == 2 {
        assert!(engine.query_hid_firmware(id, None).is_some());
    }
    let second = remote_open(&relay, Writable::new(version, serial));
    wait(&host.service, |_| second.is_finished());
    second.join().unwrap();
    assert_eq!(engine.supports_hid_firmware(id), version == 2);
    done.store(true, Ordering::Release);
    worker.join().unwrap();
    assert!(!engine.supports_hid_firmware(id));
    let reopened = remote_open(&relay, Writable::new(version, serial));
    wait(&host.service, ready);
    let after = engine.overview_snapshot();
    assert_eq!(after.trackers.len(), 1);
    assert_eq!(after.trackers[0].identity, row.identity);
    assert_eq!(after.trackers[0].assigned_bone, Some(Bone::Hip));
    assert_eq!(
        engine
            .persistent_snapshot()
            .devices()
            .tracker(hardware)
            .unwrap()
            .custom_name
            .as_deref(),
        Some("Test hip")
    );
    if version == 2 {
        assert!(engine.query_hid_firmware(id, None).is_some());
    }
    relay.service.disable().unwrap();
    reopened.join().unwrap();
    wait(&host.service, |s| {
        !s.connected && !engine.supports_hid_firmware(id)
    });
}

#[test]
fn legacy_local_preemption_and_handback_reregister_firmware_routes() {
    handoff(2)
}

#[test]
fn v3_preemption_uses_canonical_id_and_retains_persistent_assignment() {
    handoff(3)
}

#[test]
fn remote_hid_receiver_exposes_tap_subscribe_and_short_send_across_handoff() {
    use dangofbt_host::hid_receiver::{ByteMatch, ReportFilter, TapWriteStatus};
    use dangofbt_transport_slimenrf::HidReceiverLoop;
    use std::sync::Mutex;

    struct RecordingWritable {
        inner: Writable,
        writes: Arc<Mutex<Vec<Vec<u8>>>>,
        expect_full_report: bool,
    }

    impl HidDeviceTransport for RecordingWritable {
        fn usb_ids(&self) -> Option<(u16, u16)> {
            self.inner.usb_ids()
        }
        fn serial_number(&self) -> Option<&str> {
            self.inner.serial_number()
        }
        fn read_report(&mut self, buf: &mut [u8; 64], timeout: Duration) -> io::Result<usize> {
            self.inner.read_report(buf, timeout)
        }
        fn write_report(&mut self, buf: &[u8]) -> io::Result<usize> {
            if self.expect_full_report {
                assert_eq!(buf.len(), 64);
            }
            self.writes.lock().unwrap().push(buf.to_vec());
            Ok(buf.len())
        }
    }

    const SERIAL: &str = "remote-tap-v2";
    let host = Machine::new(false);
    let relay = Machine::new(false);
    let uri = host.listen();
    relay.service.connect("", Some(&uri), "relay").unwrap();
    wait(&relay.service, |s| s.connected);

    let server = host.server.as_ref().unwrap();
    let engine = server.handle();
    let tap = engine.hid_tap();

    let remote_writes = Arc::new(Mutex::new(Vec::new()));
    let relay_service = relay.service.clone();
    let remote_writes_worker = Arc::clone(&remote_writes);
    let remote = thread::spawn(move || {
        let mut device = RecordingWritable {
            inner: Writable::new(2, Some(SERIAL)),
            writes: remote_writes_worker,
            expect_full_report: true,
        };
        let _ = relay_service.forward(&mut device, &mut || !relay_service.forwarding());
    });

    wait(&host.service, |s| {
        s.devices.len() == 1
            && tap
                .devices()
                .iter()
                .any(|d| d.serial.as_ref() == SERIAL && d.protocol == 2)
    });

    // Subscribe to remote input reports and send a short 2-byte output payload
    // over QUIC; the relay must receive a 64-byte zero-padded USB report.
    let mut sub = tap
        .subscribe(
            SERIAL,
            ReportFilter {
                tests: vec![ByteMatch::at(0, 1)],
                max_per_second: None,
            },
        )
        .unwrap();
    let mut buf = [0u8; 64];
    let deadline = Instant::now() + Duration::from_secs(5);
    let got_report = loop {
        if let Some(report) = sub.pop(&mut buf) {
            break report;
        }
        assert!(
            Instant::now() < deadline,
            "timed out waiting for remote tap input report"
        );
        thread::sleep(Duration::from_millis(5));
    };
    assert_eq!(got_report.bytes(&buf)[0], 1);
    assert_eq!(got_report.bytes(&buf)[1], 4);

    let status = tap
        .send(SERIAL, &[0xf0, 0x42])
        .unwrap()
        .wait(Duration::from_secs(5));
    assert_eq!(status, Some(TapWriteStatus::Written(2)));
    assert!(
        remote_writes
            .lock()
            .unwrap()
            .iter()
            .any(|w| w.len() == 64 && w[..2] == [0xf0, 0x42] && w[2..].iter().all(|&b| b == 0)),
        "remote relay must receive a 64-byte zero-padded report"
    );

    // Local preemption closes the remote tap subscription and re-registers local.
    let local_writes = Arc::new(Mutex::new(Vec::new()));
    let local_writes_worker = Arc::clone(&local_writes);
    let local = HidReceiverLoop::new(server).with_ownership(host.service.local_lease());
    let stop_local = Arc::new(AtomicBool::new(false));
    let stop_flag = Arc::clone(&stop_local);
    let local_worker = thread::spawn(move || {
        local
            .run(
                RecordingWritable {
                    inner: Writable::new(2, Some(SERIAL)),
                    writes: local_writes_worker,
                    expect_full_report: false,
                },
                || stop_flag.load(Ordering::Acquire),
            )
            .unwrap();
    });
    remote.join().unwrap();
    let deadline = Instant::now() + Duration::from_secs(5);
    while !sub.is_ended() {
        while sub.pop(&mut buf).is_some() {}
        assert!(
            Instant::now() < deadline,
            "remote tap subscription did not end"
        );
        thread::sleep(Duration::from_millis(5));
    }
    wait(&host.service, |s| {
        s.devices.is_empty()
            && tap
                .devices()
                .iter()
                .any(|d| d.serial.as_ref() == SERIAL && d.protocol == 2)
    });
    let local_status = tap
        .send(SERIAL, &[0xf0, 0x99])
        .unwrap()
        .wait(Duration::from_secs(5));
    assert_eq!(local_status, Some(TapWriteStatus::Written(2)));
    assert!(
        local_writes
            .lock()
            .unwrap()
            .iter()
            .any(|w| w.as_slice() == [0xf0, 0x99])
    );

    // Hand back to remote and verify tap re-registers on remote and clears on disable.
    stop_local.store(true, Ordering::Release);
    local_worker.join().unwrap();
    let reopened = remote_open(&relay, Writable::new(2, Some(SERIAL)));
    wait(&host.service, |s| {
        s.devices.len() == 1 && tap.devices().iter().any(|d| d.serial.as_ref() == SERIAL)
    });
    relay.service.disable().unwrap();
    reopened.join().unwrap();
    wait(&host.service, |s| !s.connected && tap.devices().is_empty());
}

#[cfg(feature = "hid")]
#[test]
fn headless_relay_skips_udp_oscquery_and_preserves_session_handoff() {
    let dir = std::env::temp_dir().join(format!("dhid-relay-isolation-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let handoff = dir.join("session_handoff.json");
    fs::write(&handoff, "{\"preserve\":true}").unwrap();

    let mut options = HostOptions::desktop_default(dir.clone());
    options.bind_loopback_only = true;
    let server = RunningServer::builder(options)
        .with_hid_relay("127.0.0.1:21120", None, "Relay")
        .unwrap()
        .start()
        .unwrap();
    assert_eq!(server.udp_local_addr().port(), 0);
    #[cfg(feature = "bridge-osc")]
    {
        thread::sleep(Duration::from_millis(150));
        assert!(server.handle().vrchat_osc_status().oscquery_port.is_none());
    }
    assert!(handoff.exists());
    server.shutdown().unwrap();
    let _ = fs::remove_dir_all(&dir);
}
