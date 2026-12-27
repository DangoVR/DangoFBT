//! Shared firmware metadata query routing over active legacy SlimeNRF HID streams.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, mpsc};
use std::time::Duration;

use dangofbt_domain::MonoTime;
use dangofbt_host_core::HidFirmwareBridge;
use dangofbt_protocol::hid::{FirmwareInfo, FirmwareInfoAssembler, RECEIVER_OTA_ID};

use super::tap::{TapOwner, WriteGate};
use super::{Command, HidDeviceTransport, SlimeHidDecoder, send_command};

const QUERY_TIMEOUT: Duration = Duration::from_secs(12);
const OTA_QUIET_PERIOD: Duration = Duration::from_secs(15);
/// Maximum delay between a tap write and the resulting `0xF4` OTA status
/// packet for attributing the OTA session to that sender.
const OTA_ATTRIBUTION_WINDOW: Duration = Duration::from_secs(5);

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
            deferred: None,
            ota_until: Duration::ZERO,
            ota_owner: None,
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
    deferred: Option<Request>,
    ota_until: Duration,
    ota_owner: Option<TapOwner>,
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

    /// Reissue an interrupted query after OTA, without mixing parts from different replies.
    pub(super) fn defer(&mut self) {
        if let Some(active) = self.active.take() {
            self.deferred = Some(active.request);
        }
    }

    /// Determines which external raw HID output writes may run on this receiver:
    /// active `0xF0` queries defer all external writes, unowned OTA quiet
    /// periods defer all external writes, and owned OTA sessions permit only the
    /// initiating sender's writes.
    pub(super) fn write_gate(&self, now: MonoTime) -> WriteGate {
        if self.active.is_some() || self.deferred.is_some() {
            WriteGate::DeferAll
        } else if now.as_duration() < self.ota_until {
            match self.ota_owner {
                Some(owner) => WriteGate::AllowOwner(owner),
                None => WriteGate::DeferAll,
            }
        } else {
            WriteGate::AllowAll
        }
    }

    pub(super) fn poll(
        &mut self,
        device: &mut impl HidDeviceTransport,
        decoder: &SlimeHidDecoder,
        report: &[u8],
        now: MonoTime,
        recent_tap_write: Option<(Option<TapOwner>, MonoTime)>,
    ) {
        let now = now.as_duration();
        if now >= self.ota_until {
            self.ota_owner = None;
        }
        let mut complete = false;
        for packet in report.as_chunks::<16>().0 {
            // OTA ready, receiving, verified or activating may belong to an IPC
            // client or an out-of-process tool.
            if packet[0] == 0xF4 && matches!(packet[2], 1..=3 | 5) {
                if now >= self.ota_until {
                    self.ota_owner = recent_tap_write.and_then(|(owner, write_at)| {
                        let elapsed = now.checked_sub(write_at.as_duration())?;
                        (elapsed <= OTA_ATTRIBUTION_WINDOW)
                            .then_some(owner)
                            .flatten()
                    });
                }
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
        if let Some(request) = self
            .deferred
            .take()
            .or_else(|| self.requests.try_recv().ok())
        {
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

#[cfg(test)]
mod tests {
    use std::io;
    use std::num::NonZeroU64;

    use dangofbt_domain::SessionId;
    use dangofbt_protocol::hid::HID_REPORT_SIZE;

    use super::*;
    use crate::hid_receiver::tap::HidTap;

    struct DummyDevice {
        writes: Vec<Vec<u8>>,
    }

    impl DummyDevice {
        fn new() -> Self {
            Self { writes: Vec::new() }
        }
    }

    impl HidDeviceTransport for DummyDevice {
        fn read_report(&mut self, _: &mut [u8; HID_REPORT_SIZE], _: Duration) -> io::Result<usize> {
            Ok(0)
        }

        fn write_report(&mut self, buf: &[u8]) -> io::Result<usize> {
            self.writes.push(buf.to_vec());
            Ok(buf.len())
        }

        fn serial_number(&self) -> Option<&str> {
            Some("recv")
        }
    }

    fn at_ms(ms: u64) -> MonoTime {
        MonoTime::from_elapsed(Duration::from_millis(ms))
    }

    fn ota_report(status: u8) -> [u8; 16] {
        let mut packet = [0u8; 16];
        packet[0] = 0xF4;
        packet[2] = status;
        packet
    }

    #[test]
    fn ota_quiet_period_allows_initiating_tap_owner_and_clears_after_expiry() {
        let routes = FirmwareRoutes::default();
        let mut client = routes.register("recv").unwrap();
        let mut device = DummyDevice::new();
        let decoder = SlimeHidDecoder::new(SessionId(NonZeroU64::MIN));
        let tap = HidTap::default();
        let owner_a = tap.alloc_owner();

        assert_eq!(client.write_gate(at_ms(1_000)), WriteGate::AllowAll);

        // 0xF4 arriving within OTA_ATTRIBUTION_WINDOW attributes OTA to owner_a.
        client.poll(
            &mut device,
            &decoder,
            &ota_report(1),
            at_ms(1_050),
            Some((Some(owner_a), at_ms(1_000))),
        );
        assert_eq!(
            client.write_gate(at_ms(1_050)),
            WriteGate::AllowOwner(owner_a)
        );

        // Subsequent 0xF4 packets keep owner_a even if the previous write was >5s ago.
        client.poll(
            &mut device,
            &decoder,
            &ota_report(2),
            at_ms(10_000),
            Some((Some(owner_a), at_ms(1_000))),
        );
        assert_eq!(
            client.write_gate(at_ms(24_999)),
            WriteGate::AllowOwner(owner_a)
        );

        // Once the 15s quiet period ends, ownership clears and all writers resume.
        assert_eq!(client.write_gate(at_ms(25_000)), WriteGate::AllowAll);
        client.poll(&mut device, &decoder, &[], at_ms(25_000), None);

        // A later unowned 0xF4 (out-of-process tool) defers all external writes.
        client.poll(
            &mut device,
            &decoder,
            &ota_report(1),
            at_ms(30_000),
            Some((Some(owner_a), at_ms(20_000))),
        );
        assert_eq!(client.write_gate(at_ms(30_000)), WriteGate::DeferAll);

        // An anonymous tap write (owner = None) also defers all external writes.
        client.poll(
            &mut device,
            &decoder,
            &ota_report(1),
            at_ms(50_000),
            Some((None, at_ms(49_900))),
        );
        assert_eq!(client.write_gate(at_ms(50_000)), WriteGate::DeferAll);
    }

    #[test]
    fn active_firmware_query_defers_external_writes_until_finished() {
        let routes = FirmwareRoutes::default();
        let mut client = routes.register("recv").unwrap();
        let mut device = DummyDevice::new();
        let decoder = SlimeHidDecoder::new(SessionId(NonZeroU64::MIN));

        let _rx = routes.query("recv", None).unwrap();
        client.poll(&mut device, &decoder, &[], at_ms(1_000), None);
        assert_eq!(device.writes.len(), 1);
        assert_eq!(client.write_gate(at_ms(1_000)), WriteGate::DeferAll);

        // Timeout clears the active query and reopens external writes.
        client.poll(&mut device, &decoder, &[], at_ms(15_000), None);
        assert_eq!(client.write_gate(at_ms(15_000)), WriteGate::AllowAll);
    }
}
