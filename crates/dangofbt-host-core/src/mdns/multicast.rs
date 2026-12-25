//! Non-Apple DNS-SD. The daemon tracks interface changes, record TTLs and
//! split PTR/SRV/TXT/A/AAAA responses. No async runtime or OSC listener needed.
use super::{Announcement, Resolved};
use mdns_sd::{
    Receiver, ScopedIp, ServiceDaemon, ServiceEvent, ServiceInfo, instance_name_unescaped,
};
use std::collections::BTreeMap;
use std::io;
use std::net::{SocketAddr, SocketAddrV6};

pub struct Discovery {
    daemon: ServiceDaemon,
    published: Option<String>,
    events: Option<Receiver<ServiceEvent>>,
    records: BTreeMap<String, Vec<Resolved>>,
}

impl std::fmt::Debug for Discovery {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Discovery").finish_non_exhaustive()
    }
}

// mdns-sd matches addresses by subnet. On Linux every bridge and veth
// can share fe80::/64, so publishing all of them can put another link's
// address in the very first response. Scope the publisher to the routed
// multicast interface, keeping both address families. Standalone browsers
// still listen everywhere. Leave IPv6-only networks alone.
#[cfg(any(target_os = "linux", all(test, target_os = "macos")))]
fn scope_publisher(daemon: &ServiceDaemon, lan: std::net::Ipv4Addr) -> io::Result<()> {
    use mdns_sd::{DaemonStatus, IfKind, IfPredicate};
    use std::net::IpAddr;
    use std::time::Duration;

    let status = daemon.status().map_err(io::Error::other)?;
    let Ok(DaemonStatus::Running(state)) = status.recv_timeout(Duration::from_millis(250)) else {
        return Ok(());
    };
    let Some(primary) = state.enabled_intfs().iter().find(|intf| {
        intf.ipv4()
            .is_some_and(|group| group.is_joined() && group.addrs().contains(&IpAddr::V4(lan)))
    }) else {
        // A VPN can have a route without a working multicast membership.
        return Ok(());
    };
    let index = primary.index();
    daemon
        .disable_interface(IfKind::Predicate(IfPredicate::new(move |intf| {
            intf.index != Some(index)
        })))
        .map_err(io::Error::other)
}

impl Discovery {
    pub fn open(kind: &str, advert: Option<&Announcement>, browse: bool) -> io::Result<Self> {
        let mut this = Self {
            daemon: ServiceDaemon::new().map_err(io::Error::other)?,
            published: None,
            events: None,
            records: BTreeMap::new(),
        };
        if let Some(service) = advert {
            #[cfg(any(target_os = "linux", all(test, target_os = "macos")))]
            if let Ok(lan) = super::local_ipv4() {
                scope_publisher(&this.daemon, lan)?;
            }
            let host = format!("{}.local.", service.instance);
            let info = ServiceInfo::new(
                kind,
                &service.instance,
                &host,
                (),
                service.port,
                service.txt.as_slice(),
            )
            .map_err(io::Error::other)?
            .enable_addr_auto();
            let fullname = info.get_fullname().to_owned();
            this.daemon.register(info).map_err(io::Error::other)?;
            this.published = Some(fullname);
        }
        if browse {
            this.events = Some(this.daemon.browse(kind).map_err(io::Error::other)?);
        }
        Ok(this)
    }

    pub fn snapshot(&mut self) -> io::Result<Vec<Resolved>> {
        let Some(events) = &self.events else {
            return Ok(Vec::new());
        };
        if events.is_disconnected() {
            return Err(io::Error::other("mDNS stopped"));
        }
        for event in events.try_iter().take(128) {
            match event {
                ServiceEvent::ServiceResolved(s) => {
                    let key = s.get_fullname().to_ascii_lowercase();
                    if self.records.len() >= 64 && !self.records.contains_key(&key) {
                        continue;
                    }
                    let instance = instance_name_unescaped(s.get_fullname());
                    let txt: BTreeMap<_, _> = s
                        .get_properties()
                        .iter()
                        .map(|p| {
                            (
                                p.key().to_ascii_lowercase(),
                                p.val().unwrap_or_default().to_owned(),
                            )
                        })
                        .collect();
                    let rows = s
                        .get_addresses()
                        .iter()
                        .take(16)
                        .map(|ip| {
                            let address = match ip {
                                ScopedIp::V6(v6) if v6.addr().is_unicast_link_local() => {
                                    SocketAddr::V6(SocketAddrV6::new(
                                        *v6.addr(),
                                        s.get_port(),
                                        0,
                                        v6.scope_id().index,
                                    ))
                                }
                                _ => SocketAddr::new(ip.to_ip_addr(), s.get_port()),
                            };
                            Resolved {
                                instance: instance.clone(),
                                address,
                                txt: txt.clone(),
                                slot: 0,
                            }
                        })
                        .collect();
                    self.records.insert(key, rows);
                }
                ServiceEvent::ServiceRemoved(_, full) => {
                    self.records.remove(&full.to_ascii_lowercase());
                }
                _ => {}
            }
        }
        Ok(self.records.values().flatten().cloned().collect())
    }
}

impl Drop for Discovery {
    fn drop(&mut self) {
        if let Some(full) = self.published.take() {
            let _ = self.daemon.unregister(&full);
        }
        // Wait briefly so the daemon flushes TTL=0 goodbye packets before exit.
        if let Ok(done) = self.daemon.shutdown() {
            let _ = done.recv_timeout(std::time::Duration::from_millis(250));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(any(target_os = "linux", target_os = "macos"))]
    #[test]
    fn publisher_keeps_both_families_on_the_selected_interface() {
        use mdns_sd::DaemonStatus;
        use std::net::{IpAddr, Ipv4Addr};
        use std::time::Duration;

        let browser = Discovery::open("_dangofbt-hid._udp.local.", None, false).unwrap();
        let interfaces = || {
            let status = browser.daemon.status().unwrap();
            let DaemonStatus::Running(state) = status.recv_timeout(Duration::from_secs(2)).unwrap()
            else {
                panic!("mDNS daemon stopped")
            };
            state.enabled_intfs().to_vec()
        };
        let before = interfaces();
        // A route whose multicast join failed must not silence discovery.
        scope_publisher(&browser.daemon, Ipv4Addr::UNSPECIFIED).unwrap();
        assert_eq!(interfaces(), before);

        // Use the loopback membership so this also works in an offline test.
        let Some(local) = before.iter().find(|i| {
            i.ipv4().is_some_and(|g| {
                g.is_joined() && g.addrs().contains(&IpAddr::V4(Ipv4Addr::LOCALHOST))
            })
        }) else {
            return;
        };
        scope_publisher(&browser.daemon, Ipv4Addr::LOCALHOST).unwrap();
        assert_eq!(interfaces(), std::slice::from_ref(local));
    }

    #[test]
    #[cfg_attr(
        windows,
        ignore = "binds 0.0.0.0:5353 and [::]:5353 multicast sockets, triggering Windows Firewall prompts"
    )]
    fn multicast_browser_opens_and_stops() {
        let mut browser = Discovery::open("_dangofbt-hid._udp.local.", None, true).unwrap();
        browser.snapshot().unwrap();
    }
}
