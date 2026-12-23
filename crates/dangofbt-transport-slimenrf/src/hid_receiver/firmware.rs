//! Shared firmware metadata query routing over active legacy SlimeNRF HID streams.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, mpsc};
use std::time::Duration;

use dangofbt_domain::MonoTime;
use dangofbt_host_core::HidFirmwareBridge;
use dangofbt_protocol::hid::{FirmwareInfo, FirmwareInfoAssembler, RECEIVER_OTA_ID};

use super::{Command, HidDeviceTransport, SlimeHidDecoder, send_command};

const QUERY_TIMEOUT: Duration = Duration::from_secs(12);
const OTA_QUIET_PERIOD: Duration = Duration::from_secs(15);

/// Thread-safe routing table mapping active legacy receiver USB serials to firmware query channels.
#[derive(Debug, Default)]
pub struct FirmwareRoutes(Mutex<BTreeMap<Arc<str>, Route>>);

#[derive(Debug)]
struct Route {
    requests: mpsc::SyncSender<Request>,
    outstanding: Vec<u8>,
}

struct Request {
    target: u8,
    address: Option<[u8; 6]>,
    reply: mpsc::Sender<FirmwareInfo>,
}

impl Request {
    fn matches(&self, decoder: &SlimeHidDecoder) -> bool {
        self.address
            .is_none_or(|addr| decoder.legacy_tracker_address(self.target) == Some(addr))
    }
}

impl FirmwareRoutes {
    /// Creates an empty firmware route table.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns whether `serial` currently has a live legacy SlimeNRF v2 receiver session.
    #[must_use]
    pub fn supports(&self, serial: &str) -> bool {
        self.0
            .lock()
            .expect("HID routes poisoned")
            .contains_key(serial)
    }

    /// Queues a firmware metadata query for the receiver (`None`) or a paired tracker `(slot, addr)`.
    #[must_use]
    pub fn query(
        &self,
        serial: &str,
        tracker: Option<(u8, [u8; 6])>,
    ) -> Option<mpsc::Receiver<FirmwareInfo>> {
        let (target, address) = match tracker {
            Some((slot, addr)) if slot < RECEIVER_OTA_ID => (slot, Some(addr)),
            Some(_) => return None,
            None => (RECEIVER_OTA_ID, None),
        };
        let mut routes = self.0.lock().expect("HID routes poisoned");
        let route = routes.get_mut(serial)?;
        if route.outstanding.contains(&target) {
            return None;
        }
        let (reply, rx) = mpsc::channel();
        route
            .requests
            .try_send(Request {
                target,
                address,
                reply,
            })
            .ok()?;
        route.outstanding.push(target);
        Some(rx)
    }

    pub(super) fn register(&self, serial: &str) -> Option<Client<'_>> {
        let mut routes = self.0.lock().expect("HID routes poisoned");
        if routes.contains_key(serial) {
            return None;
        }
        let serial = Arc::<str>::from(serial);
        let (tx, requests) = mpsc::sync_channel(2);
        routes.insert(
            Arc::clone(&serial),
            Route {
                requests: tx,
                outstanding: Vec::new(),
            },
        );
        Some(Client {
            routes: self,
            serial,
            requests,
            active: None,
            ota_until: Duration::ZERO,
        })
    }
}

impl HidFirmwareBridge for FirmwareRoutes {
    fn supports(&self, serial: &str) -> bool {
        Self::supports(self, serial)
    }

    fn query(
        &self,
        serial: &str,
        tracker: Option<(u8, [u8; 6])>,
    ) -> Option<mpsc::Receiver<FirmwareInfo>> {
        Self::query(self, serial, tracker)
    }
}

struct Active {
    request: Request,
    assembler: FirmwareInfoAssembler,
    deadline: Duration,
}

pub(super) struct Client<'a> {
    routes: &'a FirmwareRoutes,
    serial: Arc<str>,
    requests: mpsc::Receiver<Request>,
    active: Option<Active>,
    ota_until: Duration,
}

impl Drop for Client<'_> {
    fn drop(&mut self) {
        self.routes
            .0
            .lock()
            .expect("HID routes poisoned")
            .remove(&self.serial);
    }
}

impl Client<'_> {
    fn release(&self, target: u8) {
        let mut routes = self.routes.0.lock().expect("HID routes poisoned");
        if let Some(route) = routes.get_mut(&self.serial) {
            route.outstanding.retain(|&id| id != target);
        }
    }

    pub(super) fn poll(
        &mut self,
        device: &mut impl HidDeviceTransport,
        decoder: &SlimeHidDecoder,
        report: &[u8],
        now: MonoTime,
    ) {
        let now = now.as_duration();
        let mut complete = false;
        for packet in report.as_chunks::<16>().0 {
            // OTA ready, receiving, verified or activating may belong to another host tool.
            if packet[0] == 0xF4 && matches!(packet[2], 1..=3 | 5) {
                self.ota_until = now + OTA_QUIET_PERIOD;
            } else if packet[0] == 0xF1
                && let Some(active) = &mut self.active
            {
                complete |= active.assembler.push(packet);
                if active.assembler.has_base() {
                    active.deadline = active.deadline.min(now + Duration::from_millis(150));
                }
            }
        }
        if let Some(active) = &self.active {
            let valid = now >= self.ota_until && active.request.matches(decoder);
            if valid && !complete && now < active.deadline {
                return;
            }
            self.release(active.request.target);
            if valid && let Some(info) = active.assembler.finish() {
                let _ = active.request.reply.send(info);
            }
            self.active = None;
        }
        if let Ok(request) = self.requests.try_recv() {
            let target = request.target;
            if now >= self.ota_until
                && request.matches(decoder)
                && send_command(device, Command::QueryFirmwareInfo { target }).is_ok()
            {
                self.active = Some(Active {
                    request,
                    assembler: FirmwareInfoAssembler::new(target),
                    deadline: now + QUERY_TIMEOUT,
                });
            } else {
                self.release(target);
            }
        }
    }
}
