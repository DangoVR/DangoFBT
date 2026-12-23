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

impl Discovery {
    pub fn open(kind: &str, advert: Option<&Announcement>, browse: bool) -> io::Result<Self> {
        let mut this = Self {
            daemon: ServiceDaemon::new().map_err(io::Error::other)?,
            published: None,
            events: None,
            records: BTreeMap::new(),
        };
        if let Some(service) = advert {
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
        let _ = self.daemon.shutdown();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn multicast_browser_opens_and_stops() {
        let mut browser = Discovery::open("_dangofbt-hid._udp.local.", None, true).unwrap();
        browser.snapshot().unwrap();
    }
}
