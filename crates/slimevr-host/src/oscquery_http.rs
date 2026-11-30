use std::collections::HashMap;
use std::io;
use std::net::{Ipv4Addr, SocketAddr, SocketAddrV4, TcpListener, UdpSocket};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use slimevr_protocol::osc::{mdns, oscquery};

use crate::bridges::{
    HttpConnection, MAX_HTTP_REQUEST, VrchatOscSharedState, bind_tcp, serve_tcp,
};
use crate::runtime::{Control, EngineHandle};
use crate::server_logs::ServerLogBuffer;

const NAME: &str = "SlimeVR";
const MULTICAST: SocketAddrV4 = SocketAddrV4::new(mdns::MULTICAST_ADDRESS, mdns::PORT);
const MDNS_QUERY_INTERVAL: Duration = Duration::from_secs(5);
const MDNS_TARGET_TTL_MS: u64 = 30_000;
const NODE_TREE: &str = r#"{"FULL_PATH":"/","ACCESS":0,"CONTENTS":{
    "tracking":{"FULL_PATH":"/tracking","ACCESS":0,"CONTENTS":{
        "vrsystem":{"FULL_PATH":"/tracking/vrsystem","ACCESS":0,"CONTENTS":{
            "head":{"FULL_PATH":"/tracking/vrsystem/head","ACCESS":0,"CONTENTS":{
                "pose":{"FULL_PATH":"/tracking/vrsystem/head/pose","ACCESS":2,"TYPE":"ffffff"}}},
            "leftwrist":{"FULL_PATH":"/tracking/vrsystem/leftwrist","ACCESS":0,"CONTENTS":{
                "pose":{"FULL_PATH":"/tracking/vrsystem/leftwrist/pose","ACCESS":2,"TYPE":"ffffff"}}},
            "rightwrist":{"FULL_PATH":"/tracking/vrsystem/rightwrist","ACCESS":0,"CONTENTS":{
                "pose":{"FULL_PATH":"/tracking/vrsystem/rightwrist/pose","ACCESS":2,"TYPE":"ffffff"}}}}},
        "trackers":{"FULL_PATH":"/tracking/trackers","ACCESS":0,"CONTENTS":{
            "head":{"FULL_PATH":"/tracking/trackers/head","ACCESS":0,"CONTENTS":{
                "position":{"FULL_PATH":"/tracking/trackers/head/position","ACCESS":2,"TYPE":"fff"}}}}}}}}}"#;

pub(super) struct OscQuery {
    listener: TcpListener,
    osc_port: u16,
    mdns: Option<MdnsResponder>,
}

impl OscQuery {
    pub(super) fn bind(
        osc_port: u16,
        loopback_only: bool,
        logs: &ServerLogBuffer,
    ) -> io::Result<Self> {
        let listener = bind_tcp(0, loopback_only)?;
        let mdns = if loopback_only {
            None
        } else {
            match MdnsResponder::bind(listener.local_addr()?.port(), osc_port) {
                Ok(responder) => Some(responder),
                Err(error) => {
                    // std cannot share UDP 5353 with an existing system mDNS daemon.
                    logs.warn("oscquery", format!("OSCQuery mDNS unavailable: {error}"));
                    None
                }
            }
        };
        Ok(Self {
            listener,
            osc_port,
            mdns,
        })
    }

    pub(super) fn local_addr(&self) -> io::Result<SocketAddr> {
        self.listener.local_addr()
    }

    pub(super) fn run(
        self,
        engine: &EngineHandle,
        control: &Control,
        stop: &AtomicBool,
    ) -> io::Result<()> {
        let Self {
            listener,
            osc_port,
            mut mdns,
        } = self;
        let vrc_osc = engine.vrc_osc();
        if let Some(mdns) = &mdns {
            mdns.publish(|service| &service.announcement);
            mdns.send_osc_query();
        }
        let mut next_query = Instant::now() + MDNS_QUERY_INTERVAL;
        let mut packet = [0; 9000];
        let result = serve_tcp(
            listener,
            control,
            || {
                if let Some(mdns) = &mut mdns {
                    let now_ms = (control.now().as_duration().as_millis() as u64).max(1);
                    mdns.poll(&mut packet, vrc_osc, now_ms, Some(control.logs()));
                    if Instant::now() >= next_query {
                        mdns.send_osc_query();
                        vrc_osc.prune_discovered_targets(now_ms, MDNS_TARGET_TTL_MS);
                        next_query = Instant::now() + MDNS_QUERY_INTERVAL;
                    }
                }
                !stop.load(Ordering::Relaxed)
            },
            |mut connection| {
                let _ = serve(&mut connection, osc_port);
            },
        );
        if let Some(mdns) = &mdns {
            mdns.publish(|service| &service.goodbye);
        }
        result
    }
}

fn serve(connection: &mut HttpConnection<'_>, osc_port: u16) -> io::Result<()> {
    let mut request = [0; MAX_HTTP_REQUEST];
    let request = connection.read_request(&mut request)?;
    let mut start = request
        .split("\r\n")
        .next()
        .unwrap_or_default()
        .split_ascii_whitespace();
    let info;
    let (status, body) = match (start.next(), start.next(), start.next(), start.next()) {
        (Some("GET"), Some(oscquery::HOST_INFO_PATH), Some("HTTP/1.1"), None) => {
            let ip = connection.local_addr()?.ip().to_string();
            info = oscquery::HostInfo::new(NAME, &ip, osc_port).to_json();
            ("200 OK", info.as_str())
        }
        (Some("GET"), Some("/"), Some("HTTP/1.1"), None) => ("200 OK", NODE_TREE),
        (Some("GET"), Some(_), Some("HTTP/1.1"), None) => ("404 Not Found", "{}"),
        _ => ("400 Bad Request", "{}"),
    };
    let header = format!(
        "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    );
    connection.write_all(header.as_bytes())?;
    connection.write_all(body.as_bytes())
}

struct Advertisement {
    service: mdns::Service,
    announcement: Vec<u8>,
    goodbye: Vec<u8>,
}

impl Advertisement {
    fn new(service: mdns::Service) -> io::Result<Self> {
        Ok(Self {
            announcement: service.announcement().map_err(io::Error::other)?,
            goodbye: service.goodbye().map_err(io::Error::other)?,
            service,
        })
    }

    fn matches(&self, question: &mdns::Question) -> bool {
        use mdns::RecordType::{Any, Ptr, Srv, Txt};

        (question
            .name
            .eq_ignore_ascii_case(&self.service.service_type)
            && matches!(question.record_type, Some(Ptr | Any)))
            || (question.name.eq_ignore_ascii_case(&self.service.instance)
                && matches!(question.record_type, Some(Srv | Txt | Any)))
    }
}

fn normalize_dns_name(name: &str) -> String {
    name.trim_end_matches('.').to_ascii_lowercase()
}

fn instance_display_name(instance: &str) -> String {
    let trimmed = instance.trim_end_matches('.');
    let suffix = format!(".{}", mdns::OSC_UDP_SERVICE);
    if trimmed.len() > suffix.len()
        && trimmed[trimmed.len() - suffix.len()..].eq_ignore_ascii_case(&suffix)
    {
        trimmed[..trimmed.len() - suffix.len()].to_owned()
    } else {
        trimmed.to_owned()
    }
}

pub(super) struct MdnsDiscoveryCache {
    self_instance_lower: String,
    osc_instances: HashMap<String, String>,
    srv_records: HashMap<String, (String, u16)>,
    a_records: HashMap<String, Ipv4Addr>,
}

impl MdnsDiscoveryCache {
    pub(super) fn new(self_instance: &str) -> Self {
        Self {
            self_instance_lower: normalize_dns_name(self_instance),
            osc_instances: HashMap::new(),
            srv_records: HashMap::new(),
            a_records: HashMap::new(),
        }
    }

    fn is_self(&self, instance_lower: &str) -> bool {
        instance_lower == self.self_instance_lower
            || normalize_dns_name(&instance_display_name(instance_lower))
                == self.self_instance_lower
    }

    #[cfg(test)]
    pub(super) fn process_records(
        &mut self,
        records: &[mdns::Record],
        vrc_osc: &VrchatOscSharedState,
        now_ms: u64,
    ) {
        self.process_records_with_logs(records, vrc_osc, now_ms, None);
    }

    pub(super) fn process_records_with_logs(
        &mut self,
        records: &[mdns::Record],
        vrc_osc: &VrchatOscSharedState,
        now_ms: u64,
        logs: Option<&ServerLogBuffer>,
    ) {
        for record in records {
            match &record.data {
                mdns::RecordData::Ptr { target } => {
                    if normalize_dns_name(&record.name) != mdns::OSC_UDP_SERVICE {
                        continue;
                    }
                    let instance_id = target.trim_end_matches('.');
                    let key = normalize_dns_name(instance_id);
                    if self.is_self(&key) {
                        continue;
                    }
                    if record.ttl == 0 {
                        self.osc_instances.remove(&key);
                        self.srv_records.remove(&key);
                        vrc_osc.remove_discovered_target(instance_id);
                    } else {
                        self.osc_instances
                            .insert(key.clone(), instance_id.to_owned());
                        self.try_upsert(&key, vrc_osc, now_ms, logs);
                    }
                }
                mdns::RecordData::Srv { port, host } => {
                    let instance_id = record.name.trim_end_matches('.');
                    let key = normalize_dns_name(instance_id);
                    if self.is_self(&key) {
                        continue;
                    }
                    if record.ttl == 0 {
                        self.srv_records.remove(&key);
                        vrc_osc.remove_discovered_target(instance_id);
                    } else {
                        self.srv_records
                            .insert(key.clone(), (normalize_dns_name(host), *port));
                        self.try_upsert(&key, vrc_osc, now_ms, logs);
                    }
                }
                mdns::RecordData::A { address } => {
                    let host_key = normalize_dns_name(&record.name);
                    if record.ttl == 0 {
                        self.a_records.remove(&host_key);
                        let affected: Vec<String> = self
                            .osc_instances
                            .iter()
                            .filter(|(key, _)| {
                                self.srv_records
                                    .get(*key)
                                    .is_some_and(|(host, _)| host == &host_key)
                            })
                            .map(|(_, id)| id.clone())
                            .collect();
                        for id in affected {
                            vrc_osc.remove_discovered_target(&id);
                        }
                    } else {
                        self.a_records.insert(host_key.clone(), *address);
                        let matching: Vec<String> = self
                            .osc_instances
                            .keys()
                            .filter(|key| {
                                self.srv_records
                                    .get(*key)
                                    .is_some_and(|(host, _)| host == &host_key)
                            })
                            .cloned()
                            .collect();
                        for key in matching {
                            self.try_upsert(&key, vrc_osc, now_ms, logs);
                        }
                    }
                }
                mdns::RecordData::Txt { .. } => {}
            }
        }
    }

    fn try_upsert(
        &self,
        key: &str,
        vrc_osc: &VrchatOscSharedState,
        now_ms: u64,
        logs: Option<&ServerLogBuffer>,
    ) {
        let Some(id) = self.osc_instances.get(key) else {
            return;
        };
        let Some((host, port)) = self.srv_records.get(key) else {
            return;
        };
        let Some(&ip) = self.a_records.get(host) else {
            return;
        };
        let addr = SocketAddr::from((ip, *port));
        let name = instance_display_name(id);
        let is_new = vrc_osc.upsert_discovered_target(id.clone(), name.clone(), addr, now_ms);
        if is_new && let Some(logs) = logs {
            logs.info("oscquery", format!("Discovered VRChat OSC target '{name}' at {addr}"));
        }
    }
}

struct MdnsResponder {
    socket: UdpSocket,
    services: [Advertisement; 2],
    host_response: Vec<u8>,
    cache: MdnsDiscoveryCache,
}

impl MdnsResponder {
    fn bind(http_port: u16, osc_port: u16) -> io::Result<Self> {
        let route = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0))?;
        route.connect(MULTICAST)?;
        let SocketAddr::V4(local) = route.local_addr()? else {
            return Err(io::Error::other("mDNS needs an IPv4 route"));
        };
        let socket = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, mdns::PORT))?;
        socket.join_multicast_v4(&mdns::MULTICAST_ADDRESS, local.ip())?;
        socket.set_multicast_ttl_v4(255)?;
        socket.set_nonblocking(true)?;
        let instance = format!("{NAME}-{http_port}");
        let host = format!("{instance}.local");
        let advertise = |service_type, port| {
            Advertisement::new(mdns::Service {
                service_type: String::from(service_type),
                instance: format!("{instance}.{service_type}"),
                host: host.clone(),
                address: *local.ip(),
                port,
                txt: vec![("txtvers".into(), "1".into())],
            })
        };
        let services = [
            advertise(mdns::OSC_QUERY_SERVICE, http_port)?,
            advertise(mdns::OSC_UDP_SERVICE, osc_port)?,
        ];
        let host_response = services[0]
            .service
            .host_response()
            .map_err(io::Error::other)?;
        let cache = MdnsDiscoveryCache::new(&instance);
        Ok(Self {
            socket,
            services,
            host_response,
            cache,
        })
    }

    fn publish(&self, packet: impl Fn(&Advertisement) -> &[u8]) {
        for service in &self.services {
            let _ = self.socket.send_to(packet(service), MULTICAST);
        }
    }

    fn send_osc_query(&self) {
        if let Ok(query) = mdns::encode_query(mdns::OSC_UDP_SERVICE, mdns::RecordType::Ptr) {
            let _ = self.socket.send_to(&query, MULTICAST);
        }
    }

    fn poll(
        &mut self,
        packet: &mut [u8],
        vrc_osc: &VrchatOscSharedState,
        now_ms: u64,
        logs: Option<&ServerLogBuffer>,
    ) {
        for _ in 0..32 {
            let Ok((len, _)) = self.socket.recv_from(packet) else {
                break;
            };
            let data = &packet[..len];
            if let Ok(questions) = mdns::decode_questions(data)
                && !questions.is_empty()
            {
                let mut sent_host = false;
                for service in &self.services {
                    if questions.iter().any(|question| service.matches(question)) {
                        let _ = self.socket.send_to(&service.announcement, MULTICAST);
                        sent_host = true;
                    }
                }
                if !sent_host
                    && questions.iter().any(|question| {
                        question
                            .name
                            .eq_ignore_ascii_case(&self.services[0].service.host)
                            && matches!(
                                question.record_type,
                                Some(mdns::RecordType::A | mdns::RecordType::Any)
                            )
                    })
                {
                    let _ = self.socket.send_to(&self.host_response, MULTICAST);
                }
            }
            if let Ok(records) = mdns::decode_records(data)
                && !records.is_empty()
            {
                self.cache
                    .process_records_with_logs(&records, vrc_osc, now_ms, logs);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_service(name: &str, ip: Ipv4Addr, port: u16) -> mdns::Service {
        mdns::Service {
            service_type: String::from(mdns::OSC_UDP_SERVICE),
            instance: format!("{name}.{}", mdns::OSC_UDP_SERVICE),
            host: format!("{name}.local"),
            address: ip,
            port,
            txt: vec![("txtvers".into(), "1".into())],
        }
    }

    #[test]
    fn mdns_discovery_cache_resolves_multi_client_combined_and_split_records_and_ignores_self() {
        let vrc_osc = VrchatOscSharedState::default();
        vrc_osc.set_started(9001, "127.0.0.1:9000".parse().unwrap(), true);
        let mut cache = MdnsDiscoveryCache::new("SlimeVR-8080");

        // Own announcement must be ignored.
        let own = test_service("SlimeVR-8080", Ipv4Addr::new(192, 168, 1, 10), 9001)
            .announcement()
            .unwrap();
        let own_records = mdns::decode_records(&own).unwrap();
        cache.process_records(&own_records, &vrc_osc, 100);
        assert!(vrc_osc.snapshot_discovered_targets().is_empty());

        // Combined packet for client 1.
        let client1_pkt = test_service("VRChat-Client-1111", Ipv4Addr::new(192, 168, 1, 20), 9000)
            .announcement()
            .unwrap();
        let client1_records = mdns::decode_records(&client1_pkt).unwrap();
        cache.process_records(&client1_records, &vrc_osc, 200);

        // Split records for client 2 arriving out of order: A -> PTR -> SRV.
        let split_records = [
            mdns::Record {
                name: "VRChat-Client-2222.local".into(),
                ttl: 120,
                data: mdns::RecordData::A {
                    address: Ipv4Addr::new(192, 168, 1, 30),
                },
            },
            mdns::Record {
                name: mdns::OSC_UDP_SERVICE.into(),
                ttl: 4500,
                data: mdns::RecordData::Ptr {
                    target: format!("VRChat-Client-2222.{}", mdns::OSC_UDP_SERVICE),
                },
            },
            mdns::Record {
                name: format!("VRChat-Client-2222.{}", mdns::OSC_UDP_SERVICE),
                ttl: 4500,
                data: mdns::RecordData::Srv {
                    port: 9012,
                    host: "VRChat-Client-2222.local".into(),
                },
            },
        ];
        cache.process_records(&split_records[..1], &vrc_osc, 300);
        assert_eq!(vrc_osc.snapshot_discovered_targets().len(), 1);
        cache.process_records(&split_records[1..2], &vrc_osc, 301);
        assert_eq!(vrc_osc.snapshot_discovered_targets().len(), 1);
        cache.process_records(&split_records[2..3], &vrc_osc, 302);

        let targets = vrc_osc.snapshot_discovered_targets();
        assert_eq!(targets.len(), 2);
        assert_eq!(targets[0].name, "VRChat-Client-1111");
        assert_eq!(targets[0].address, "192.168.1.20");
        assert_eq!(targets[0].port, 9000);
        assert!(targets[0].selected);
        assert_eq!(targets[1].name, "VRChat-Client-2222");
        assert_eq!(targets[1].address, "192.168.1.30");
        assert_eq!(targets[1].port, 9012);
        assert!(!targets[1].selected);

        // TTL=0 goodbye removes client 1 and shifts selection to client 2.
        let goodbye = test_service("VRChat-Client-1111", Ipv4Addr::new(192, 168, 1, 20), 9000)
            .goodbye()
            .unwrap();
        let goodbye_records = mdns::decode_records(&goodbye).unwrap();
        cache.process_records(&goodbye_records, &vrc_osc, 400);

        let remaining = vrc_osc.snapshot_discovered_targets();
        assert_eq!(remaining.len(), 1);
        assert_eq!(remaining[0].name, "VRChat-Client-2222");
        assert!(remaining[0].selected);
        assert_eq!(
            vrc_osc.current_output(),
            Some("192.168.1.30:9012".parse().unwrap())
        );
    }
}
