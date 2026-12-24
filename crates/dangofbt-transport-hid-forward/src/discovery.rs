//! Discovery is independent of both the VRChat bridge and QUIC timers.
//! No TXT key (including the fingerprint) is passed to the trust store.
use std::collections::BTreeMap;
use std::io;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

use crate::{
    Discovered, Forwarding, LocalAddress, Mode, driver,
    identity::{decode, encode},
    session::Resources,
    settings::valid_name,
};
use dangofbt_host_core::{
    CoreHandle,
    mdns::{Announcement, Discovery, Resolved, local_ipv4},
};

const SERVICE: &str = "_dangofbt-hid._udp.local.";

pub(crate) fn with_discovery(shared: Resources, core: CoreHandle) -> io::Result<()> {
    if shared.control.bind_loopback_only() {
        return driver::run(shared, core);
    }
    let service = shared.service.clone();
    thread::scope(|scope| {
        let (stop, done) = mpsc::channel::<()>();
        thread::Builder::new()
            .name("dangofbt-hid-discovery".into())
            .spawn_scoped(scope, move || run(&service, &done))?;
        // A panic also drops this sender before the scope joins the browser.
        let _stop = stop;
        driver::run(shared, core)
    })
}

fn advertised(name: &str, port: u16, fp: &[u8; 32]) -> Announcement {
    let id = u64::from_be_bytes(fp[..8].try_into().expect("prefix"));
    Announcement {
        instance: format!("DangoFBT-{id:016x}"),
        port,
        txt: vec![
            ("v".into(), "1".into()),
            ("name".into(), name.into()),
            ("fp".into(), encode(fp)),
        ],
    }
}

fn resolve(rows: Vec<Resolved>, own: Option<&str>, lan: Option<Ipv4Addr>) -> Vec<Discovered> {
    let mut targets = BTreeMap::new();
    for row in rows {
        let text = |k: &str| row.txt.get(k).and_then(|v| std::str::from_utf8(v).ok());
        let Some(fp) = text("fp") else { continue };
        let ip = row.address.ip();
        if text("v") != Some("1")
            || decode::<32>(fp).is_err()
            || own == Some(fp)
            || ip.is_unspecified()
            || ip.is_multicast()
            || row.address.port() == 0
        {
            continue;
        }
        let Ok(name) = valid_name(text("name").unwrap_or(&row.instance)) else {
            continue;
        };
        // Bonjour can return VM bridges alongside Wi-Fi. Rank IPv4 candidates
        // by longest common prefix with our LAN route. Keep IPv6 scopes intact.
        let priority = match ip {
            IpAddr::V4(ip) if !ip.is_link_local() && !ip.is_loopback() => {
                let shared = lan.map_or(0, |local| {
                    (u32::from(local) ^ u32::from(ip)).leading_zeros()
                });
                (0, 32 - shared)
            }
            IpAddr::V6(ip) if !ip.is_unicast_link_local() && !ip.is_loopback() => (1, 0),
            _ => (2, 0),
        };
        let key = (priority, row.address, name);
        targets
            .entry(fp.to_owned())
            .and_modify(|old| {
                if key < *old {
                    *old = key.clone()
                }
            })
            .or_insert(key);
    }
    targets
        .into_iter()
        .take(64)
        .map(|(fingerprint, (_, address, name))| Discovered {
            fingerprint,
            address: address.to_string(),
            name,
        })
        .collect()
}

fn sanitize_interface(name: &str, ip: IpAddr) -> String {
    let cleaned: String = name
        .trim()
        .chars()
        .filter(|ch| !ch.is_control())
        .take(48)
        .collect();
    if cleaned.is_empty() {
        if ip.is_ipv4() {
            "IPv4".into()
        } else {
            "IPv6".into()
        }
    } else {
        cleaned
    }
}

fn usable_local_ip(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => {
            !v4.is_loopback() && !v4.is_unspecified() && !v4.is_multicast() && !v4.is_link_local()
        }
        IpAddr::V6(v6) => {
            !v6.is_loopback()
                && !v6.is_unspecified()
                && !v6.is_multicast()
                && !v6.is_unicast_link_local()
        }
    }
}

fn collect_local_addresses(
    entries: impl IntoIterator<Item = (String, IpAddr)>,
    port: u16,
    preferred: Option<Ipv4Addr>,
) -> Vec<LocalAddress> {
    let mut by_ip: BTreeMap<IpAddr, (u8, String)> = BTreeMap::new();
    let insert = |by_ip: &mut BTreeMap<IpAddr, (u8, String)>, interface: String, ip: IpAddr| {
        if !usable_local_ip(ip) {
            return;
        }
        let rank = match ip {
            IpAddr::V4(v4) if preferred == Some(v4) => 0,
            IpAddr::V4(_) => 1,
            IpAddr::V6(_) => 2,
        };
        let label = sanitize_interface(&interface, ip);
        by_ip
            .entry(ip)
            .and_modify(|existing| {
                if (rank, label.to_ascii_lowercase())
                    < (existing.0, existing.1.to_ascii_lowercase())
                {
                    *existing = (rank, label.clone());
                }
            })
            .or_insert((rank, label));
    };
    for (interface, ip) in entries {
        insert(&mut by_ip, interface, ip);
    }
    if let Some(lan) = preferred
        && !by_ip.contains_key(&IpAddr::V4(lan))
    {
        insert(&mut by_ip, "LAN".into(), IpAddr::V4(lan));
    }
    let mut list: Vec<_> = by_ip
        .into_iter()
        .map(|(ip, (rank, interface))| {
            let address = SocketAddr::new(ip, port).to_string();
            (rank, interface.to_ascii_lowercase(), address, interface)
        })
        .collect();
    list.sort_by(|a, b| (a.0, &a.1, &a.2).cmp(&(b.0, &b.1, &b.2)));
    list.into_iter()
        .take(16)
        .map(|(_, _, address, interface)| LocalAddress { interface, address })
        .collect()
}

pub(crate) fn local_addresses(port: u16, preferred: Option<Ipv4Addr>) -> Vec<LocalAddress> {
    let entries = if_addrs::get_if_addrs()
        .unwrap_or_default()
        .into_iter()
        .filter(|iface| iface.is_oper_up())
        .map(|iface| {
            let ip = iface.ip();
            (iface.name, ip)
        });
    collect_local_addresses(entries, port, preferred)
}

fn run(service: &Forwarding, done: &mpsc::Receiver<()>) {
    let mut active = None;
    let mut last = (None, false);
    let mut retry = Instant::now();
    let mut refresh = Instant::now();
    let mut lan = None;
    loop {
        let (advert, browse, own) = {
            let state = service.lock();
            let id = state.identity.as_ref();
            let advert = if state.config.mode == Mode::Host && state.status.listening {
                id.map(|id| advertised(&state.config.name, state.config.port, &id.fp))
            } else {
                None
            };
            (advert, state.status.browsing, id.map(|id| encode(&id.fp)))
        };
        let now = Instant::now();
        if last.0 != advert || last.1 != browse {
            active = None;
            last = (advert.clone(), browse);
            retry = now;
            refresh = now;
            let mut state = service.lock();
            state.status.discovered.clear();
            state.status.discovery_error = None;
            if advert.is_none() {
                state.status.local_address = None;
                state.status.local_addresses.clear();
            }
        }
        let enabled = advert.is_some() || browse;
        if enabled && now >= refresh {
            let route = local_ipv4().ok();
            // The Linux publisher follows the multicast interface. Reopen
            // only discovery when switching networks, leaving QUIC alone.
            #[cfg(target_os = "linux")]
            if route != lan && advert.is_some() {
                active = None;
                retry = now;
            }
            lan = route;
            if let Some(advert) = &advert {
                let addresses = local_addresses(advert.port, lan);
                let mut state = service.lock();
                if state.config.mode == Mode::Host
                    && state.status.listening
                    && state.config.port == advert.port
                {
                    state.status.local_address = addresses
                        .first()
                        .map(|entry| entry.address.clone())
                        .or_else(|| lan.map(|ip| SocketAddr::from((ip, advert.port)).to_string()));
                    state.status.local_addresses = addresses;
                }
            }
            refresh = now + Duration::from_secs(5);
        }
        if enabled && now >= retry {
            let update = (|| -> io::Result<Vec<Resolved>> {
                if active.is_none() {
                    active = Some(Discovery::open(SERVICE, advert.as_ref(), browse)?)
                }
                active.as_mut().expect("open browser").snapshot()
            })();
            match update {
                Ok(rows) => {
                    let found = resolve(rows, own.as_deref(), lan);
                    let mut state = service.lock();
                    state.status.discovery_error = None;
                    if state.status.browsing {
                        state.status.discovered = found
                    }
                }
                Err(e) => {
                    active = None;
                    retry = now + Duration::from_secs(5);
                    let mut state = service.lock();
                    state.status.discovered.clear();
                    state.status.discovery_error = Some(e.to_string());
                }
            }
        }
        let delay = if enabled { 200 } else { 500 };
        if !matches!(
            done.recv_timeout(Duration::from_millis(delay)),
            Err(mpsc::RecvTimeoutError::Timeout)
        ) {
            return;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn row(addr: &str, fp: u8) -> Resolved {
        let a = advertised("Hôte", 21120, &[fp; 32]);
        Resolved {
            instance: a.instance,
            address: addr.parse().unwrap(),
            txt: a
                .txt
                .into_iter()
                .map(|(k, v)| (k, v.into_bytes()))
                .collect(),
            slot: 0,
        }
    }
    #[test]
    fn discovery_prefers_the_active_lan_over_lower_numbered_virtual_adapters() {
        let rows = vec![
            row("10.211.55.2:21120", 1),
            row("127.0.0.1:21120", 1),
            row("192.168.2.35:21120", 1),
            row("10.37.129.2:21120", 1),
        ];
        let found = resolve(rows, None, Some(Ipv4Addr::new(192, 168, 2, 11)));
        assert_eq!(found[0].address, "192.168.2.35:21120");
    }

    #[test]
    fn discovery_deduplicates_and_filters_unusable_and_self_records() {
        let mut invalid = row("192.0.2.3:66", 2);
        invalid.txt.insert("fp".into(), vec![255]);
        let rows = vec![
            row("[2001:db8::5]:99", 1),
            row("192.0.2.3:66", 1),
            invalid,
            row("[fe80::2%4]:99", 3),
            row("224.0.0.1:123", 5),
            row("192.0.2.1:88", 4),
        ];
        let found = resolve(rows, Some(&encode(&[4; 32])), None);
        assert_eq!(found.len(), 2);
        assert_eq!(found[0].name, "Hôte");
        assert!(found.iter().any(|r| r.address == "[fe80::2%4]:99"));
        assert!(found.iter().any(|r| r.address == "192.0.2.3:66"));
    }

    #[test]
    fn local_addresses_prioritize_active_lan_and_filter_unroutable_ips() {
        let entries = vec![
            ("lo".into(), "127.0.0.1".parse().unwrap()),
            ("lo".into(), "::1".parse().unwrap()),
            ("en0".into(), "fe80::1".parse().unwrap()),
            ("en0".into(), "169.254.1.9".parse().unwrap()),
            ("tailscale0".into(), "100.64.0.9".parse().unwrap()),
            ("eth0".into(), "2001:db8::5".parse().unwrap()),
            ("Wi-Fi".into(), "192.168.1.20".parse().unwrap()),
            ("dup".into(), "192.168.1.20".parse().unwrap()),
        ];
        let list = collect_local_addresses(entries, 21120, Some(Ipv4Addr::new(192, 168, 1, 20)));
        assert_eq!(
            list,
            vec![
                LocalAddress {
                    interface: "dup".into(),
                    address: "192.168.1.20:21120".into(),
                },
                LocalAddress {
                    interface: "tailscale0".into(),
                    address: "100.64.0.9:21120".into(),
                },
                LocalAddress {
                    interface: "eth0".into(),
                    address: "[2001:db8::5]:21120".into(),
                },
            ]
        );
        // Falls back to the routed LAN IP when interface enumeration omits it.
        let fallback = collect_local_addresses(Vec::new(), 21120, Some(Ipv4Addr::new(10, 0, 0, 5)));
        assert_eq!(
            fallback,
            vec![LocalAddress {
                interface: "LAN".into(),
                address: "10.0.0.5:21120".into(),
            }]
        );
    }
}
