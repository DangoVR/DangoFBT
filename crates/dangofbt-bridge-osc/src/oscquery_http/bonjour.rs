//! OSC-specific filtering on the shared Apple DNS-SD adapter.
use super::{
    CachedOscPort, DiscoveredService, MDNS_QUERY_INTERVAL, NAME, ServerLogBuffer,
    VrchatOscSharedState, is_vrchat_client_name, mdns, normalize_dns_name,
};
use dangofbt_host_core::mdns::{Announcement, Resolved, bonjour::Connection};
use std::collections::{HashMap, HashSet};
use std::io;
use std::net::IpAddr;
use std::time::{Duration, Instant};

fn target(service: &Resolved) -> Option<DiscoveredService> {
    let name = &service.instance;
    if !is_vrchat_client_name(name) || service.address.port() == 0 {
        return None;
    }
    let IpAddr::V4(ip) = service.address.ip() else {
        return None;
    };
    let http = service.slot == 0;
    let kind = if http {
        mdns::OSC_QUERY_SERVICE
    } else {
        mdns::OSC_UDP_SERVICE
    };
    Some(DiscoveredService {
        id: format!("{name}.{kind}"),
        ip,
        port: service.address.port(),
        http,
    })
}

fn open(name: &str, http: u16, osc: u16, discover: bool, interface: u32) -> io::Result<Connection> {
    let mut connection = Connection::new()?;
    for (slot, kind, port) in [(0, "_oscjson._tcp", http), (1, "_osc._udp", osc)] {
        let advert = Announcement {
            instance: name.into(),
            port,
            txt: vec![("txtvers".into(), "1".into())],
        };
        connection.add(
            kind,
            Some(&advert),
            discover.then_some(c"VRChat-Client"),
            slot,
            interface,
            false,
        )?;
    }
    Ok(connection)
}

pub(super) struct Bonjour {
    connection: Option<Connection>,
    http: u16,
    osc: u16,
    discover: bool,
    next_poll: Instant,
    targets: HashSet<String>,
    ports: HashMap<String, CachedOscPort>,
}

impl Bonjour {
    pub(super) fn new(http: u16, osc: u16, discover: bool) -> Self {
        Self {
            connection: None,
            http,
            osc,
            discover,
            next_poll: Instant::now(),
            targets: HashSet::new(),
            ports: HashMap::new(),
        }
    }

    pub(super) fn poll(
        &mut self,
        state: &VrchatOscSharedState,
        now_ms: u64,
        logs: &ServerLogBuffer,
    ) {
        if Instant::now() < self.next_poll {
            return;
        }
        self.next_poll = Instant::now() + Duration::from_millis(150);
        match self.snapshot() {
            Ok(services) => {
                state.set_mdns_available(true);
                self.update(&services, state, now_ms, logs);
            }
            Err(code) => {
                // iPadOS can reject the first operation while the permission
                // prompt is still on screen. Retry without restarting the bridge.
                self.connection = None;
                self.next_poll = Instant::now() + MDNS_QUERY_INTERVAL;
                if state.mdns_available() {
                    logs.warn(
                        "oscquery",
                        format!("Bonjour unavailable ({code}), retrying"),
                    );
                }
                state.set_mdns_available(false);
                self.update(&[], state, now_ms, logs);
            }
        }
    }

    fn snapshot(&mut self) -> io::Result<Vec<Resolved>> {
        if self.connection.is_none() {
            self.connection = Some(open(
                &format!("{NAME}-{}", self.http),
                self.http,
                self.osc,
                self.discover,
                0,
            )?);
        }
        self.connection
            .as_mut()
            .expect("open connection")
            .snapshot()
    }

    fn update(
        &mut self,
        services: &[Resolved],
        state: &VrchatOscSharedState,
        now_ms: u64,
        logs: &ServerLogBuffer,
    ) {
        let mut current = HashSet::new();
        for service in services.iter().filter_map(target) {
            // An instance may be visible on more than one network interface.
            if current.insert(normalize_dns_name(&service.id)) {
                service.upsert(&mut self.ports, state, now_ms, Some(logs));
            }
        }
        for id in self.targets.difference(&current) {
            self.ports.remove(id);
            state.remove_discovered_target(id);
        }
        self.targets = current;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snapshot_keeps_a_dual_homed_target_until_both_interfaces_disappear() {
        let state = VrchatOscSharedState::default();
        state.set_started(9001, "127.0.0.1:9000".parse().unwrap(), true);
        let logs = ServerLogBuffer::default();
        let mut browser = Bonjour::new(8000, 9001, true);
        let peer = Resolved {
            instance: "VRChat-Client-test".into(),
            address: "192.168.1.2:9010".parse().unwrap(),
            slot: 1,
            txt: Default::default(),
        };
        let other = Resolved {
            address: "192.168.2.2:9010".parse().unwrap(),
            ..peer.clone()
        };
        browser.update(&[peer, other.clone()], &state, 1, &logs);
        assert_eq!(
            state.current_output(),
            Some("192.168.1.2:9010".parse().unwrap())
        );
        browser.update(&[other], &state, 2, &logs);
        assert_eq!(
            state.current_output(),
            Some("192.168.2.2:9010".parse().unwrap())
        );
        browser.update(&[], &state, 3, &logs);
        assert!(state.current_output().is_none());
    }

    #[test]
    fn system_bonjour_registers_browses_and_withdraws_on_the_local_machine() {
        // kDNSServiceInterfaceIndexLocalOnly keeps this test off the LAN.
        const LOCAL_ONLY: u32 = u32::MAX;
        let name = format!("VRChat-Client-test-{}", std::process::id());
        let publisher = open(&name, 0, 9012, false, LOCAL_ONLY).unwrap();
        let mut browser = Bonjour::new(8090, 9001, true);
        browser.connection = Some(open("DangoFBT-test", 8090, 9001, true, LOCAL_ONLY).unwrap());
        let state = VrchatOscSharedState::default();
        state.set_started(9001, "127.0.0.1:9000".parse().unwrap(), true);
        let logs = ServerLogBuffer::default();
        let mut wait_for = |present: bool| {
            let until = Instant::now() + Duration::from_secs(5);
            loop {
                browser.poll(&state, 1, &logs);
                assert!(browser.connection.is_some());
                if state
                    .current_output()
                    .is_some_and(|addr| addr.port() == 9012)
                    == present
                {
                    break;
                }
                assert!(Instant::now() < until, "Bonjour did not converge");
                std::thread::sleep(Duration::from_millis(20));
            }
        };
        wait_for(true);
        drop(publisher);
        wait_for(false);
    }
}
