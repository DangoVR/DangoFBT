//! Forwarding has its own per-machine store. It is never a profile setting.
use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::net::{IpAddr, SocketAddr};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, mpsc};

use dangofbt_protocol::hid_forward::{DEFAULT_PORT, Redundancy};
use dangofbt_transport_slimenrf::DongleArbitrator;
use serde::{Deserialize, Serialize};

use crate::device::UsbOpen;
use crate::identity::{Fingerprint, Identity, Secret, decode, encode, random, save_private};

const FILE: &str = "hid_forward.json";
pub(crate) const MAX_DEVICES: usize = 16;

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum Mode {
    #[default]
    Off,
    Host,
    Relay,
}

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum RedundancyPolicy {
    #[default]
    Auto,
    Off,
    Copy1,
    Copy2,
}

impl RedundancyPolicy {
    pub(crate) const fn to_u8(self) -> u8 {
        match self {
            Self::Auto => 0,
            Self::Off => 1,
            Self::Copy1 => 2,
            Self::Copy2 => 3,
        }
    }

    pub(crate) const fn from_u8(value: u8) -> Self {
        match value {
            1 => Self::Off,
            2 => Self::Copy1,
            3 => Self::Copy2,
            _ => Self::Auto,
        }
    }

    pub(crate) const fn resolve(self, adaptive: Redundancy) -> Redundancy {
        match self {
            Self::Auto => adaptive,
            Self::Off => Redundancy::Off,
            Self::Copy1 => Redundancy::Copy1,
            Self::Copy2 => Redundancy::Copy2,
        }
    }
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub(crate) struct Settings {
    pub mode: Mode,
    pub name: String,
    pub port: u16,
    pub target: String,
    pub trusted: BTreeMap<String, String>,
    pub pins: BTreeMap<String, String>,
    pub secret: Option<String>,
    pub keep_awake: bool,
    pub redundancy: RedundancyPolicy,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            mode: Mode::Off,
            name: "DangoFBT".into(),
            port: DEFAULT_PORT,
            target: String::new(),
            trusted: BTreeMap::new(),
            pins: BTreeMap::new(),
            secret: None,
            keep_awake: false,
            redundancy: RedundancyPolicy::Auto,
        }
    }
}

#[derive(Clone)]
pub(crate) struct Pairing {
    pub host: Fingerprint,
    pub key: Secret,
}

/// A pairing URI always binds the full certificate fingerprint and address.
pub(crate) fn pairing_uri(uri: &str) -> io::Result<(String, Pairing)> {
    let (target, query) = uri
        .strip_prefix("dhid://")
        .and_then(|s| s.split_once('?'))
        .ok_or_else(|| invalid("invalid HID pairing URI"))?;
    let target = address(target)?;
    let mut fp = None;
    let mut secret = None;
    for part in query.split('&') {
        match part.split_once('=') {
            Some(("fp", value)) if fp.is_none() => fp = Some(decode(value)?),
            Some(("k", value)) if secret.is_none() => secret = Some(decode(value)?),
            _ => return Err(invalid("invalid HID pairing URI")),
        }
    }
    Ok((
        target,
        Pairing {
            host: fp.ok_or_else(|| invalid("missing host fingerprint"))?,
            key: secret.ok_or_else(|| invalid("missing pairing secret"))?,
        },
    ))
}

fn invalid(message: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, message)
}

pub(crate) fn address(text: &str) -> io::Result<String> {
    let text = text.trim();
    if let Ok(addr) = text.parse::<SocketAddr>()
        && addr.port() != 0
        && !addr.ip().is_unspecified()
        && !addr.ip().is_multicast()
    {
        return Ok(addr.to_string());
    }
    let Some((host, port)) = text.rsplit_once(':') else {
        return Err(invalid("expected host:port or [IPv6]:port"));
    };
    let host = host.trim_end_matches('.').to_ascii_lowercase();
    if host.is_empty()
        || host.len() > 253
        || host.parse::<IpAddr>().is_ok()
        || host.split('.').any(|s| {
            s.is_empty()
                || s.len() > 63
                || s.starts_with('-')
                || s.ends_with('-')
                || !s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
        })
    {
        return Err(invalid("invalid HID host address"));
    }
    let port = port
        .parse::<u16>()
        .ok()
        .filter(|p| *p != 0)
        .ok_or_else(|| invalid("invalid HID port"))?;
    Ok(format!("{host}:{port}"))
}

/// Public data is deliberately separate from the serializable machine file.
#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Status {
    pub mode: Mode,
    pub name: String,
    pub target: String,
    pub port: u16,
    pub keep_awake: bool,
    pub redundancy: RedundancyPolicy,
    pub pairing_available: bool,
    pub listening: bool,
    pub connected: bool,
    pub browsing: bool,
    pub local_address: Option<String>,
    pub local_addresses: Vec<LocalAddress>,
    pub discovery_error: Option<String>,
    pub error: Option<String>,
    pub peers: Vec<Peer>,
    pub pending: Vec<Approval>,
    pub discovered: Vec<Discovered>,
    pub devices: Vec<RemoteDongleStatus>,
    /// Both directions of active, authorized QUIC connections, including ACKs.
    /// Byte counts are UDP payloads and exclude IP, UDP and tunnel headers.
    pub udp_packets: u64,
    pub udp_payload_bytes: u64,
}

#[derive(Debug, Clone, Serialize, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct LocalAddress {
    pub interface: String,
    pub address: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Peer {
    pub name: String,
    pub fingerprint: String,
}
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Approval {
    pub id: String,
    pub name: String,
    pub sas: String,
    pub fingerprint: String,
    pub confirmed: bool,
}
#[derive(Debug, Clone, Serialize, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Discovered {
    pub name: String,
    pub address: String,
    pub fingerprint: String,
}

#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RemoteDongleStatus {
    pub peer: String,
    pub fingerprint: String,
    pub generation: u32,
    pub product: String,
    pub dongle_id: Option<String>,
    pub rtt_us: u64,
    pub owd_us: Option<u64>,
    pub jitter_us: u32,
    pub loss_permille: u16,
    pub redundancy: u8,
    pub recovered: u64,
    pub lost: u64,
    pub reliable: u64,
    pub motion: u64,
    pub esb_loss_permille: Option<u16>,
}

pub(crate) struct State {
    pub(super) runtime: Option<crate::Runtime>,
    pub(super) lookup: Option<crate::driver::Lookup>,
    pub config: Settings,
    pub pairing: Option<Pairing>,
    pub status: Status,
    pub decisions: BTreeMap<String, bool>,
    pub usb: Option<mpsc::SyncSender<UsbOpen>>,
    pub identity: Option<Arc<Identity>>,
}

/// The only writable capability exported to the desktop and mobile UI.
pub struct Forwarding {
    dir: PathBuf,
    session_defaults: Option<Settings>,
    pub(crate) started: std::time::Instant,
    pub(crate) state: Mutex<State>,
    pub(crate) revision: AtomicU64,
    pub(crate) relay: AtomicBool,
    pub(crate) redundancy_policy: AtomicU8,
    pub(crate) waker: Mutex<Option<Arc<mio::Waker>>>,
    pub(crate) owners: DongleArbitrator,
}

impl std::fmt::Debug for Forwarding {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Forwarding")
            .field("relay", &self.relay)
            .finish_non_exhaustive()
    }
}

impl Forwarding {
    /// Loading a fresh installation does not create files, open sockets or advertise.
    pub fn load(dir: &Path) -> Self {
        let loaded = match fs::read(dir.join(FILE)) {
            Ok(bytes) => serde_json::from_slice::<Settings>(&bytes).map_err(io::Error::other),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Settings::default()),
            Err(e) => Err(e),
        };
        let mut status = Status::default();
        let mut config = loaded.unwrap_or_else(|e| {
            status.error = Some(e.to_string());
            Settings::default()
        });
        let mut identity = None;
        if config.mode != Mode::Off {
            match Identity::load(dir) {
                Ok(id) => identity = Some(Arc::new(id)),
                Err(e) => {
                    status.error = Some(e.to_string());
                    config.mode = Mode::Off;
                }
            }
        }
        let redundancy_policy = AtomicU8::new(config.redundancy.to_u8());
        Self {
            dir: dir.to_owned(),
            session_defaults: None,
            started: std::time::Instant::now(),
            revision: AtomicU64::new(0),
            relay: AtomicBool::new(config.mode == Mode::Relay),
            redundancy_policy,
            state: Mutex::new(State {
                runtime: None,
                lookup: None,
                config,
                identity,
                pairing: None,
                status,
                usb: None,
                decisions: BTreeMap::new(),
            }),
            owners: DongleArbitrator::default(),
            waker: Mutex::default(),
        }
    }

    /// A headless invocation persists trust decisions but leaves the user's
    /// normal startup mode, target and hosting preferences alone.
    pub fn headless(dir: &Path, target: &str, uri: Option<&str>, name: &str) -> io::Result<Self> {
        let mut svc = Self::load(dir);
        let original = svc.lock().config.clone();
        svc.session_defaults = Some(original);
        svc.connect(target, uri, name)?;
        Ok(svc)
    }

    pub(crate) fn lock(&self) -> std::sync::MutexGuard<'_, State> {
        self.state.lock().expect("forwarding state")
    }

    pub fn status(&self) -> Status {
        let state = self.lock();
        let c = &state.config;
        Status {
            mode: c.mode,
            name: c.name.clone(),
            target: c.target.clone(),
            port: c.port,
            keep_awake: c.keep_awake,
            redundancy: c.redundancy,
            pairing_available: c.secret.is_some(),
            peers: c
                .trusted
                .iter()
                .map(|(fp, name)| Peer {
                    name: name.clone(),
                    fingerprint: fp.clone(),
                })
                .collect(),
            ..state.status.clone()
        }
    }

    pub(crate) fn wake(&self) {
        if let Some(waker) = self.waker.lock().expect("HID waker").as_ref() {
            let _ = waker.wake();
        }
    }

    fn save(&self, config: &Settings) -> io::Result<()> {
        let mut saved;
        let config = if let Some(base) = &self.session_defaults {
            saved = base.clone();
            saved.pins.clone_from(&config.pins);
            saved.trusted.clone_from(&config.trusted);
            &saved
        } else {
            config
        };
        save_private(
            &self.dir.join(FILE),
            &serde_json::to_vec_pretty(config)?,
            true,
        )
    }

    fn change(
        &self,
        state: &mut State,
        config: Settings,
        pairing: Option<Pairing>,
    ) -> io::Result<()> {
        if config.mode != Mode::Off && state.identity.is_none() {
            state.identity = Some(Arc::new(Identity::load(&self.dir)?));
        }
        if config.mode != Mode::Off {
            state.start_worker()?;
        }
        self.save(&config)?;
        state.usb = None;
        state.decisions.clear();
        state.status = Status::default();
        state.pairing = pairing;
        self.relay
            .store(config.mode == Mode::Relay, Ordering::Release);
        state.config = config;
        self.revision.fetch_add(1, Ordering::AcqRel);
        self.wake();
        Ok(())
    }

    /// A rejected invitation, expired approval or mismatched pin must not
    /// trigger a new pairing prompt on every reconnect attempt.
    pub(crate) fn rejected(&self, revision: u64, error: &io::Error) -> io::Result<()> {
        let mut state = self.lock();
        if self.revision.load(Ordering::Acquire) == revision && state.config.mode == Mode::Relay {
            self.disable_locked(&mut state)?;
            state.status.error = Some(error.to_string());
        }
        Ok(())
    }

    pub fn disable(&self) -> io::Result<()> {
        self.disable_locked(&mut self.lock())
    }

    fn disable_locked(&self, state: &mut State) -> io::Result<()> {
        let mut config = state.config.clone();
        config.mode = Mode::Off;
        config.secret = None;
        self.change(state, config, None)
    }

    pub fn host(&self, port: u16, name: &str) -> io::Result<()> {
        if port == 0 {
            return Err(invalid("invalid HID port"));
        }
        let mut state = self.lock();
        let mut config = state.config.clone();
        config.mode = Mode::Host;
        config.secret = None;
        config.port = port;
        config.name = valid_name(name)?;
        self.change(&mut state, config, None)
    }

    /// New links replace prior ones. The key is consumed on successful pairing.
    pub fn new_pairing_uri(&self, ip: IpAddr) -> io::Result<String> {
        let port = self.lock().config.port;
        self.pairing_link(&SocketAddr::new(ip, port).to_string())
    }

    /// May use a VPN hostname or an external port mapped to this host.
    pub fn pairing_link(&self, target: &str) -> io::Result<String> {
        let target = address(target)?;
        let mut state = self.lock();
        if state.config.mode != Mode::Host || !state.status.listening {
            return Err(invalid("HID host is not listening"));
        }
        let id = state
            .identity
            .as_ref()
            .ok_or_else(|| invalid("missing host identity"))?;
        let secret = encode(&random::<16>()?);
        let uri = format!("dhid://{target}?fp={}&k={secret}", encode(&id.fp));
        let mut config = state.config.clone();
        config.secret = Some(secret);
        self.save(&config)?;
        state.config = config;
        Ok(uri)
    }

    pub fn cancel_link(&self) -> io::Result<()> {
        let mut state = self.lock();
        let mut config = state.config.clone();
        config.secret = None;
        self.save(&config)?;
        state.config = config;
        Ok(())
    }

    /// The optional pairing link must refer to the exact manual target.
    pub fn connect(&self, target: &str, uri: Option<&str>, name: &str) -> io::Result<()> {
        let (target, pairing) = if let Some(uri) = uri.filter(|s| !s.is_empty()) {
            let (addr, pairing) = pairing_uri(uri.trim())?;
            if !target.trim().is_empty() && address(target)? != addr {
                return Err(invalid("pairing address mismatch"));
            }
            (addr, Some(pairing))
        } else {
            (address(target)?, None)
        };
        let mut state = self.lock();
        let mut config = state.config.clone();
        if let Some(pair) = &pairing
            && config
                .pins
                .get(&target)
                .is_some_and(|pin| *pin != encode(&pair.host))
        {
            return Err(invalid("saved host fingerprint changed"));
        }
        config.mode = Mode::Relay;
        config.target = target;
        config.name = valid_name(name)?;
        config.secret = None;
        self.change(&mut state, config, pairing)
    }

    pub fn keep_awake(&self, enabled: bool) -> io::Result<()> {
        let mut state = self.lock();
        let mut config = state.config.clone();
        config.keep_awake = enabled;
        self.save(&config)?;
        state.config = config;
        Ok(())
    }

    pub fn set_redundancy(&self, policy: RedundancyPolicy) -> io::Result<()> {
        let mut state = self.lock();
        let mut config = state.config.clone();
        config.redundancy = policy;
        self.save(&config)?;
        state.config = config;
        self.redundancy_policy
            .store(policy.to_u8(), Ordering::Release);
        self.wake();
        Ok(())
    }

    /// Browsing is transient and never grants trust or switches the USB owner.
    pub fn browse(&self, enabled: bool) -> io::Result<()> {
        let mut state = self.lock();
        if enabled {
            state.start_worker()?;
        }
        state.status.browsing = enabled;
        if !enabled {
            state.status.discovered.clear();
            state.status.discovery_error = None;
        }
        self.wake();
        Ok(())
    }

    pub fn confirm(&self, id: &str, approved: bool) -> io::Result<()> {
        let mut state = self.lock();
        let entry = state
            .status
            .pending
            .iter_mut()
            .find(|s| s.id == id && !s.confirmed)
            .ok_or_else(|| invalid("pairing request expired"))?;
        entry.confirmed = true;
        state.decisions.insert(id.to_owned(), approved);
        self.wake();
        Ok(())
    }

    pub fn revoke(&self, fp: &str) -> io::Result<()> {
        let mut state = self.lock();
        let mut config = state.config.clone();
        if config.trusted.remove(fp).is_none() {
            return Err(invalid("unknown peer"));
        }
        if config.mode == Mode::Relay
            && config.pins.get(&config.target).is_some_and(|pin| pin == fp)
        {
            config.mode = Mode::Off;
        }
        config.pins.retain(|_, pin| pin != fp);
        config.secret = None;
        self.save(&config)?;
        if config.mode != state.config.mode {
            state.usb = None;
            self.relay.store(false, Ordering::Release);
            self.revision.fetch_add(1, Ordering::AcqRel);
        }
        state.config = config;
        self.wake();
        Ok(())
    }

    pub(crate) fn remember(
        &self,
        revision: u64,
        peer: Fingerprint,
        name: &str,
        consume: Option<Secret>,
    ) -> io::Result<()> {
        let mut state = self.lock();
        if self.revision.load(Ordering::Acquire) != revision {
            return Err(invalid("forwarding mode changed"));
        }
        let mut c = state.config.clone();
        let fp = encode(&peer);
        if let Some(key) = consume {
            if c.secret.as_deref() != Some(encode(&key).as_str()) {
                return Err(invalid("pairing link expired"));
            }
            c.secret = None;
        }
        if c.mode == Mode::Relay {
            if c.pins.get(&c.target).is_some_and(|pin| *pin != fp) {
                return Err(invalid("saved host fingerprint changed"));
            }
            c.pins.insert(c.target.clone(), fp.clone());
        }
        c.trusted.insert(fp, name.to_owned());
        self.save(&c)?;
        state.config = c;
        state.pairing = None;
        Ok(())
    }
}

pub(crate) fn valid_name(s: &str) -> io::Result<String> {
    let s = s.trim();
    if s.is_empty() || s.len() > 96 || s.chars().any(char::is_control) {
        return Err(invalid("invalid device name"));
    }
    Ok(s.to_owned())
}
