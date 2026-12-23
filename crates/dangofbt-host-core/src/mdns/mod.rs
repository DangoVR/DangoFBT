//! DNS-SD primitives with private per-consumer caches and lifetimes.
//! A discovered record is a routing hint. It confers no authority.
use socket2::{Domain, Socket, Type};
use std::collections::BTreeMap;
use std::io;
use std::net::{Ipv4Addr, SocketAddr, SocketAddrV4, UdpSocket};

#[cfg(target_vendor = "apple")]
pub mod bonjour;
#[cfg(all(
    feature = "discovery",
    any(not(target_vendor = "apple"), all(test, target_os = "macos"))
))]
pub mod multicast;
#[cfg(all(feature = "discovery", target_vendor = "apple"))]
pub use bonjour::Connection as Discovery;
#[cfg(all(feature = "discovery", not(target_vendor = "apple")))]
pub use multicast::Discovery;

/// Allow the system responder, OSCQuery and other mDNS clients to share port 5353.
pub fn bind_shared(addr: SocketAddrV4) -> io::Result<UdpSocket> {
    let socket = Socket::new(Domain::IPV4, Type::DGRAM, None)?;
    socket.set_reuse_address(true)?;
    #[cfg(target_vendor = "apple")]
    socket.set_reuse_port(true)?;
    socket.bind(&addr.into())?;
    Ok(socket.into())
}

/// Ask the OS which local address routes to the LAN. UDP connect sends nothing.
pub fn local_ipv4() -> io::Result<Ipv4Addr> {
    let route = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0))?;
    let multicast = (Ipv4Addr::new(224, 0, 0, 251), 5353);
    // A VPN on macOS can own the multicast route but leave link-local on the LAN.
    #[cfg(target_os = "macos")]
    route
        .connect((Ipv4Addr::new(169, 254, 1, 1), 5353))
        .or_else(|_| route.connect(multicast))?;
    #[cfg(not(target_os = "macos"))]
    route.connect(multicast)?;
    match route.local_addr()? {
        SocketAddr::V4(local) => Ok(*local.ip()),
        _ => Err(io::Error::other("mDNS needs an IPv4 route")),
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Announcement {
    pub instance: String,
    pub port: u16,
    pub txt: Vec<(String, String)>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Resolved {
    pub instance: String,
    pub address: SocketAddr,
    pub txt: BTreeMap<String, Vec<u8>>,
    pub slot: u8,
}
