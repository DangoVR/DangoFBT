//! OSCQuery HTTP endpoint and mDNS/Bonjour service advertisement & discovery for VRChat OSC.

use std::collections::HashMap;
use std::fmt;
use std::io::{self, Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream};
#[cfg(any(not(target_os = "ios"), test))]
use std::net::{SocketAddrV4, UdpSocket};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use dangofbt_host_core::brand::APP_NAME;
use dangofbt_host_core::{
    Control, CoreHandle, HttpConnection, MAX_HTTP_REQUEST, ServerLogBuffer, bind_tcp, serve_tcp,
};
use dangofbt_protocol::osc::{mdns, oscquery, vrchat};
#[cfg(any(not(target_os = "ios"), test))]
use socket2::{Domain, Socket, Type};

use crate::osc::VrchatOscSharedState;
use crate::pose::VrchatOscBridgeConfig;

#[cfg(any(target_os = "ios", all(test, target_os = "macos")))]
mod bonjour;

/// Worker thread name for the OSCQuery HTTP and mDNS/Bonjour discovery server.
pub const OSCQUERY_THREAD_NAME: &str = "dangofbt-oscquery";

const NAME: &str = APP_NAME;
const VRCHAT_CLIENT_PREFIX: &str = "VRChat-Client";
#[cfg(any(not(target_os = "ios"), test))]
const MULTICAST: SocketAddrV4 = SocketAddrV4::new(mdns::MULTICAST_ADDRESS, mdns::PORT);
const MDNS_QUERY_INTERVAL: Duration = Duration::from_secs(5);
const MDNS_TARGET_TTL_MS: u64 = 30_000;
const QUERY_TIMEOUT: Duration = Duration::from_secs(2);
const NODE_HEAD_POSE: &str =
    r#"{"FULL_PATH":"/tracking/vrsystem/head/pose","ACCESS":2,"TYPE":"ffffff"}"#;
const NODE_HEAD: &str = r#"{"FULL_PATH":"/tracking/vrsystem/head","ACCESS":0,"CONTENTS":{"pose":{"FULL_PATH":"/tracking/vrsystem/head/pose","ACCESS":2,"TYPE":"ffffff"}}}"#;
const NODE_LEFT_WRIST_POSE: &str =
    r#"{"FULL_PATH":"/tracking/vrsystem/leftwrist/pose","ACCESS":2,"TYPE":"ffffff"}"#;
const NODE_LEFT_WRIST: &str = r#"{"FULL_PATH":"/tracking/vrsystem/leftwrist","ACCESS":0,"CONTENTS":{"pose":{"FULL_PATH":"/tracking/vrsystem/leftwrist/pose","ACCESS":2,"TYPE":"ffffff"}}}"#;
const NODE_RIGHT_WRIST_POSE: &str =
    r#"{"FULL_PATH":"/tracking/vrsystem/rightwrist/pose","ACCESS":2,"TYPE":"ffffff"}"#;
const NODE_RIGHT_WRIST: &str = r#"{"FULL_PATH":"/tracking/vrsystem/rightwrist","ACCESS":0,"CONTENTS":{"pose":{"FULL_PATH":"/tracking/vrsystem/rightwrist/pose","ACCESS":2,"TYPE":"ffffff"}}}"#;
const NODE_TRACKER_HEAD_POSITION: &str =
    r#"{"FULL_PATH":"/tracking/trackers/head/position","ACCESS":2,"TYPE":"fff"}"#;
const NODE_TRACKER_HEAD: &str = r#"{"FULL_PATH":"/tracking/trackers/head","ACCESS":0,"CONTENTS":{"position":{"FULL_PATH":"/tracking/trackers/head/position","ACCESS":2,"TYPE":"fff"}}}"#;
const NODE_TRACKERS: &str = r#"{"FULL_PATH":"/tracking/trackers","ACCESS":0,"CONTENTS":{"head":{"FULL_PATH":"/tracking/trackers/head","ACCESS":0,"CONTENTS":{"position":{"FULL_PATH":"/tracking/trackers/head/position","ACCESS":2,"TYPE":"fff"}}}}}"#;
const NODE_AVATAR_CHANGE: &str = r#"{"FULL_PATH":"/avatar/change","ACCESS":2,"TYPE":"s"}"#;
const NODE_AVATAR_EYEHEIGHT: &str = r#"{"FULL_PATH":"/avatar/eyeheight","ACCESS":2,"TYPE":"f"}"#;
const NODE_AVATAR: &str = r#"{"FULL_PATH":"/avatar","ACCESS":0,"CONTENTS":{"change":{"FULL_PATH":"/avatar/change","ACCESS":2,"TYPE":"s"},"eyeheight":{"FULL_PATH":"/avatar/eyeheight","ACCESS":2,"TYPE":"f"}}}"#;

struct AddressSpace {
    root: String,
    tracking_node: String,
    vrsystem_node: String,
    avatar_info: bool,
    tracking: bool,
}

/// Bound OSCQuery HTTP server and platform mDNS/Bonjour responder.
pub struct OscQuery {
    listener: TcpListener,
    osc_port: u16,
    discover: bool,
    nodes: AddressSpace,
    mdns_available: bool,
    shared: Arc<VrchatOscSharedState>,
    #[cfg(not(target_os = "ios"))]
    mdns: Option<MdnsResponder>,
    #[cfg(target_os = "ios")]
    advertise: bool,
}

impl fmt::Debug for OscQuery {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("OscQuery")
            .field("local_addr", &self.listener.local_addr().ok())
            .field("osc_port", &self.osc_port)
            .field("discover", &self.discover)
            .field("mdns_available", &self.mdns_available)
            .finish()
    }
}

impl OscQuery {
    /// Binds an ephemeral OSCQuery HTTP listener and initializes mDNS/Bonjour when not loopback-only.
    pub fn bind(
        osc_port: u16,
        loopback_only: bool,
        config: VrchatOscBridgeConfig,
        logs: &ServerLogBuffer,
        shared: Arc<VrchatOscSharedState>,
    ) -> io::Result<Self> {
        let discover = config.oscquery;
        let listener = bind_tcp(0, loopback_only)?;
        #[cfg(target_os = "ios")]
        let _ = logs;
        #[cfg(not(target_os = "ios"))]
        let (mdns, mdns_available) = if loopback_only {
            (None, true)
        } else {
            match MdnsResponder::bind(listener.local_addr()?.port(), osc_port, discover) {
                Ok(responder) => (Some(responder), true),
                Err(error) => {
                    logs.warn("oscquery", format!("OSCQuery mDNS unavailable: {error}"));
                    (None, false)
                }
            }
        };
        Ok(Self {
            listener,
            osc_port,
            discover,
            #[cfg(not(target_os = "ios"))]
            mdns_available,
            #[cfg(target_os = "ios")]
            mdns_available: true,
            nodes: AddressSpace::new(config.avatar_info, config.tracking),
            shared,
            #[cfg(not(target_os = "ios"))]
            mdns,
            #[cfg(target_os = "ios")]
            advertise: !loopback_only,
        })
    }

    /// Returns the local TCP address bound by the OSCQuery HTTP listener.
    pub fn local_addr(&self) -> io::Result<SocketAddr> {
        self.listener.local_addr()
    }

    /// Returns whether mDNS/Bonjour service registration succeeded on bind.
    #[must_use]
    pub fn mdns_available(&self) -> bool {
        self.mdns_available
    }

    /// Serves OSCQuery HTTP requests and polls mDNS/Bonjour discovery until `control` or `stop` stops.
    pub fn run(self, core: &CoreHandle, control: &Control, stop: &AtomicBool) -> io::Result<()> {
        let Self {
            listener,
            osc_port,
            discover,
            mdns_available: _,
            nodes,
            shared,
            #[cfg(not(target_os = "ios"))]
            mut mdns,
            #[cfg(target_os = "ios")]
            advertise,
        } = self;
        #[cfg(not(target_os = "ios"))]
        let _ = core;
        let vrc_osc = shared.as_ref();
        #[cfg(not(target_os = "ios"))]
        if let Some(mdns) = &mdns {
            vrc_osc.set_local_ip(mdns.services[0].service.address);
            mdns.publish(|service| &service.announcement);
            if discover {
                mdns.send_osc_query();
            }
        }
        #[cfg(not(target_os = "ios"))]
        let mut packet = [0; 9000];
        #[cfg(target_os = "ios")]
        let mut mdns = if advertise {
            if let Some(std::net::IpAddr::V4(ip)) = core.local_ip() {
                vrc_osc.set_local_ip(ip);
            }
            Some(bonjour::Bonjour::new(
                listener.local_addr()?.port(),
                osc_port,
                discover,
            ))
        } else {
            None
        };
        let mut next_query = Instant::now() + MDNS_QUERY_INTERVAL;
        let result = serve_tcp(
            listener,
            control,
            || {
                if let Some(mdns) = &mut mdns {
                    let now_ms = (control.now().as_duration().as_millis() as u64).max(1);
                    #[cfg(target_os = "ios")]
                    mdns.poll(vrc_osc, now_ms, control.logs());
                    #[cfg(not(target_os = "ios"))]
                    mdns.poll(&mut packet, discover, vrc_osc, now_ms, Some(control.logs()));
                    if discover && Instant::now() >= next_query {
                        #[cfg(not(target_os = "ios"))]
                        mdns.send_osc_query();
                        vrc_osc.prune_discovered_targets(now_ms, MDNS_TARGET_TTL_MS);
                        next_query = Instant::now() + MDNS_QUERY_INTERVAL;
                    }
                    if discover && nodes.avatar_info {
                        vrc_osc.recover_avatar(fetch_avatar_id);
                    }
                }
                !stop.load(Ordering::Relaxed)
            },
            |mut connection| {
                let _ = serve(&mut connection, osc_port, &nodes, discover);
            },
        );
        #[cfg(not(target_os = "ios"))]
        if let Some(mdns) = &mdns {
            mdns.publish(|service| &service.goodbye);
        }
        result
    }
}

impl AddressSpace {
    fn new(avatar_info: bool, tracking: bool) -> Self {
        let group = |path: &str, children: &[(&str, &str)]| {
            let mut node = format!(r#"{{"FULL_PATH":"{path}","ACCESS":0,"CONTENTS":{{"#);
            for &(key, value) in children {
                if value.is_empty() {
                    continue;
                }
                if !node.ends_with('{') {
                    node.push(',');
                }
                node.push('"');
                node.push_str(key);
                node.push_str("\":");
                node.push_str(value);
            }
            node.push_str("}}");
            node
        };
        let (vrsystem_node, tracking_node) = if avatar_info || tracking {
            let system = group(
                "/tracking/vrsystem",
                &[
                    ("head", NODE_HEAD),
                    ("leftwrist", NODE_LEFT_WRIST),
                    ("rightwrist", NODE_RIGHT_WRIST),
                ],
            );
            let node = group(
                "/tracking",
                &[
                    ("vrsystem", &system),
                    ("trackers", if tracking { NODE_TRACKERS } else { "" }),
                ],
            );
            (system, node)
        } else {
            (String::new(), String::new())
        };
        let root = group(
            "/",
            &[
                ("avatar", if avatar_info { NODE_AVATAR } else { "" }),
                ("tracking", &tracking_node),
            ],
        );
        Self {
            root,
            tracking_node,
            vrsystem_node,
            avatar_info,
            tracking,
        }
    }

    fn lookup(&self, raw_path: &str) -> Option<&str> {
        let path = raw_path.split('?').next().unwrap_or(raw_path);
        match path.trim_end_matches('/') {
            "" => Some(&self.root),
            "/avatar" if self.avatar_info => Some(NODE_AVATAR),
            "/avatar/change" if self.avatar_info => Some(NODE_AVATAR_CHANGE),
            "/avatar/eyeheight" if self.avatar_info => Some(NODE_AVATAR_EYEHEIGHT),
            _ if !self.avatar_info && !self.tracking => None,
            "/tracking" => Some(&self.tracking_node),
            "/tracking/vrsystem" => Some(&self.vrsystem_node),
            "/tracking/vrsystem/leftwrist" => Some(NODE_LEFT_WRIST),
            "/tracking/vrsystem/leftwrist/pose" => Some(NODE_LEFT_WRIST_POSE),
            "/tracking/vrsystem/rightwrist" => Some(NODE_RIGHT_WRIST),
            "/tracking/vrsystem/rightwrist/pose" => Some(NODE_RIGHT_WRIST_POSE),
            "/tracking/vrsystem/head" => Some(NODE_HEAD),
            "/tracking/vrsystem/head/pose" => Some(NODE_HEAD_POSE),
            _ if !self.tracking => None,
            "/tracking/trackers" => Some(NODE_TRACKERS),
            "/tracking/trackers/head" => Some(NODE_TRACKER_HEAD),
            "/tracking/trackers/head/position" => Some(NODE_TRACKER_HEAD_POSITION),
            _ => None,
        }
    }
}

fn is_host_info_request(target: &str) -> bool {
    if target == oscquery::HOST_INFO_PATH {
        return true;
    }
    let Some((path, query)) = target.split_once('?') else {
        return false;
    };
    (path == "/" || path.is_empty())
        && query
            .split('&')
            .any(|param| param == "HOST_INFO" || param.starts_with("HOST_INFO="))
}

fn serve(
    connection: &mut HttpConnection<'_>,
    osc_port: u16,
    nodes: &AddressSpace,
    discover: bool,
) -> io::Result<()> {
    let mut request = [0; MAX_HTTP_REQUEST];
    let request = connection.read_request(&mut request)?;
    let mut start = request
        .split("\r\n")
        .next()
        .unwrap_or_default()
        .split_ascii_whitespace();
    let info;
    let (status, body) = match (start.next(), start.next(), start.next(), start.next()) {
        (Some("GET"), Some(target), Some("HTTP/1.1"), None) if is_host_info_request(target) => {
            let local = connection.local_addr()?.ip();
            let ip = if discover && connection.peer_addr()?.ip() == local {
                Ipv4Addr::LOCALHOST.to_string()
            } else {
                local.to_string()
            };
            info = oscquery::HostInfo::new(NAME, &ip, osc_port).to_json();
            ("200 OK", info.as_str())
        }
        (Some("GET"), Some(target), Some("HTTP/1.1"), None) => {
            if let Some(node) = nodes.lookup(target) {
                ("200 OK", node)
            } else {
                ("404 Not Found", "{}")
            }
        }
        _ => ("400 Bad Request", "{}"),
    };
    let header = format!(
        "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    );
    connection.write_all(header.as_bytes())?;
    connection.write_all(body.as_bytes())
}

#[cfg(any(not(target_os = "ios"), test))]
struct Advertisement {
    service: mdns::Service,
    announcement: Vec<u8>,
    goodbye: Vec<u8>,
}

#[cfg(any(not(target_os = "ios"), test))]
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
    for service in [mdns::OSC_QUERY_SERVICE, mdns::OSC_UDP_SERVICE] {
        let suffix = format!(".{service}");
        if trimmed.len() > suffix.len()
            && let Some((name, tail)) = trimmed.split_at_checked(trimmed.len() - suffix.len())
            && tail.eq_ignore_ascii_case(&suffix)
        {
            return name.to_owned();
        }
    }
    trimmed.to_owned()
}

fn is_vrchat_client_name(name: &str) -> bool {
    name.get(..VRCHAT_CLIENT_PREFIX.len())
        .is_some_and(|prefix| prefix.eq_ignore_ascii_case(VRCHAT_CLIENT_PREFIX))
}

fn fetch_node(addr: SocketAddr, path: &str) -> io::Result<serde_json::Value> {
    let deadline = Instant::now() + QUERY_TIMEOUT;
    let mut stream = TcpStream::connect_timeout(&addr, QUERY_TIMEOUT)?;
    stream.set_write_timeout(Some(QUERY_TIMEOUT))?;
    let mut response = Vec::with_capacity(512);
    write!(
        response,
        "GET {path} HTTP/1.1\r\nHost: {addr}\r\nConnection: close\r\n\r\n"
    )?;
    stream.write_all(&response)?;
    response.clear();
    let mut chunk = [0u8; 512];
    while response.len() < 16_384 {
        let remaining = deadline
            .checked_duration_since(Instant::now())
            .ok_or(io::ErrorKind::TimedOut)?;
        stream.set_read_timeout(Some(remaining))?;
        let n = stream.read(&mut chunk)?;
        if n == 0 {
            break;
        }
        response.extend_from_slice(&chunk[..n]);
    }
    let text = std::str::from_utf8(&response).map_err(io::Error::other)?;
    let (headers, body) = text
        .split_once("\r\n\r\n")
        .ok_or(io::ErrorKind::InvalidData)?;
    if headers.split_ascii_whitespace().nth(1) != Some("200") {
        return Err(io::Error::other("OSCQuery request failed"));
    }
    serde_json::from_str(body).map_err(io::Error::other)
}

fn fetch_host_info_osc_port(addr: SocketAddr) -> io::Result<u16> {
    fetch_node(addr, oscquery::HOST_INFO_PATH)?["OSC_PORT"]
        .as_u64()
        .and_then(|port| u16::try_from(port).ok())
        .filter(|port| *port != 0)
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "HOST_INFO missing OSC_PORT"))
}

fn fetch_avatar_id(addr: SocketAddr) -> Option<String> {
    let mut node = fetch_node(addr, "/avatar/change").ok()?;
    let [serde_json::Value::String(id)] = node.get_mut("VALUE")?.as_array_mut()?.as_mut_slice()
    else {
        return None;
    };
    Some(std::mem::take(id))
}

#[cfg(any(not(target_os = "ios"), test))]
struct MdnsDiscoveryCache {
    self_instance_lower: String,
    oscjson_instances: HashMap<String, String>,
    osc_instances: HashMap<String, String>,
    srv_records: HashMap<String, (String, u16)>,
    a_records: HashMap<String, Ipv4Addr>,
    resolved_osc_ports: HashMap<String, CachedOscPort>,
}

#[cfg(any(not(target_os = "ios"), test))]
impl MdnsDiscoveryCache {
    fn new(self_instance: &str) -> Self {
        Self {
            self_instance_lower: normalize_dns_name(self_instance),
            oscjson_instances: HashMap::new(),
            osc_instances: HashMap::new(),
            srv_records: HashMap::new(),
            a_records: HashMap::new(),
            resolved_osc_ports: HashMap::new(),
        }
    }

    fn is_self(&self, instance_lower: &str) -> bool {
        instance_lower == self.self_instance_lower
            || normalize_dns_name(&instance_display_name(instance_lower))
                == self.self_instance_lower
    }

    #[cfg(test)]
    fn process_records(
        &mut self,
        records: &[mdns::Record],
        vrc_osc: &VrchatOscSharedState,
        now_ms: u64,
    ) {
        self.process_records_with_logs(records, vrc_osc, now_ms, None);
    }

    fn process_records_with_logs(
        &mut self,
        records: &[mdns::Record],
        vrc_osc: &VrchatOscSharedState,
        now_ms: u64,
        logs: Option<&ServerLogBuffer>,
    ) {
        // Resolve fresh addresses before an SRV record can trigger HTTP on an old interface.
        let is_address = |record: &&mdns::Record| matches!(record.data, mdns::RecordData::A { .. });
        for record in records
            .iter()
            .filter(is_address)
            .chain(records.iter().filter(|record| !is_address(record)))
        {
            match &record.data {
                mdns::RecordData::Ptr { target } => {
                    let service = normalize_dns_name(&record.name);
                    let is_oscjson = service == mdns::OSC_QUERY_SERVICE;
                    let is_osc_udp = service == mdns::OSC_UDP_SERVICE;
                    if !is_oscjson && !is_osc_udp {
                        continue;
                    }
                    let instance_id = target.trim_end_matches('.');
                    let key = normalize_dns_name(instance_id);
                    if self.is_self(&key) {
                        continue;
                    }
                    if !is_vrchat_client_name(&instance_display_name(instance_id)) {
                        continue;
                    }
                    if record.ttl == 0 {
                        if is_oscjson {
                            self.oscjson_instances.remove(&key);
                            self.resolved_osc_ports.remove(&key);
                        } else {
                            self.osc_instances.remove(&key);
                        }
                        self.srv_records.remove(&key);
                        vrc_osc.remove_discovered_target(instance_id);
                    } else {
                        if is_oscjson {
                            self.oscjson_instances
                                .insert(key.clone(), instance_id.to_owned());
                        } else {
                            self.osc_instances
                                .insert(key.clone(), instance_id.to_owned());
                        }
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
                        self.resolved_osc_ports.remove(&key);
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
                        if self.a_records.get(&host_key) != Some(address) {
                            continue;
                        }
                        self.a_records.remove(&host_key);
                        let affected: Vec<String> = self
                            .oscjson_instances
                            .iter()
                            .chain(self.osc_instances.iter())
                            .filter(|(key, _)| {
                                self.srv_records
                                    .get(*key)
                                    .is_some_and(|(host, _)| host == &host_key)
                            })
                            .map(|(_, id)| id.clone())
                            .collect();
                        for id in affected {
                            self.resolved_osc_ports.remove(&normalize_dns_name(&id));
                            vrc_osc.remove_discovered_target(&id);
                        }
                    } else {
                        if self.a_records.get(&host_key).is_some_and(|current| {
                            (current.is_loopback() && !address.is_loopback())
                                || (!current.is_link_local() && address.is_link_local())
                        }) {
                            continue;
                        }
                        self.a_records.insert(host_key.clone(), *address);
                        let matching: Vec<String> = self
                            .oscjson_instances
                            .keys()
                            .chain(self.osc_instances.keys())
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
        &mut self,
        key: &str,
        vrc_osc: &VrchatOscSharedState,
        now_ms: u64,
        logs: Option<&ServerLogBuffer>,
    ) {
        let (id, is_oscjson) = if let Some(id) = self.oscjson_instances.get(key) {
            (id.clone(), true)
        } else if let Some(id) = self.osc_instances.get(key) {
            (id.clone(), false)
        } else {
            return;
        };
        let Some((host, srv_port)) = self.srv_records.get(key) else {
            return;
        };
        let Some(&ip) = self.a_records.get(host) else {
            return;
        };
        DiscoveredService {
            id,
            ip,
            port: *srv_port,
            http: is_oscjson,
        }
        .upsert(&mut self.resolved_osc_ports, vrc_osc, now_ms, logs);
    }
}

struct CachedOscPort {
    http_addr: SocketAddr,
    port: Option<u16>,
    checked_ms: u64,
}

// Both the packet-based responder and Apple Bonjour resolve an instance to
// an endpoint. Only _oscjson._tcp needs an HTTP query to learn its OSC port.
struct DiscoveredService {
    id: String,
    ip: Ipv4Addr,
    port: u16,
    http: bool,
}

impl DiscoveredService {
    fn upsert(
        self,
        ports: &mut HashMap<String, CachedOscPort>,
        vrc_osc: &VrchatOscSharedState,
        now_ms: u64,
        logs: Option<&ServerLogBuffer>,
    ) {
        let Self { id, ip, port, http } = self;
        let key = normalize_dns_name(&id);
        let name = instance_display_name(&id);
        let (osc_port, query) = if http {
            let http_addr = SocketAddr::from((ip, port));
            let resolved = if let Some(cached) = ports.get(&key)
                && cached.http_addr == http_addr
                && (cached.port.is_some()
                    || now_ms.saturating_sub(cached.checked_ms) < MDNS_TARGET_TTL_MS)
            {
                cached.port
            } else {
                let port = match fetch_host_info_osc_port(http_addr) {
                    Ok(port) => {
                        if let Some(logs) = logs {
                            logs.info(
                                "oscquery",
                                format!("HOST_INFO of '{name}' at {http_addr}: OSC port {port}"),
                            );
                        }
                        Some(port)
                    }
                    Err(error) => {
                        if let Some(logs) = logs {
                            logs.warn(
                                "oscquery",
                                format!(
                                    "Could not read HOST_INFO of '{name}' at {http_addr} ({error}); assuming OSC port {}",
                                    vrchat::DEFAULT_OUTPUT_PORT
                                ),
                            );
                        }
                        None
                    }
                };
                ports.insert(
                    key,
                    CachedOscPort {
                        http_addr,
                        port,
                        checked_ms: now_ms,
                    },
                );
                port
            };
            (
                resolved.unwrap_or(vrchat::DEFAULT_OUTPUT_PORT),
                resolved.map(|_| http_addr),
            )
        } else {
            (port, None)
        };
        let addr = SocketAddr::from((ip, osc_port));
        let is_new = vrc_osc.upsert_discovered_target(id, name.clone(), addr, query, now_ms);
        if is_new && let Some(logs) = logs {
            logs.info(
                "oscquery",
                format!("Discovered VRChat OSC target '{name}' at {addr}"),
            );
        }
    }
}

#[cfg(any(not(target_os = "ios"), test))]
struct MdnsResponder {
    socket: UdpSocket,
    direct_replies: Option<UdpSocket>,
    services: [Advertisement; 2],
    host_response: Vec<u8>,
    cache: MdnsDiscoveryCache,
}

#[cfg(any(not(target_os = "ios"), test))]
impl MdnsResponder {
    fn bind_shared(addr: SocketAddrV4) -> io::Result<UdpSocket> {
        let socket = Socket::new(Domain::IPV4, Type::DGRAM, None)?;
        // VRChat, the system responder and other OSC apps share multicast port 5353.
        socket.set_reuse_address(true)?;
        #[cfg(any(target_os = "macos", target_os = "ios"))]
        socket.set_reuse_port(true)?;
        socket.bind(&addr.into())?;
        Ok(socket.into())
    }

    fn bind(http_port: u16, osc_port: u16, discover: bool) -> io::Result<Self> {
        let route = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0))?;
        // On macOS a VPN can own the multicast route while IPv4 link-local
        // still routes over the LAN. UDP connect only looks up a route here.
        #[cfg(target_os = "macos")]
        route
            .connect((Ipv4Addr::new(169, 254, 1, 1), mdns::PORT))
            .or_else(|_| route.connect(MULTICAST))?;
        #[cfg(not(target_os = "macos"))]
        route.connect(MULTICAST)?;
        let SocketAddr::V4(local) = route.local_addr()? else {
            return Err(io::Error::other("mDNS needs an IPv4 route"));
        };
        let socket = Self::bind_shared(SocketAddrV4::new(Ipv4Addr::UNSPECIFIED, mdns::PORT))?;
        #[cfg(target_os = "macos")]
        socket2::SockRef::from(&socket).set_multicast_if_v4(local.ip())?;
        socket.join_multicast_v4(&mdns::MULTICAST_ADDRESS, local.ip())?;
        socket.set_multicast_ttl_v4(255)?;
        socket.set_nonblocking(true)?;
        Self::on_interface(socket, *local.ip(), http_port, osc_port, discover)
    }

    fn on_interface(
        socket: UdpSocket,
        ip: Ipv4Addr,
        http_port: u16,
        osc_port: u16,
        discover: bool,
    ) -> io::Result<Self> {
        let instance = format!("{NAME}-{http_port}");
        let host = format!("{instance}.local");
        let advertise = |service_type, port| {
            Advertisement::new(mdns::Service {
                service_type: String::from(service_type),
                instance: format!("{instance}.{service_type}"),
                host: host.clone(),
                address: ip,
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
            // Keep the shared responder usable if the optional query socket fails.
            direct_replies: if cfg!(target_os = "macos") && discover {
                Self::query_socket(ip).ok()
            } else {
                None
            },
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

    // RFC 6762 §5.1: an ephemeral source port requests a unicast reply.
    // This also avoids competing with Bonjour for replies on shared port 5353.
    fn query_socket(ip: Ipv4Addr) -> io::Result<UdpSocket> {
        let socket = UdpSocket::bind((ip, 0))?;
        socket2::SockRef::from(&socket).set_multicast_if_v4(&ip)?;
        socket.set_multicast_ttl_v4(255)?;
        socket.set_nonblocking(true)?;
        Ok(socket)
    }

    fn send_osc_query(&self) {
        for service in [mdns::OSC_QUERY_SERVICE, mdns::OSC_UDP_SERVICE] {
            if let Ok(query) = mdns::encode_query(service, mdns::RecordType::Ptr) {
                let socket = self.direct_replies.as_ref().unwrap_or(&self.socket);
                let _ = socket.send_to(&query, MULTICAST);
            }
        }
    }

    fn poll(
        &mut self,
        packet: &mut [u8],
        discover: bool,
        vrc_osc: &VrchatOscSharedState,
        now_ms: u64,
        logs: Option<&ServerLogBuffer>,
    ) {
        for (socket, shared) in [
            (Some(&self.socket), true),
            (self.direct_replies.as_ref(), false),
        ] {
            let Some(socket) = socket else { continue };
            for _ in 0..32 {
                let Ok((len, source)) = socket.recv_from(packet) else {
                    break;
                };
                let data = &packet[..len];
                if shared {
                    self.answer_questions(data);
                } else if source.port() != mdns::PORT {
                    continue;
                }
                if discover
                    && let Ok(records) = mdns::decode_records(data)
                    && !records.is_empty()
                {
                    self.cache
                        .process_records_with_logs(&records, vrc_osc, now_ms, logs);
                }
            }
        }
    }

    fn answer_questions(&self, data: &[u8]) {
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

    #[cfg(target_os = "macos")]
    #[test]
    fn discovery_socket_requests_direct_replies_on_the_selected_interface() {
        let socket = MdnsResponder::query_socket(Ipv4Addr::LOCALHOST).unwrap();
        let local = socket.local_addr().unwrap();
        assert_eq!(local.ip(), Ipv4Addr::LOCALHOST);
        assert_ne!(local.port(), mdns::PORT);
        assert_eq!(
            socket2::SockRef::from(&socket).multicast_if_v4().unwrap(),
            Ipv4Addr::LOCALHOST
        );
        assert_eq!(socket.multicast_ttl_v4().unwrap(), 255);
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn direct_reply_reaches_discovery_cache_without_multicast_loopback() {
        let socket = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        socket.set_nonblocking(true).unwrap();
        let mut responder =
            MdnsResponder::on_interface(socket, Ipv4Addr::LOCALHOST, 8080, 9001, true).unwrap();
        let destination = responder
            .direct_replies
            .as_ref()
            .unwrap()
            .local_addr()
            .unwrap();
        let peer =
            MdnsResponder::bind_shared(SocketAddrV4::new(Ipv4Addr::LOCALHOST, mdns::PORT)).unwrap();
        let reply = test_service("VRChat-Client-direct", Ipv4Addr::LOCALHOST, 9012)
            .announcement()
            .unwrap();
        peer.send_to(&reply, destination).unwrap();
        let state = VrchatOscSharedState::default();
        state.set_started(9001, "127.0.0.1:9000".parse().unwrap(), true);
        let deadline = Instant::now() + Duration::from_secs(1);
        let mut packet = [0; 9000];
        while Instant::now() < deadline {
            responder.poll(&mut packet, true, &state, 100, None);
            if state.current_output() == Some("127.0.0.1:9012".parse().unwrap()) {
                return;
            }
            std::thread::sleep(Duration::from_millis(1));
        }
        panic!("direct mDNS response did not select the advertised OSC port");
    }

    #[test]
    fn mdns_can_coexist_with_another_responder() {
        let first = MdnsResponder::bind_shared(SocketAddrV4::new(Ipv4Addr::LOCALHOST, 0)).unwrap();
        let addr = first.local_addr().unwrap();
        assert!(addr.ip().is_loopback());
        let second =
            MdnsResponder::bind_shared(SocketAddrV4::new(Ipv4Addr::LOCALHOST, addr.port()))
                .unwrap();
        assert_eq!(second.local_addr().unwrap(), addr);
    }

    #[test]
    fn mdns_discovery_cache_resolves_multi_client_combined_and_split_records_and_ignores_self() {
        let vrc_osc = VrchatOscSharedState::default();
        vrc_osc.set_started(9001, "127.0.0.1:9000".parse().unwrap(), true);
        let mut cache = MdnsDiscoveryCache::new("DangoFBT-8080");

        // Own announcement must be ignored.
        let own = test_service("DangoFBT-8080", Ipv4Addr::new(192, 168, 1, 10), 9001)
            .announcement()
            .unwrap();
        let own_records = mdns::decode_records(&own).unwrap();
        cache.process_records(&own_records, &vrc_osc, 100);
        let other = test_service("其他应用 OSC", Ipv4Addr::LOCALHOST, 9001)
            .announcement()
            .unwrap();
        cache.process_records(&mdns::decode_records(&other).unwrap(), &vrc_osc, 150);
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

    fn query_server(responses: &'static [(&str, &str)]) -> (u16, std::thread::JoinHandle<()>) {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let http_port = listener.local_addr().unwrap().port();
        let server = std::thread::spawn(move || {
            use std::io::{BufRead, BufReader};

            for (path, body) in responses {
                let (mut stream, _) = listener.accept().unwrap();
                let mut request = BufReader::new(&stream).lines();
                assert_eq!(
                    request.next().unwrap().unwrap(),
                    format!("GET {path} HTTP/1.1")
                );
                while !request.next().unwrap().unwrap().is_empty() {}
                write!(
                    stream,
                    "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                )
                .unwrap();
            }
        });
        (http_port, server)
    }

    fn local_query(port: u16) -> DiscoveredService {
        DiscoveredService {
            id: format!("VRChat-Client-local.{}", mdns::OSC_QUERY_SERVICE),
            ip: Ipv4Addr::LOCALHOST,
            port,
            http: true,
        }
    }

    #[test]
    fn failed_host_info_is_retried_after_one_target_ttl() {
        let (port, server) = query_server(&[
            ("/?HOST_INFO", "{}"),
            ("/?HOST_INFO", r#"{"OSC_PORT":9123}"#),
        ]);
        let state = VrchatOscSharedState::default();
        let fallback = "127.0.0.1:9000".parse().unwrap();
        state.set_started(9001, fallback, true);
        let mut cache = HashMap::new();
        for now in [1, MDNS_TARGET_TTL_MS] {
            local_query(port).upsert(&mut cache, &state, now, None);
            assert_eq!(state.current_output(), Some(fallback));
            state.recover_avatar(|_| panic!("HOST_INFO is not ready"));
        }
        local_query(port).upsert(&mut cache, &state, MDNS_TARGET_TTL_MS + 1, None);
        assert_eq!(
            state.current_output(),
            Some("127.0.0.1:9123".parse().unwrap())
        );
        server.join().unwrap();
    }

    #[test]
    #[ignore = "requires a local VRChat client and DANGOFBT_VRCHAT_QUERY_PORT"]
    fn live_vrchat_oscquery_recovers_current_avatar() {
        let port = std::env::var("DANGOFBT_VRCHAT_QUERY_PORT")
            .expect("set DANGOFBT_VRCHAT_QUERY_PORT to VRChat's OSCQuery port")
            .parse::<u16>()
            .unwrap();
        let state = VrchatOscSharedState::default();
        state.set_started(9001, "127.0.0.1:9000".parse().unwrap(), true);
        local_query(port).upsert(&mut HashMap::new(), &state, 1, None);
        state.recover_avatar(fetch_avatar_id);
        let output = state.current_output().unwrap();
        assert!(output.ip().is_loopback() && output.port() != 0);
        assert!(state.avatar(1).0.is_some_and(|id| id.starts_with("avtr_")));
    }

    #[test]
    fn oscjson_prefers_local_client_over_link_local_udp_and_recovers_current_avatar() {
        let (http_port, server) = query_server(&[
            ("/?HOST_INFO", r#"{"OSC_IP":"127.0.0.1","OSC_PORT":9123}"#),
            (
                "/avatar/change",
                r#"{"FULL_PATH":"/avatar/change","ACCESS":3,"TYPE":"s","VALUE":["avtr_current"]}"#,
            ),
        ]);
        let vrc_osc = VrchatOscSharedState::default();
        vrc_osc.set_started(9001, "127.0.0.1:9000".parse().unwrap(), true);
        let mut cache = MdnsDiscoveryCache::new("DangoFBT-8080");

        let records = [
            // Non-VRChat _oscjson._tcp client must be ignored.
            mdns::Record {
                name: mdns::OSC_QUERY_SERVICE.into(),
                ttl: 4500,
                data: mdns::RecordData::Ptr {
                    target: format!("OtherApp-1111.{}", mdns::OSC_QUERY_SERVICE),
                },
            },
            mdns::Record {
                name: format!("OtherApp-1111.{}", mdns::OSC_QUERY_SERVICE),
                ttl: 4500,
                data: mdns::RecordData::Srv {
                    port: http_port,
                    host: "OtherApp-1111.local".into(),
                },
            },
            mdns::Record {
                name: "OtherApp-1111.local".into(),
                ttl: 120,
                data: mdns::RecordData::A {
                    address: Ipv4Addr::LOCALHOST,
                },
            },
            // VRChat-Client _oscjson._tcp service must resolve OSC_PORT via HOST_INFO.
            mdns::Record {
                name: mdns::OSC_QUERY_SERVICE.into(),
                ttl: 4500,
                data: mdns::RecordData::Ptr {
                    target: format!("VRChat-Client-9000.{}", mdns::OSC_QUERY_SERVICE),
                },
            },
            mdns::Record {
                name: format!("VRChat-Client-9000.{}", mdns::OSC_QUERY_SERVICE),
                ttl: 4500,
                data: mdns::RecordData::Srv {
                    port: http_port,
                    host: "VRChat-Client-9000.local".into(),
                },
            },
            mdns::Record {
                name: "VRChat-Client-9000.local".into(),
                ttl: 120,
                data: mdns::RecordData::A {
                    address: Ipv4Addr::LOCALHOST,
                },
            },
        ];

        let mut udp = test_service("VRChat-Client-9000", Ipv4Addr::new(169, 254, 6, 215), 9000);
        udp.host = "other-interface.local".into();
        let udp_records = mdns::decode_records(&udp.announcement().unwrap()).unwrap();
        cache.process_records(&udp_records, &vrc_osc, 499);
        vrc_osc.recover_avatar(|_| panic!("UDP service has no HTTP listener"));
        cache.process_records(&records, &vrc_osc, 500);
        vrc_osc.recover_avatar(fetch_avatar_id);
        assert_eq!(vrc_osc.avatar(500).0.as_deref(), Some("avtr_current"));
        server.join().unwrap();

        cache.process_records(&udp_records, &vrc_osc, 501);
        let goodbye = mdns::decode_records(&udp.goodbye().unwrap()).unwrap();
        cache.process_records(&goodbye, &vrc_osc, 502);
        assert_eq!(vrc_osc.avatar(502).0.as_deref(), Some("avtr_current"));

        let targets = vrc_osc.snapshot_discovered_targets();
        assert_eq!(targets.len(), 1);
        assert_eq!(targets[0].name, "VRChat-Client-9000");
        assert_eq!(targets[0].address, "127.0.0.1");
        assert_eq!(targets[0].port, 9123);
        assert_eq!(
            vrc_osc.current_output(),
            Some("127.0.0.1:9123".parse().unwrap())
        );
    }

    #[test]
    fn alternate_interface_announcement_and_goodbye_leave_loopback_selected() {
        let state = VrchatOscSharedState::default();
        let local = "127.0.0.1:9000".parse().unwrap();
        state.set_started(53742, local, true);
        let mut cache = MdnsDiscoveryCache::new("DangoFBT-8080");
        let service = test_service("VRChat-Client-9000", Ipv4Addr::LOCALHOST, 9000);
        let records = mdns::decode_records(&service.announcement().unwrap()).unwrap();
        cache.process_records(&records, &state, 1);
        for ttl in [120, 0] {
            let alternate = mdns::Record {
                name: service.host.clone(),
                ttl,
                data: mdns::RecordData::A {
                    address: Ipv4Addr::new(169, 254, 6, 215),
                },
            };
            cache.process_records(&[alternate], &state, 2);
            assert_eq!(state.current_output(), Some(local));
        }
    }

    #[test]
    fn oscquery_node_queries_and_host_info_matching() {
        assert!(is_host_info_request("/?HOST_INFO"));
        assert!(is_host_info_request("/?HOST_INFO=1"));
        assert!(!is_host_info_request("/tracking?HOST_INFO"));

        let nodes = AddressSpace::new(false, true);
        let tracking = nodes.lookup("/tracking").unwrap();
        assert!(tracking.contains(NODE_TRACKERS));
        assert_eq!(nodes.lookup("/tracking/"), Some(tracking));
        assert_eq!(
            nodes.lookup("/tracking/vrsystem/head/pose"),
            Some(NODE_HEAD_POSE)
        );
        assert_eq!(
            nodes.lookup("/tracking/vrsystem/head/pose?VALUE"),
            Some(NODE_HEAD_POSE)
        );
        assert_eq!(
            nodes.lookup("/tracking/trackers/head/position"),
            Some(NODE_TRACKER_HEAD_POSITION)
        );
        assert_eq!(nodes.lookup("/tracking/unknown"), None);
    }

    #[test]
    fn oscquery_advertises_only_enabled_write_only_inputs() {
        for (avatar, tracking) in [(true, false), (false, true), (true, true), (false, false)] {
            let nodes = AddressSpace::new(avatar, tracking);
            let root = nodes.lookup("/").unwrap();
            assert_eq!(root.contains("/avatar"), avatar);
            assert_eq!(root.contains("/tracking"), avatar || tracking);
            assert!(!root.contains("VALUE"));
            assert_eq!(nodes.lookup("/avatar/"), avatar.then_some(NODE_AVATAR));
            assert_eq!(nodes.lookup("/tracking").is_some(), avatar || tracking);
            assert_eq!(
                nodes.lookup("/tracking/vrsystem/head"),
                (avatar || tracking).then_some(NODE_HEAD)
            );
            assert_eq!(root.contains(NODE_TRACKERS), tracking);
            assert_eq!(nodes.lookup("/tracking/trackers").is_some(), tracking);
            for (path, pose) in [
                ("/tracking/vrsystem/head/pose", NODE_HEAD_POSE),
                ("/tracking/vrsystem/leftwrist/pose", NODE_LEFT_WRIST_POSE),
                ("/tracking/vrsystem/rightwrist/pose", NODE_RIGHT_WRIST_POSE),
            ] {
                assert_eq!(nodes.lookup(path), (avatar || tracking).then_some(pose));
                for parent in ["/", "/tracking", "/tracking/vrsystem"] {
                    assert_eq!(
                        nodes.lookup(parent).is_some_and(|n| n.contains(pose)),
                        avatar || tracking
                    );
                }
            }
            for (path, tag) in [("/avatar/change", "s"), ("/avatar/eyeheight", "f")] {
                let leaf = format!(r#"{{"FULL_PATH":"{path}","ACCESS":2,"TYPE":"{tag}"}}"#);
                assert_eq!(root.contains(&leaf), avatar);
                assert_eq!(
                    nodes.lookup(&format!("{path}?VALUE")),
                    avatar.then_some(leaf.as_str())
                );
            }
        }
    }
}
