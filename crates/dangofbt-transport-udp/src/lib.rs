//! Wi-Fi UDP tracker transport listener for DangoFBT.

#![forbid(unsafe_code)]

mod udp_server;

pub use udp_server::{UdpTransport, bind, run};
