//! Publish and browse declared service types through Apple's system responder.
//! The connection stays on the OSCQuery thread, including teardown and retries.
#![allow(
    unsafe_code,
    reason = "Narrow interface to the Apple DNS-SD adapter in bonjour.c"
)]

use std::collections::{HashMap, HashSet};
use std::ffi::{CStr, CString, c_char, c_void};
use std::net::{Ipv4Addr, SocketAddr};
use std::ptr::NonNull;
use std::time::{Duration, Instant};

use super::{
    DiscoveredService, MDNS_QUERY_INTERVAL, NAME, ServerLogBuffer, VrchatOscSharedState,
    is_vrchat_client_name, mdns, normalize_dns_name,
};

#[repr(C)]
#[derive(Clone, Copy)]
struct Service {
    name: [u8; 64],
    ip: [u8; 4],
    port: u16,
    http: u8,
}

impl Service {
    const EMPTY: Self = Self {
        name: [0; 64],
        ip: [0; 4],
        port: 0,
        http: 0,
    };

    fn target(&self) -> Option<DiscoveredService> {
        let name = CStr::from_bytes_until_nul(&self.name).ok()?.to_str().ok()?;
        if !is_vrchat_client_name(name) || self.port == 0 {
            return None;
        }
        let http = self.http != 0;
        let service = if http {
            mdns::OSC_QUERY_SERVICE
        } else {
            mdns::OSC_UDP_SERVICE
        };
        Some(DiscoveredService {
            id: format!("{name}.{service}"),
            ip: Ipv4Addr::from(self.ip),
            port: self.port,
            http,
        })
    }
}

unsafe extern "C" {
    fn dango_bonjour_open(
        out: *mut *mut c_void,
        name: *const c_char,
        http_port: u16,
        osc_port: u16,
        discover: bool,
        interface: u32,
    ) -> i32;
    fn dango_bonjour_poll(session: *mut c_void, out: *mut Service, capacity: usize) -> i32;
    fn dango_bonjour_close(session: *mut c_void);
}

struct Connection(NonNull<c_void>);

impl Connection {
    fn open(name: &CStr, http: u16, osc: u16, discover: bool, interface: u32) -> Result<Self, i32> {
        let mut ptr = std::ptr::null_mut();
        // SAFETY: The out slot is writable and DNSServiceRegister copies the C string
        // during this call. The adapter hands us exclusive ownership on success.
        let status = unsafe {
            dango_bonjour_open(&raw mut ptr, name.as_ptr(), http, osc, discover, interface)
        };
        NonNull::new(ptr).map(Self).ok_or(status)
    }

    fn snapshot<'a>(&mut self, buffer: &'a mut [Service]) -> Result<&'a [Service], i32> {
        // SAFETY: The session is live and exclusive. The adapter writes at most
        // buffer.len() matching repr(C) values and never retains this pointer.
        let count =
            unsafe { dango_bonjour_poll(self.0.as_ptr(), buffer.as_mut_ptr(), buffer.len()) };
        buffer.get(..count as usize).ok_or(count)
    }
}

impl Drop for Connection {
    fn drop(&mut self) {
        // SAFETY: We own the only handle and no callback can run outside poll.
        unsafe { dango_bonjour_close(self.0.as_ptr()) };
    }
}

pub(super) struct Bonjour {
    connection: Option<Connection>,
    http: u16,
    osc: u16,
    discover: bool,
    next_poll: Instant,
    targets: HashSet<String>,
    ports: HashMap<String, (SocketAddr, u16)>,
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
        let mut buffer = [Service::EMPTY; 64];
        match self.snapshot(&mut buffer) {
            Ok(services) => {
                state.set_mdns_available(true);
                self.update(services, state, now_ms, logs);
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

    fn snapshot<'a>(&mut self, buffer: &'a mut [Service]) -> Result<&'a [Service], i32> {
        if self.connection.is_none() {
            let name = CString::new(format!("{NAME}-{}", self.http)).expect("valid service name");
            self.connection = Some(Connection::open(
                &name,
                self.http,
                self.osc,
                self.discover,
                0,
            )?);
        }
        self.connection
            .as_mut()
            .expect("open connection")
            .snapshot(buffer)
    }

    fn update(
        &mut self,
        services: &[Service],
        state: &VrchatOscSharedState,
        now_ms: u64,
        logs: &ServerLogBuffer,
    ) {
        let mut current = HashSet::new();
        for service in services.iter().filter_map(Service::target) {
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
        let mut peer = Service {
            ip: [192, 168, 1, 2],
            port: 9010,
            ..Service::EMPTY
        };
        let name = b"VRChat-Client-test";
        peer.name[..name.len()].copy_from_slice(name);
        let other = Service {
            ip: [192, 168, 2, 2],
            ..peer
        };
        browser.update(&[peer, other], &state, 1, &logs);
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
        let name = CString::new(format!("VRChat-Client-test-{}", std::process::id())).unwrap();
        let publisher = Connection::open(&name, 0, 9012, false, LOCAL_ONLY).unwrap();
        let mut browser = Bonjour::new(8090, 9001, true);
        browser.connection =
            Some(Connection::open(c"DangoFBT-test", 8090, 9001, true, LOCAL_ONLY).unwrap());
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
