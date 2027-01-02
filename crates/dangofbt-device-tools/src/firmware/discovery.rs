use std::sync::Arc;
#[cfg(feature = "slimenrf")]
use std::{
    collections::HashMap,
    time::{Duration, Instant},
};

#[cfg(feature = "slimenrf")]
use super::esb_ota::{EsbTarget, Radio, Tracker};

use super::{
    DeviceActionError, Esp, FirmwareCandidateSnapshot, FirmwareMethod, FirmwareTarget,
    FirmwareUpdateKind, FrozenTrackerTarget, UnifiedFirmwareHub,
};
use crate::FirmwareTargetMethod;
#[cfg(feature = "slimenrf")]
use dangofbt_domain::{ActiveStatus, HardwareTrackerId, TrackerIdentity, TrackerStatus};
#[cfg(any(feature = "uf2", feature = "opendfu"))]
use dangofbt_host_core::BootloaderDeviceKind;
#[cfg(feature = "slimenrf")]
use dangofbt_host_core::{FirmwareJobState, ProtocolFamily};
use dangofbt_state::OverviewSnapshot;
#[cfg(feature = "slimenrf")]
use dangofbt_state::TrackerSummary;
#[cfg(feature = "slimenrf")]
use dangofbt_transport_slimenrf::ReceiverControlSnapshot;

#[cfg(feature = "slimenrf")]
const QUERY_CACHE_TTL: Duration = Duration::from_secs(30);

#[cfg(feature = "slimenrf")]
#[derive(Debug)]
pub(super) struct CachedInfo {
    pub(super) target: EsbTarget,
    pub(super) queried_at: Instant,
    pub(super) stale: bool,
}

#[cfg(feature = "slimenrf")]
pub(super) type EsbInfoCache = HashMap<(String, Tracker), CachedInfo>;

#[cfg(feature = "slimenrf")]
struct ReceiverProbe<'a> {
    receiver: &'a ReceiverControlSnapshot,
    pending_activation: Option<u64>,
    missing: Vec<Tracker>,
    devices: Vec<EsbTarget>,
    error: Option<DeviceActionError>,
}

#[cfg(feature = "slimenrf")]
impl ReceiverProbe<'_> {
    fn run(&mut self, hub: &UnifiedFirmwareHub, routes: &dyn Radio) {
        let results = match routes.inspect_many(&self.receiver.serial, &self.missing) {
            Ok(results) => results,
            Err(err) => {
                self.error = Some(err);
                return;
            }
        };
        let had_cached = !self.devices.is_empty();
        for (tracker, result) in results {
            let device = match result {
                Ok(device) => device,
                Err(err) => {
                    self.error = Some(err);
                    continue;
                }
            };
            // Only a reply requested after the activation worker joined can confirm a reboot.
            if tracker.is_none()
                && let Some(id) = self.pending_activation
            {
                let queue = hub.queue.lock().expect("firmware queue poisoned");
                if !queue.reconcile(id, &device) {
                    continue;
                }
                hub.cache_reply(device.clone());
            } else {
                hub.cache_reply(device.clone());
            }
            self.devices.push(device);
        }
        if had_cached {
            self.devices.sort_unstable_by_key(|device| device.tracker);
        }
    }
}

#[cfg(feature = "slimenrf")]
pub(super) fn probe_targets<'a>(
    receiver: &'a ReceiverControlSnapshot,
    trackers: Option<&'a [TrackerSummary]>,
) -> impl Iterator<Item = Tracker> + 'a {
    let paired = receiver.paired_trackers.iter().filter_map(move |pair| {
        let online = trackers.is_none_or(|rows| {
            rows.iter().any(|row| {
                row.status == TrackerStatus::Active(ActiveStatus::Ok)
                    && row.identity
                        == TrackerIdentity::Persistent(HardwareTrackerId::HidRadio {
                            wireless_addr: pair.rf_addr,
                        })
                    && row
                        .dongle_id
                        .as_ref()
                        .is_some_and(|id| id.0.as_ref() == receiver.serial.as_ref())
                    && row
                        .hardware
                        .as_ref()
                        .and_then(|hw| hw.pairing_id)
                        .is_none_or(|slot| slot == pair.slot)
            })
        });
        online.then_some(Some((pair.slot, pair.rf_addr)))
    });
    std::iter::once(None).chain(paired)
}

#[derive(Clone, Debug)]
pub(super) enum Endpoint {
    Esp,
    #[cfg(feature = "slimenrf")]
    Esb(super::esb_ota::EsbTarget),
    #[cfg(feature = "uf2")]
    Uf2(super::uf2::Uf2Volume),
    #[cfg(feature = "opendfu")]
    OpenDfu(super::opendfu::OpenDfuPort),
}

#[derive(Debug, Default)]
pub(super) struct Inventory(Vec<(FirmwareCandidateSnapshot, Endpoint)>);

impl Inventory {
    pub(super) fn endpoint(
        &self,
        candidate: &FirmwareCandidateSnapshot,
    ) -> Result<Endpoint, DeviceActionError> {
        let mut found = self.0.iter().filter(|(snapshot, _)| snapshot == candidate);
        let (_, endpoint) = found.next().ok_or(DeviceActionError::TargetChanged)?;
        if found.next().is_some() {
            return Err(super::invalid("ambiguous firmware destination"));
        }
        Ok(endpoint.clone())
    }

    fn esp(&mut self, esp: &Esp) -> Option<Arc<OverviewSnapshot>> {
        let core = esp.core.upgrade()?;
        let overview = core.overview_snapshot();
        for device in esp
            .manager
            .discover_targets(&overview, &core.udp_peer_addrs())
        {
            if let FirmwareTargetMethod::Ota { host, .. } = device.method
                && device.ota_eligible
            {
                self.0.push((
                    FirmwareCandidateSnapshot {
                        target: FirmwareTarget::Tracker(FrozenTrackerTarget::WifiUdp {
                            device_id: device.id,
                            host,
                        }),
                        method: FirmwareMethod::EspArduinoOta,
                        kind: FirmwareUpdateKind::Application,
                        board_id: device.board_id,
                        current_version: device.current_version,
                        firmware_date: None,
                        build_time: None,
                        firmware_size: None,
                        bootloader_type: None,
                        bootloader_version: None,
                    },
                    Endpoint::Esp,
                ));
            }
        }
        Some(overview)
    }

    #[cfg(feature = "slimenrf")]
    pub(super) fn radio(
        &mut self,
        catalog: &super::BoardCatalog,
        device: super::esb_ota::EsbTarget,
        family: ProtocolFamily,
    ) {
        let target = if let Some((slot, rf_addr)) = device.tracker {
            let id = HardwareTrackerId::HidRadio {
                wireless_addr: rf_addr,
            };
            FirmwareTarget::Tracker(FrozenTrackerTarget::Wireless {
                receiver_serial: device.serial.as_str().into(),
                slot,
                rf_addr,
                persistent_id: id.to_string().into(),
            })
        } else {
            FirmwareTarget::Receiver {
                family,
                serial: device.serial.as_str().into(),
            }
        };
        for kind in [
            FirmwareUpdateKind::Application,
            FirmwareUpdateKind::Bootloader,
        ] {
            if !device.supports(catalog, kind) {
                continue;
            }
            let info = &device.info;
            let bootloader_version = info
                .bootloader_version
                .map(|[a, b, c]| format!("{a}.{b}.{c}").into_boxed_str());
            let version = match kind {
                FirmwareUpdateKind::Application => Some(info.firmware_version.as_str().into()),
                FirmwareUpdateKind::Bootloader => bootloader_version.clone(),
            };
            self.0.push((
                FirmwareCandidateSnapshot {
                    target: target.clone(),
                    method: FirmwareMethod::EsbOta,
                    kind,
                    board_id: Some(info.board_target.as_str().into()),
                    current_version: version,
                    firmware_date: Some(info.firmware_date.as_str().into()),
                    build_time: Some(info.build_time.as_str().into()),
                    firmware_size: Some(info.firmware_size),
                    bootloader_type: match info.bootloader_type {
                        0 => None,
                        1 => Some("UF2".into()),
                        2 => Some("nRF5 OpenDFU".into()),
                        3 => Some("MCUboot".into()),
                        code => Some(format!("#{code}").into()),
                    },
                    bootloader_version,
                },
                Endpoint::Esb(device.clone()),
            ));
        }
    }

    #[cfg(feature = "uf2")]
    fn volumes(&mut self, catalog: &super::BoardCatalog) -> Result<(), DeviceActionError> {
        for volume in super::uf2::discover()? {
            let Some(first) = catalog.by_board_id(volume.board_id()).next() else {
                continue;
            };
            let bootloader = first.bootloader_board.is_some();
            let application = catalog.uf2_applications(volume.board_id()).next().is_some();
            for (kind, supported) in [
                (FirmwareUpdateKind::Application, application),
                (FirmwareUpdateKind::Bootloader, bootloader),
            ] {
                if !supported {
                    continue;
                }
                for method in [FirmwareMethod::Uf2Single, FirmwareMethod::Uf2Batch] {
                    self.0.push((
                        FirmwareCandidateSnapshot {
                            target: FirmwareTarget::BootloaderVolume {
                                kind: BootloaderDeviceKind::Uf2,
                                volume_identity: volume.identity().into(),
                            },
                            method,
                            kind,
                            board_id: Some(volume.board_id().into()),
                            current_version: None,
                            firmware_date: None,
                            build_time: None,
                            firmware_size: None,
                            bootloader_type: None,
                            bootloader_version: None,
                        },
                        Endpoint::Uf2(volume.clone()),
                    ));
                }
            }
        }
        Ok(())
    }

    #[cfg(feature = "opendfu")]
    pub(super) fn ports(
        &mut self,
        catalog: &super::BoardCatalog,
        ports: &[super::opendfu::OpenDfuPort],
    ) {
        for port in ports {
            for target in &catalog.opendfu_targets {
                self.0.push((
                    FirmwareCandidateSnapshot {
                        target: FirmwareTarget::BootloaderVolume {
                            kind: BootloaderDeviceKind::OpenDfu,
                            volume_identity: port.identity().into(),
                        },
                        method: FirmwareMethod::OpenDfu,
                        kind: FirmwareUpdateKind::Application,
                        board_id: Some(target.name.as_str().into()),
                        current_version: None,
                        firmware_date: None,
                        build_time: None,
                        firmware_size: None,
                        bootloader_type: None,
                        bootloader_version: None,
                    },
                    Endpoint::OpenDfu(port.clone()),
                ));
            }
        }
    }

    pub(super) fn snapshots(&self) -> Vec<FirmwareCandidateSnapshot> {
        self.0
            .iter()
            .map(|(candidate, _)| candidate.clone())
            .collect()
    }
}

impl UnifiedFirmwareHub {
    /// Refreshes one receiver and its trackers, or every receiver for `None`.
    /// Returns the full inventory, including other receivers and transports.
    #[cfg(feature = "slimenrf")]
    pub fn refresh_discover(
        &self,
        serial: Option<&str>,
    ) -> Result<Vec<FirmwareCandidateSnapshot>, DeviceActionError> {
        {
            let queue = self.queue.lock().expect("firmware queue poisoned");
            let mut cache = self.esb_cache.lock().expect("ESB info cache poisoned");
            cache.retain(|(id, _), entry| {
                let targeted = serial.is_none_or(|target| id == target);
                if !targeted {
                    return true;
                }
                if queue.receiver_active(id) {
                    entry.stale = true;
                    return true;
                }
                false
            });
        }
        self.discover()
    }

    #[cfg(feature = "slimenrf")]
    fn cache_reply(&self, target: EsbTarget) {
        self.esb_cache
            .lock()
            .expect("ESB info cache poisoned")
            .insert(
                (target.serial.clone(), target.tracker),
                CachedInfo {
                    target,
                    queried_at: Instant::now(),
                    stale: false,
                },
            );
    }

    #[cfg(feature = "slimenrf")]
    fn plan_probes<'a>(
        &self,
        receivers: &'a [ReceiverControlSnapshot],
        trackers: Option<&[TrackerSummary]>,
    ) -> Vec<ReceiverProbe<'a>> {
        let queue = self.queue.lock().expect("firmware queue poisoned");
        let mut cache = self.esb_cache.lock().expect("ESB info cache poisoned");
        cache.retain(|(serial, tracker), _| {
            queue.receiver_active(serial)
                || receivers.iter().any(|receiver| {
                    receiver.serial.as_ref() == serial
                        && tracker.is_none_or(|(slot, addr)| {
                            receiver
                                .paired_trackers
                                .iter()
                                .any(|pair| pair.slot == slot && pair.rf_addr == addr)
                        })
                })
        });
        let now = Instant::now();
        let mut probes = Vec::with_capacity(receivers.len());
        for receiver in receivers {
            if receiver.protocol_version != Some(2)
                || receiver.input_only
                || !receiver.is_slimenrf_receiver()
            {
                continue;
            }
            let active = queue.receiver_active(&receiver.serial);
            let mut probe = ReceiverProbe {
                receiver,
                pending_activation: queue.pending_activation(&receiver.serial),
                missing: Vec::new(),
                devices: Vec::with_capacity(1 + receiver.paired_trackers.len()),
                error: None,
            };
            let mut key = (receiver.serial.to_string(), None);
            for tracker in probe_targets(receiver, trackers) {
                key.1 = tracker;
                if let Some(entry) = cache.get(&key) {
                    if active
                        || (!entry.stale
                            && now.saturating_duration_since(entry.queried_at) < QUERY_CACHE_TTL)
                    {
                        probe.devices.push(entry.target.clone());
                        continue;
                    }
                    cache.remove(&key);
                }
                if !active {
                    probe.missing.push(tracker);
                }
            }
            probes.push(probe);
        }
        probes
    }

    #[cfg(feature = "slimenrf")]
    pub(super) fn discover_radios(
        &self,
        routes: &dyn Radio,
        trackers: Option<&[TrackerSummary]>,
        inventory: &mut Inventory,
    ) -> Option<DeviceActionError> {
        let catalog = match self.load_catalog() {
            Ok(catalog) => catalog,
            Err(err) => return Some(err),
        };
        let receivers = routes.snapshots();
        let mut probes = self.plan_probes(&receivers, trackers);
        let mut pending = probes.iter_mut().filter(|probe| !probe.missing.is_empty());
        if let Some(first) = pending.next() {
            std::thread::scope(|scope| {
                for probe in pending {
                    scope.spawn(|| probe.run(self, routes));
                }
                first.run(self, routes);
            });
        }
        let mut error = None;
        for probe in probes {
            let family = if probe.receiver.binary_cmd_supported == Some(true) {
                ProtocolFamily::SlimeNrfCustom
            } else {
                ProtocolFamily::SlimeNrfLegacy
            };
            for device in probe.devices {
                inventory.radio(catalog, device, family.clone());
            }
            error = probe.error.or(error);
        }
        error
    }

    /// Probes the attached services and local USB devices. An unavailable interface
    /// does not hide candidates on other transports.
    pub fn discover(&self) -> Result<Vec<FirmwareCandidateSnapshot>, DeviceActionError> {
        #[cfg(any(feature = "uf2", feature = "opendfu"))]
        let catalog = self.load_catalog()?;
        let mut inventory = Inventory::default();
        let mut error = None;
        let overview = self.esp.as_ref().and_then(|esp| inventory.esp(esp));
        if self.esp.is_some() && overview.is_none() {
            error = Some(DeviceActionError::NotConnected);
        }
        #[cfg(feature = "uf2")]
        if let Err(err) = inventory.volumes(catalog) {
            error = Some(err);
        }
        #[cfg(feature = "opendfu")]
        match super::opendfu::discover() {
            Ok(ports) => inventory.ports(catalog, &ports),
            Err(err) => error = Some(err),
        }
        #[cfg(feature = "slimenrf")]
        if let Some(routes) = &self.receivers {
            let trackers = self.esp.as_ref().map(|_| {
                overview
                    .as_ref()
                    .map_or(&[][..], |snapshot| &snapshot.trackers[..])
            });
            error = self
                .discover_radios(routes.as_ref(), trackers, &mut inventory)
                .or(error);
        }
        let candidates = inventory.snapshots();
        *self.inventory.lock().expect("firmware inventory poisoned") = inventory;
        if candidates.is_empty()
            && let Some(error) = error
        {
            return Err(error);
        }
        Ok(candidates)
    }

    /// Re-probes an unconfirmed receiver without resending ACTIVATE or retrying a flash.
    /// An unavailable receiver retains its previous outcome.
    #[cfg(feature = "slimenrf")]
    pub fn reconcile_activation(&self, id: u64) -> Result<FirmwareJobState, DeviceActionError> {
        let serial = {
            let queue = self.queue.lock().expect("firmware queue poisoned");
            let job = queue.job(id)?;
            let FirmwareTarget::Receiver { serial, .. } = &job.candidate.target else {
                return Err(DeviceActionError::Unsupported);
            };
            if queue.pending_activation(serial) != Some(id) {
                return Ok(job.state());
            }
            serial.clone()
        };
        let routes = self
            .receivers
            .as_deref()
            .ok_or(DeviceActionError::NotConnected)?;
        let observation = routes.inspect_receiver(&serial);
        let queue = self.queue.lock().expect("firmware queue poisoned");
        match observation {
            Ok(device) => {
                if queue.reconcile(id, &device) {
                    self.cache_reply(device);
                }
            }
            Err(DeviceActionError::NotConnected | DeviceActionError::TimedOut) => (),
            Err(err) => return Err(err),
        }
        Ok(queue.job(id)?.state())
    }
}
