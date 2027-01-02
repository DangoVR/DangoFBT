//! Device-bound firmware staging and dispatch. Discovery never downloads an image.

pub mod board_catalog;
mod discovery;
#[cfg(feature = "slimenrf")]
pub mod esb_ota;
#[cfg(feature = "opendfu")]
pub mod opendfu;
mod queue;
#[cfg(feature = "remote-firmware")]
pub mod remote_sources;
#[cfg(all(test, feature = "slimenrf"))]
mod tests;
#[cfg(feature = "uf2")]
pub mod uf2;

use std::sync::{Arc, LazyLock, Mutex};

use dangofbt_host_core::{
    CoreHandle, DeviceActionError, DeviceOperationCoordinator, FirmwareCandidateSnapshot,
    FirmwareJobState, FirmwareMethod, FirmwareTarget, FirmwareUpdateKind, FirmwareUpdateProvider,
    FrozenTrackerTarget, WeakCoreHandle,
};
#[cfg(feature = "slimenrf")]
use dangofbt_transport_slimenrf::ReceiverControlRoutes;

use crate::{FirmwareManager, FirmwareOtaTarget};
use board_catalog::BoardCatalog;
use discovery::{Endpoint, Inventory};
use queue::{Queue, Transfer};

static BOARD_CATALOG: LazyLock<Result<BoardCatalog, DeviceActionError>> =
    LazyLock::new(BoardCatalog::load);

fn invalid(reason: impl Into<Box<str>>) -> DeviceActionError {
    DeviceActionError::InvalidArgument {
        reason: reason.into(),
    }
}

fn transport(reason: impl std::fmt::Display) -> DeviceActionError {
    DeviceActionError::Transport {
        reason: reason.to_string().into(),
    }
}

#[cfg(any(feature = "slimenrf", feature = "uf2", feature = "opendfu"))]
fn progress(written: usize, total: usize) -> FirmwareJobState {
    FirmwareJobState::Transferring {
        percent: written
            .saturating_mul(100)
            .checked_div(total)
            .map(|p| p.min(100) as u8),
        bytes_written: written as u64,
        total_bytes: Some(total as u64),
    }
}

#[derive(Debug, Clone)]
struct Esp {
    manager: Arc<FirmwareManager>,
    core: WeakCoreHandle,
}

/// A job keeps its original target and method even if the device re-enumerates.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnifiedFirmwareJob {
    pub id: u64,
    pub candidate: FirmwareCandidateSnapshot,
    pub state: FirmwareJobState,
}

/// One firmware queue per host. Attach the live host services before discovery.
#[derive(Debug)]
pub struct UnifiedFirmwareHub {
    esp: Option<Esp>,
    #[cfg(feature = "slimenrf")]
    receivers: Option<Arc<dyn esb_ota::Radio>>,
    #[cfg(feature = "slimenrf")]
    esb_cache: Arc<Mutex<discovery::EsbInfoCache>>,
    inventory: Mutex<Inventory>,
    queue: Mutex<Queue>,
}

impl UnifiedFirmwareHub {
    /// Creates the firmware hub without eagerly parsing the board catalog YAML on startup.
    pub fn new() -> Result<Self, DeviceActionError> {
        Ok(Self {
            esp: None,
            #[cfg(feature = "slimenrf")]
            receivers: None,
            #[cfg(feature = "slimenrf")]
            esb_cache: Arc::default(),
            inventory: Mutex::default(),
            queue: Mutex::default(),
        })
    }

    /// Shares the existing ArduinoOTA manager, including its independent active jobs.
    #[must_use]
    pub fn with_esp(mut self, manager: Arc<FirmwareManager>, core: &CoreHandle) -> Self {
        self.esp = Some(Esp {
            manager,
            core: core.weak_handle(),
        });
        self
    }

    /// Uses the receiver loop's existing HID handles, not a second connection.
    #[cfg(feature = "slimenrf")]
    #[must_use]
    pub fn with_receivers(mut self, routes: Arc<ReceiverControlRoutes>) -> Self {
        self.receivers = Some(routes);
        self
    }

    /// Reads the latest discovery replies without opening another receiver session.
    #[cfg(feature = "slimenrf")]
    #[must_use]
    pub fn cached_firmware_lookup(&self) -> crate::device_mgmt::FirmwareLookup {
        let cache = Arc::clone(&self.esb_cache);
        Arc::new(move |serial, tracker| {
            cache
                .lock()
                .expect("ESB info cache poisoned")
                .get(&(serial.to_string(), tracker))
                .map(|entry| entry.target.info.clone())
        })
    }

    pub(super) fn load_catalog(&self) -> Result<&'static BoardCatalog, DeviceActionError> {
        BOARD_CATALOG.as_ref().map_err(Clone::clone)
    }

    #[must_use]
    pub fn catalog(&self) -> &BoardCatalog {
        self.load_catalog()
            .expect("bundled firmware board catalog must parse")
    }

    /// Validates a selected image for one previously discovered endpoint. The returned
    /// reference is bound to that exact candidate and consumed when its job is queued.
    pub fn stage_image(
        &self,
        candidate: &FirmwareCandidateSnapshot,
        name: &str,
        bytes: Vec<u8>,
    ) -> Result<String, DeviceActionError> {
        if bytes.is_empty() || bytes.len() > queue::MAX_BYTES {
            return Err(invalid(
                "empty firmware or file exceeds the 32 MiB staging budget",
            ));
        }
        let endpoint = self
            .inventory
            .lock()
            .expect("firmware inventory poisoned")
            .endpoint(candidate)?;
        let size = bytes.len();
        let name = name.rsplit(['/', '\\']).next().unwrap_or_default();
        let transfer = match endpoint {
            Endpoint::Esp => {
                let Some(esp) = &self.esp else {
                    return Err(DeviceActionError::NotConnected);
                };
                let FirmwareTarget::Tracker(FrozenTrackerTarget::WifiUdp { device_id, host }) =
                    &candidate.target
                else {
                    return Err(DeviceActionError::TargetChanged);
                };
                if !name.to_ascii_lowercase().ends_with(".bin")
                    || !(8..=16 * 1024 * 1024).contains(&size)
                    || bytes[0] != 0xe9
                    || !(1..=16).contains(&bytes[1])
                {
                    return Err(invalid(
                        "expected an ESP application .bin image (up to 16 MiB)",
                    ));
                }
                Transfer::Esp {
                    esp: esp.clone(),
                    target: FirmwareOtaTarget {
                        id: device_id.clone(),
                        label: device_id.clone(),
                        host: host.clone(),
                        port: crate::OTA_PORT,
                        board_id: candidate.board_id.clone(),
                    },
                    name: name.into(),
                    bytes,
                }
            }
            #[cfg(feature = "slimenrf")]
            Endpoint::Esb(target) => Transfer::Esb(esb_ota::prepare(
                self.load_catalog()?,
                target,
                candidate.kind,
                name,
                &bytes,
            )?),
            #[cfg(feature = "uf2")]
            Endpoint::Uf2(volume) => {
                if !name.to_ascii_lowercase().ends_with(".uf2") {
                    return Err(invalid("select a UF2 image for this volume"));
                }
                if candidate.kind == FirmwareUpdateKind::Application {
                    self.check_uf2_name(volume.board_id(), name, candidate.method)?;
                }
                let image =
                    uf2::prepare(self.load_catalog()?, &volume, candidate.kind, bytes.into())?;
                Transfer::Uf2 { volume, image }
            }
            #[cfg(feature = "opendfu")]
            Endpoint::OpenDfu(port) => {
                let catalog = self.load_catalog()?;
                let target = catalog
                    .opendfu_targets
                    .iter()
                    .find(|target| Some(target.name.as_str()) == candidate.board_id.as_deref())
                    .ok_or(DeviceActionError::Unsupported)?;
                if (board_catalog::dangofbt_filename(name) && !target.matches_filename(name))
                    || catalog.targets().any(|board| board.matches_filename(name))
                {
                    return Err(invalid(
                        "the selected file belongs to another board, not Holyiot",
                    ));
                }
                Transfer::OpenDfu {
                    port,
                    images: opendfu::prepare(target, name, &bytes)?,
                }
            }
        };
        self.queue
            .lock()
            .expect("firmware queue poisoned")
            .stage(candidate.clone(), transfer, size)
    }

    #[cfg(feature = "uf2")]
    fn check_uf2_name(
        &self,
        board_id: &str,
        name: &str,
        method: FirmwareMethod,
    ) -> Result<(), DeviceActionError> {
        let catalog = self.load_catalog()?;
        if catalog
            .uf2_applications(board_id)
            .any(|board| board.matches_filename(name))
        {
            return Ok(());
        }
        if method == FirmwareMethod::Uf2Batch
            || board_catalog::dangofbt_filename(name)
            || catalog.targets().any(|board| board.matches_filename(name))
        {
            return Err(invalid(format!(
                "{name} does not match UF2 Board-ID {board_id}"
            )));
        }
        Ok(())
    }

    /// Releases staged bytes without submitting them to a device.
    pub fn discard_image(&self, image_ref: &str) -> bool {
        self.queue
            .lock()
            .expect("firmware queue poisoned")
            .discard(image_ref)
    }

    /// Enqueues one transfer or a group of ESB applications. IDs follow selection order.
    /// Cancelling any member of a shared radio transfer cancels the group.
    pub fn enqueue(
        &self,
        coordinator: &DeviceOperationCoordinator,
        selections: &[(&FirmwareCandidateSnapshot, &str)],
    ) -> Result<Vec<u64>, DeviceActionError> {
        self.queue.lock().expect("firmware queue poisoned").enqueue(
            coordinator,
            selections,
            #[cfg(feature = "slimenrf")]
            self.receivers.clone(),
            #[cfg(feature = "slimenrf")]
            Arc::clone(&self.esb_cache),
        )
    }

    /// Queued jobs and continuous batches also block an application update.
    #[must_use]
    pub fn has_active_jobs(&self) -> bool {
        self.queue.lock().expect("firmware queue poisoned").active()
            || self
                .esp
                .as_ref()
                .is_some_and(|esp| esp.manager.jobs().iter().any(|job| job.stage.is_active()))
    }

    #[must_use]
    pub fn jobs(&self) -> Vec<UnifiedFirmwareJob> {
        self.queue
            .lock()
            .expect("firmware queue poisoned")
            .snapshots()
    }

    /// Stop admissions, cancel cancellable work and join the worker without holding its queue lock.
    pub fn shutdown(&self) {
        let worker = self.queue.lock().expect("firmware queue poisoned").close();
        if let Some(worker) = worker {
            worker.join().expect("firmware queue worker panicked");
        }
    }
}

impl Drop for UnifiedFirmwareHub {
    fn drop(&mut self) {
        self.shutdown();
    }
}

impl FirmwareUpdateProvider for UnifiedFirmwareHub {
    fn firmware_candidates(&self) -> Result<Vec<FirmwareCandidateSnapshot>, DeviceActionError> {
        self.discover()
    }

    fn start_firmware_update(
        &self,
        coordinator: &DeviceOperationCoordinator,
        candidate: &FirmwareCandidateSnapshot,
        image_ref: &str,
    ) -> Result<u64, DeviceActionError> {
        Ok(self.enqueue(coordinator, &[(candidate, image_ref)])?[0])
    }

    fn firmware_job(&self, job_id: u64) -> Result<FirmwareJobState, DeviceActionError> {
        Ok(self
            .queue
            .lock()
            .expect("firmware queue poisoned")
            .job(job_id)?
            .state())
    }

    fn cancel_firmware_update(&self, job_id: u64) -> Result<(), DeviceActionError> {
        self.queue
            .lock()
            .expect("firmware queue poisoned")
            .job(job_id)?
            .cancel()
    }
}
