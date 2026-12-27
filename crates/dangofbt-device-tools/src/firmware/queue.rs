use std::{
    collections::{HashMap, VecDeque},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    thread::{self, JoinHandle},
    time::Duration,
};

use dangofbt_host_core::{DeviceLeaseGuard, DeviceOperation, ManagedDeviceId};

#[cfg(feature = "uf2")]
use super::uf2;
use super::{
    DeviceActionError, DeviceOperationCoordinator, Esp, FirmwareCandidateSnapshot,
    FirmwareJobState as State, FirmwareMethod, FirmwareOtaTarget, FirmwareTarget,
    FirmwareUpdateKind, UnifiedFirmwareJob, invalid, transport,
};
#[cfg(feature = "slimenrf")]
use super::{FrozenTrackerTarget, discovery::EsbInfoCache, esb_ota};
use crate::{FirmwareTargetMethod, FirmwareTransferStage};

pub(super) const MAX_BYTES: usize = 32 * 1024 * 1024;
const MAX_IMAGES: usize = 32;
const MAX_HISTORY: usize = 64;

#[cfg(test)]
mod tests;

#[derive(Debug)]
pub(super) enum Transfer {
    Esp {
        esp: Esp,
        target: FirmwareOtaTarget,
        name: Box<str>,
        bytes: Vec<u8>,
    },
    #[cfg(feature = "slimenrf")]
    Esb(esb_ota::EsbUpdate),
    #[cfg(feature = "uf2")]
    Uf2 {
        volume: uf2::Uf2Volume,
        image: uf2::Uf2Image,
    },
    #[cfg(feature = "opendfu")]
    OpenDfu {
        port: super::opendfu::OpenDfuPort,
        images: Vec<dangofbt_firmware_image::secure_dfu::Image>,
    },
}

#[derive(Debug)]
struct Staged {
    candidate: FirmwareCandidateSnapshot,
    transfer: Transfer,
    size: usize,
}

#[derive(Debug, Default, PartialEq, Eq)]
enum Phase {
    #[default]
    Queued,
    Running,
    EspDispatched,
    Joined,
}

#[derive(Debug)]
struct Control {
    phase: Mutex<Phase>,
    cancel: AtomicBool,
    #[cfg(feature = "slimenrf")]
    esb_cache: Arc<Mutex<EsbInfoCache>>,
}

#[derive(Debug)]
pub(super) struct Job {
    id: u64,
    pub(super) candidate: FirmwareCandidateSnapshot,
    size: usize,
    state: Mutex<State>,
    control: Arc<Control>,
    #[cfg(feature = "slimenrf")]
    receipt: Option<esb_ota::ActivationReceipt>,
}

impl Job {
    fn active(&self) -> bool {
        *self
            .control
            .phase
            .lock()
            .expect("firmware control poisoned")
            != Phase::Joined
    }

    pub(super) fn state(&self) -> State {
        self.state.lock().expect("firmware job poisoned").clone()
    }

    #[cfg(feature = "slimenrf")]
    fn radio_target(&self) -> Option<(&str, esb_ota::Tracker)> {
        match &self.candidate.target {
            FirmwareTarget::Receiver { serial, .. } => Some((serial, None)),
            FirmwareTarget::Tracker(FrozenTrackerTarget::Wireless {
                receiver_serial,
                slot,
                rf_addr,
                ..
            }) => Some((receiver_serial, Some((*slot, *rf_addr)))),
            _ => None,
        }
    }

    fn report(&self, state: State) {
        #[cfg(feature = "slimenrf")]
        if matches!(state, State::Complete | State::ActivationUnconfirmed)
            && let Some((serial, tracker)) = self.radio_target()
        {
            self.control
                .esb_cache
                .lock()
                .expect("ESB info cache poisoned")
                .remove(&(serial.to_owned(), tracker));
        }
        *self.state.lock().expect("firmware job poisoned") = state;
    }

    pub(super) fn cancel(&self) -> Result<(), DeviceActionError> {
        let phase = self
            .control
            .phase
            .lock()
            .expect("firmware control poisoned");
        match *phase {
            // The shared ArduinoOTA manager cannot interrupt one accepted upload.
            Phase::EspDispatched => return Err(DeviceActionError::Unsupported),
            Phase::Joined => return Ok(()),
            Phase::Queued | Phase::Running => self.control.cancel.store(true, Ordering::Release),
        }
        Ok(())
    }
}

#[derive(Debug, Default)]
pub(super) struct Queue {
    next: u64,
    staged: HashMap<String, Staged>,
    jobs: VecDeque<Arc<Job>>,
    worker: Option<(mpsc::Sender<Batch>, JoinHandle<()>)>,
    closed: bool,
}

impl Queue {
    pub(super) fn stage(
        &mut self,
        candidate: FirmwareCandidateSnapshot,
        transfer: Transfer,
        input_size: usize,
    ) -> Result<String, DeviceActionError> {
        if self.closed {
            return Err(DeviceActionError::NotConnected);
        }
        let size = match &transfer {
            #[cfg(feature = "slimenrf")]
            Transfer::Esb(update) => input_size.max(update.image_len()),
            #[cfg(feature = "opendfu")]
            Transfer::OpenDfu { images, .. } => input_size.max(
                images
                    .iter()
                    .map(|i| i.init().len() + i.firmware().len())
                    .sum(),
            ),
            _ => input_size,
        };
        let mut count = self.staged.len();
        let mut retained = self.staged.values().map(|entry| entry.size).sum::<usize>();
        for job in self.jobs.iter().filter(|job| job.active()) {
            retained += job.size;
            count += 1;
        }
        if count >= MAX_IMAGES || retained + size > MAX_BYTES {
            return Err(invalid("firmware queue holds at most 32 images and 32 MiB"));
        }
        self.next += 1;
        let key = format!("firmware-{}", self.next);
        self.staged.insert(
            key.clone(),
            Staged {
                candidate,
                transfer,
                size,
            },
        );
        Ok(key)
    }

    pub(super) fn discard(&mut self, key: &str) -> bool {
        self.staged.remove(key).is_some()
    }

    pub(super) fn active(&self) -> bool {
        self.jobs.iter().any(|job| job.active())
    }

    pub(super) fn job(&self, id: u64) -> Result<&Job, DeviceActionError> {
        self.jobs
            .iter()
            .find(|job| job.id == id)
            .map(AsRef::as_ref)
            .ok_or_else(|| invalid("unknown firmware job"))
    }

    pub(super) fn snapshots(&self) -> Vec<UnifiedFirmwareJob> {
        self.jobs
            .iter()
            .map(|job| UnifiedFirmwareJob {
                id: job.id,
                candidate: job.candidate.clone(),
                state: job.state(),
            })
            .collect()
    }

    #[cfg(feature = "slimenrf")]
    pub(super) fn receiver_active(&self, serial: &str) -> bool {
        self.jobs
            .iter()
            .any(|job| job.radio_target().is_some_and(|(id, _)| id == serial) && job.active())
    }

    #[cfg(feature = "slimenrf")]
    pub(super) fn pending_activation(&self, serial: &str) -> Option<u64> {
        let latest = self.jobs.iter().rev().find(|job| matches!(
            &job.candidate.target, FirmwareTarget::Receiver { serial: id, .. } if id.as_ref() == serial
        ))?;
        (!latest.active() && latest.state() == State::ActivationUnconfirmed).then_some(latest.id)
    }

    /// Returns whether the reply still belongs to this job and can be cached, even if it doesn't confirm activation.
    #[cfg(feature = "slimenrf")]
    pub(super) fn reconcile(&self, id: u64, fresh: &esb_ota::EsbTarget) -> bool {
        if self.pending_activation(&fresh.serial) != Some(id) {
            return false;
        }
        if let Ok(job) = self.job(id)
            && job
                .receipt
                .as_ref()
                .is_some_and(|receipt| receipt.compatible(fresh))
        {
            job.report(State::Complete);
        }
        true
    }

    pub(super) fn enqueue(
        &mut self,
        coordinator: &DeviceOperationCoordinator,
        selections: &[(&FirmwareCandidateSnapshot, &str)],
        #[cfg(feature = "slimenrf")] receivers: Option<Arc<dyn esb_ota::Radio>>,
        #[cfg(feature = "slimenrf")] esb_cache: Arc<Mutex<EsbInfoCache>>,
    ) -> Result<Vec<u64>, DeviceActionError> {
        if self.closed {
            return Err(DeviceActionError::NotConnected);
        }
        if selections.is_empty() || selections.len() > MAX_IMAGES {
            return Err(invalid("select 1 to 32 firmware destinations"));
        }
        // Reject the whole selection before consuming any image references.
        for (index, &(candidate, key)) in selections.iter().enumerate() {
            if selections.len() > 1
                && (candidate.method != FirmwareMethod::EsbOta
                    || candidate.kind != FirmwareUpdateKind::Application)
            {
                return Err(invalid("only ESB application updates can share a transfer"));
            }
            let entry = self
                .staged
                .get(key)
                .ok_or_else(|| invalid("unknown staged firmware"))?;
            if &entry.candidate != candidate {
                return Err(DeviceActionError::TargetChanged);
            }
            if selections[..index]
                .iter()
                .any(|(other, _)| other.target == candidate.target)
            {
                return Err(invalid("duplicate firmware destination"));
            }
            if self.jobs.iter().any(|job| {
                job.active()
                    && (job.candidate.target == candidate.target
                        || job.candidate.method == FirmwareMethod::Uf2Batch)
            }) {
                return Err(DeviceActionError::Busy {
                    operation: DeviceOperation::DeviceFirmwareUpdate,
                });
            }
        }
        let first = selections[0].0;
        let lease = match &first.target {
            FirmwareTarget::Tracker(target) if first.method == FirmwareMethod::EspArduinoOta => {
                Some(
                    coordinator
                        .try_acquire_tracker(target, DeviceOperation::DeviceFirmwareUpdate)?,
                )
            }
            FirmwareTarget::BootloaderVolume {
                kind,
                volume_identity,
            } if first.method != FirmwareMethod::Uf2Batch => Some(coordinator.try_acquire_device(
                ManagedDeviceId::BootloaderVolume {
                    kind: *kind,
                    volume_identity: volume_identity.clone(),
                },
                DeviceOperation::DeviceFirmwareUpdate,
            )?),
            _ => None,
        };
        if self.worker.is_none() {
            let (sender, receiver) = mpsc::channel::<Batch>();
            let handle = thread::Builder::new()
                .name("dangofbt-firmware".into())
                .spawn(move || {
                    for batch in receiver {
                        batch.run();
                    }
                })
                .map_err(transport)?;
            self.worker = Some((sender, handle));
        }
        let control = Arc::new(Control {
            phase: Mutex::default(),
            cancel: AtomicBool::new(false),
            #[cfg(feature = "slimenrf")]
            esb_cache,
        });
        let mut jobs = Vec::with_capacity(selections.len());
        let mut transfers = Vec::with_capacity(selections.len());
        for &(_, key) in selections {
            let Staged {
                candidate,
                transfer,
                size,
            } = self.staged.remove(key).expect("validated selection");
            self.next += 1;
            jobs.push(Arc::new(Job {
                id: self.next,
                candidate,
                size,
                state: Mutex::new(State::Preparing),
                control: control.clone(),
                #[cfg(feature = "slimenrf")]
                receipt: match &transfer {
                    Transfer::Esb(update) if update.target().tracker.is_none() => {
                        Some(update.receipt())
                    }
                    _ => None,
                },
            }));
            transfers.push(transfer);
        }
        let ids = jobs.iter().map(|job| job.id).collect();
        let batch = Batch {
            jobs: jobs.clone(),
            transfers,
            lease,
            #[cfg(any(feature = "slimenrf", feature = "uf2"))]
            coordinator: coordinator.clone(),
            #[cfg(feature = "slimenrf")]
            receivers,
        };
        self.worker
            .as_ref()
            .expect("worker started")
            .0
            .send(batch)
            .map_err(|_| transport("firmware worker stopped"))?;
        self.jobs.extend(jobs);
        while self.jobs.len() > MAX_HISTORY {
            self.jobs.pop_front();
        }
        Ok(ids)
    }

    pub(super) fn close(&mut self) -> Option<JoinHandle<()>> {
        self.closed = true;
        self.staged.clear();
        for job in &self.jobs {
            let _ = job.cancel();
        }
        self.worker.take().map(|(_, worker)| worker)
    }
}

struct Batch {
    jobs: Vec<Arc<Job>>,
    transfers: Vec<Transfer>,
    lease: Option<DeviceLeaseGuard>,
    #[cfg(any(feature = "slimenrf", feature = "uf2"))]
    coordinator: DeviceOperationCoordinator,
    #[cfg(feature = "slimenrf")]
    receivers: Option<Arc<dyn esb_ota::Radio>>,
}

impl Batch {
    fn run(mut self) {
        let control = self.jobs[0].control.clone();
        *control.phase.lock().expect("firmware control poisoned") = Phase::Running;
        let result = if control.cancel.load(Ordering::Acquire) {
            Ok(())
        } else {
            self.dispatch()
        };
        self.transfers.clear();
        drop(self.lease);
        for job in &self.jobs {
            if matches!(
                job.state(),
                State::Preparing | State::Transferring { .. } | State::Activating
            ) {
                job.report(match &result {
                    Err(error) => State::Failed {
                        reason: error.to_string().into(),
                    },
                    Ok(()) => State::Cancelled,
                });
            }
        }
        *control.phase.lock().expect("firmware control poisoned") = Phase::Joined;
    }

    fn dispatch(&mut self) -> Result<(), DeviceActionError> {
        let job = &self.jobs[0];
        #[cfg(any(feature = "uf2", feature = "opendfu", feature = "slimenrf"))]
        let cancel = &job.control.cancel;
        let mut transfers = self.transfers.drain(..);
        let state = match transfers.next().expect("nonempty firmware selection") {
            Transfer::Esp {
                esp,
                target,
                name,
                bytes,
            } => run_esp(job, esp, target, name, bytes)?,
            #[cfg(feature = "uf2")]
            Transfer::Uf2 { volume, image } => {
                let mut report = |state| job.report(state);
                if job.candidate.method == FirmwareMethod::Uf2Batch {
                    uf2::Uf2BatchController::new(image).run(
                        &self.coordinator,
                        &volume,
                        cancel,
                        &mut report,
                    )?
                } else {
                    uf2::write(&volume, &image, cancel, &mut report)?
                }
            }
            #[cfg(feature = "opendfu")]
            Transfer::OpenDfu { port, images } => {
                super::opendfu::upload(&port, &images, cancel, &mut |state| job.report(state))?
            }
            #[cfg(feature = "slimenrf")]
            Transfer::Esb(first) => {
                let routes = self
                    .receivers
                    .as_deref()
                    .ok_or(DeviceActionError::NotConnected)?;
                let mut updates = Vec::with_capacity(self.jobs.len());
                updates.push(first);
                for transfer in transfers {
                    let Transfer::Esb(update) = transfer else {
                        unreachable!("validated radio group")
                    };
                    updates.push(update);
                }
                let jobs = &self.jobs;
                let coordinator = &self.coordinator;
                // Join the radio worker before allowing a new FW_INFO probe to reconcile its result.
                return thread::scope(|scope| {
                    thread::Builder::new()
                        .name("dangofbt-esb-ota".into())
                        .spawn_scoped(scope, || {
                            routes.execute(coordinator, &updates, cancel, &mut |index, state| {
                                jobs[index].report(state);
                            })
                        })
                        .map_err(transport)?
                        .join()
                        .map_err(|_| transport("ESB OTA worker stopped"))?
                });
            }
        };
        job.report(state);
        Ok(())
    }
}

fn run_esp(
    job: &Job,
    esp: Esp,
    target: FirmwareOtaTarget,
    name: Box<str>,
    bytes: Vec<u8>,
) -> Result<State, DeviceActionError> {
    let core = esp.core.upgrade().ok_or(DeviceActionError::NotConnected)?;
    let overview = core.overview_snapshot();
    let live = esp
        .manager
        .discover_targets(&overview, &core.udp_peer_addrs());
    if !live.iter().any(|device| {
        device.id == target.id && device.board_id == target.board_id && device.ota_eligible
            && device.current_version == job.candidate.current_version
            && matches!(&device.method, FirmwareTargetMethod::Ota { host, port } if host == &target.host && *port == target.port)
    }) {
        return Err(DeviceActionError::TargetChanged);
    }
    let total = bytes.len() as u64;
    let id = {
        let mut phase = job.control.phase.lock().expect("firmware control poisoned");
        if job.control.cancel.load(Ordering::Acquire) {
            return Ok(State::Cancelled);
        }
        let staged = esp
            .manager
            .stage_local_image(name.into(), bytes)
            .map_err(transport)?;
        let target_id = target.id.clone();
        let queued = esp
            .manager
            .enqueue_ota(
                vec![target],
                &staged.artifact_id,
                staged.label.into(),
                &overview,
                &core.log_buffer(),
                Arc::new(core),
            )
            .map_err(transport)?;
        *phase = Phase::EspDispatched;
        queued
            .into_iter()
            .rev()
            .find(|entry| entry.target.id == target_id)
            .ok_or(DeviceActionError::NotConnected)?
            .id
    };
    loop {
        let entry = esp
            .manager
            .jobs()
            .into_iter()
            .find(|entry| entry.id == id)
            .ok_or(DeviceActionError::NotConnected)?;
        let state = esp_progress(entry.stage, total);
        if !matches!(
            state,
            State::Preparing | State::Transferring { .. } | State::Activating
        ) {
            return Ok(state);
        }
        job.report(state);
        thread::sleep(Duration::from_millis(50));
    }
}

fn esp_progress(stage: FirmwareTransferStage, total: u64) -> State {
    match stage {
        FirmwareTransferStage::Queued | FirmwareTransferStage::Connecting => State::Preparing,
        FirmwareTransferStage::Uploading { percent } => State::Transferring {
            percent: Some(percent),
            // The manager rounds percentages down after each full 1024-byte ACK.
            bytes_written: (total * u64::from(percent))
                .div_ceil(100)
                .max(1)
                .next_multiple_of(1024)
                .min(total),
            total_bytes: Some(total),
        },
        FirmwareTransferStage::Verifying | FirmwareTransferStage::Rebooting { .. } => {
            State::Activating
        }
        FirmwareTransferStage::Complete => State::Complete,
        FirmwareTransferStage::Failed { error, .. } => State::Failed { reason: error },
    }
}
