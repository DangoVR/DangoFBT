use std::io;
use std::net::{Ipv4Addr, SocketAddr, SocketAddrV4, TcpListener, UdpSocket};
use std::sync::atomic::{AtomicBool, Ordering};

use slimevr_protocol::osc::{mdns, oscquery};

use crate::bridges::{HttpConnection, MAX_HTTP_REQUEST, bind_tcp, serve_tcp};
use crate::runtime::Control;

const NAME: &str = "SlimeVR";
const MULTICAST: SocketAddrV4 = SocketAddrV4::new(mdns::MULTICAST_ADDRESS, mdns::PORT);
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
    pub(super) fn bind(osc_port: u16, loopback_only: bool) -> io::Result<Self> {
        let listener = bind_tcp(0, loopback_only)?;
        let mdns = if loopback_only {
            None
        } else {
            match MdnsResponder::bind(listener.local_addr()?.port(), osc_port) {
                Ok(responder) => Some(responder),
                Err(error) => {
                    // std cannot share UDP 5353 with an existing system mDNS daemon.
                    eprintln!("OSCQuery mDNS unavailable: {error}");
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

    pub(super) fn run(self, control: &Control, stop: &AtomicBool) -> io::Result<()> {
        let Self {
            listener,
            osc_port,
            mdns,
        } = self;
        if let Some(mdns) = &mdns {
            mdns.publish(|service| &service.announcement);
        }
        let mut packet = [0; 9000];
        let result = serve_tcp(
            listener,
            control,
            || {
                if let Some(mdns) = &mdns {
                    mdns.poll(&mut packet);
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

struct MdnsResponder {
    socket: UdpSocket,
    services: [Advertisement; 2],
    host_response: Vec<u8>,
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
        Ok(Self {
            socket,
            services,
            host_response,
        })
    }

    fn publish(&self, packet: impl Fn(&Advertisement) -> &[u8]) {
        for service in &self.services {
            let _ = self.socket.send_to(packet(service), MULTICAST);
        }
    }

    fn poll(&self, packet: &mut [u8]) {
        let Ok((len, _)) = self.socket.recv_from(packet) else {
            return;
        };
        let Ok(questions) = mdns::decode_questions(&packet[..len]) else {
            return;
        };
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
