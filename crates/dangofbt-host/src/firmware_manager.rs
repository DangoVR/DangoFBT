//! Local firmware image staging, target discovery, and background ArduinoOTA upload queue.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::net::{IpAddr, SocketAddr};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use dangofbt_domain::{HardwareTrackerId, TrackerIdentity};
use dangofbt_state::OverviewSnapshot;

use crate::esp_ota::{self, OTA_PORT};
use crate::server_logs::{LogLevel, ServerLogBuffer};

const MAX_FIRMWARE_BYTES: usize = 16 * 1024 * 1024;
const MAX_STAGED_ARTIFACTS: usize = 16;
const MAX_TOTAL_STAGED_BYTES: usize = 32 * 1024 * 1024;
const MAX_TERMINAL_JOBS: usize = 32;
const MIN_OTA_BATTERY_PCT: f32 = 0.20;
const OTA_RECONNECT_TIMEOUT: Duration = Duration::from_secs(60);
const OTA_RECONNECT_POLL_INTERVAL: Duration = Duration::from_millis(50);

/// Observes live UDP tracker handshake sequence and online state after an OTA reboot.
pub(super) trait OtaDeviceObserver: Send + Sync {
    fn peer_handshake_seq(&self, device_id: &str) -> Option<u64>;
    fn device_online(&self, device_id: &str) -> bool;
}

/// Receipt for a local `.bin` firmware image staged in memory.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StagedFirmwareImage {
    pub artifact_id: Box<str>,
    pub label: Box<str>,
}

/// Transport endpoint for a firmware target.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FirmwareTargetMethod {
    Ota { host: Box<str>, port: u16 },
    Serial { port: Box<str> },
}

/// Discovered Wi-Fi OTA or USB serial firmware target.
#[derive(Debug, Clone, PartialEq)]
pub struct FirmwareTargetInfo {
    pub id: Box<str>,
    pub label: Box<str>,
    pub board_id: Option<Box<str>>,
    pub current_version: Option<Box<str>>,
    pub online: bool,
    pub battery_pct: Option<f32>,
    pub ota_eligible: bool,
    pub ineligible_reason: Option<Box<str>>,
    pub method: FirmwareTargetMethod,
}

/// Target descriptor passed when enqueuing an ArduinoOTA upload.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FirmwareOtaTarget {
    pub id: Box<str>,
    pub label: Box<str>,
    pub host: Box<str>,
    pub port: u16,
    pub board_id: Option<Box<str>>,
}

/// Progress state of one OTA transfer job.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FirmwareTransferStage {
    Queued,
    Connecting,
    Uploading {
        percent: u8,
    },
    Verifying,
    Rebooting {
        detail: Box<str>,
    },
    Complete,
    Failed {
        error: Box<str>,
        percent: Option<u8>,
    },
}

impl FirmwareTransferStage {
    #[must_use]
    pub const fn is_active(&self) -> bool {
        !matches!(self, Self::Complete | Self::Failed { .. })
    }
}

/// Snapshot of one queued, active, completed, or failed OTA job.
#[derive(Debug, Clone, PartialEq)]
pub struct FirmwareJobSnapshot {
    pub id: Box<str>,
    pub target: FirmwareTargetInfo,
    pub version: Box<str>,
    pub stage: FirmwareTransferStage,
}

#[derive(Debug, Clone)]
struct StoredJob {
    snapshot: FirmwareJobSnapshot,
    artifact_id: Box<str>,
    host: Box<str>,
    port: u16,
}

#[derive(Debug, Clone)]
struct StagedArtifact {
    bytes: Arc<[u8]>,
}

#[derive(Debug, Default)]
struct FirmwareState {
    next_artifact: u64,
    next_job: u64,
    latest_artifact_id: Option<Box<str>>,
    artifact_order: Vec<Box<str>>,
    artifacts: HashMap<Box<str>, StagedArtifact>,
    jobs: Vec<StoredJob>,
    workers: Vec<JoinHandle<()>>,
}

impl FirmwareState {
    fn retained_bytes(&self) -> usize {
        self.artifacts.values().map(|a| a.bytes.len()).sum()
    }

    fn active_or_retryable_artifacts(&self) -> HashSet<Box<str>> {
        self.jobs
            .iter()
            .filter(|job| {
                job.snapshot.stage.is_active()
                    || matches!(job.snapshot.stage, FirmwareTransferStage::Failed { .. })
            })
            .map(|job| job.artifact_id.clone())
            .collect()
    }

    fn evict_unprotected(&mut self, incoming_bytes: usize, protect_latest: bool) {
        let mut protected = self.active_or_retryable_artifacts();
        if protect_latest && let Some(latest) = &self.latest_artifact_id {
            protected.insert(latest.clone());
        }
        while (self.retained_bytes().saturating_add(incoming_bytes) > MAX_TOTAL_STAGED_BYTES
            || self.artifact_order.len() >= MAX_STAGED_ARTIFACTS)
            && let Some(idx) = self
                .artifact_order
                .iter()
                .position(|id| !protected.contains(id))
        {
            let evicted = self.artifact_order.remove(idx);
            self.artifacts.remove(&evicted);
        }
    }

    fn prune_terminal_jobs(&mut self) {
        let terminal_count = self
            .jobs
            .iter()
            .filter(|job| !job.snapshot.stage.is_active())
            .count();
        if terminal_count <= MAX_TERMINAL_JOBS {
            return;
        }
        let mut to_remove = terminal_count - MAX_TERMINAL_JOBS;
        self.jobs.retain(|job| {
            if to_remove > 0 && !job.snapshot.stage.is_active() {
                to_remove -= 1;
                false
            } else {
                true
            }
        });
    }

    fn prune_finished_workers(&mut self) {
        self.workers.retain(|handle| !handle.is_finished());
    }
}

/// Owns staged local images and the background ESP OTA upload queue.
#[derive(Debug, Default)]
pub struct FirmwareManager {
    stopping: Arc<AtomicBool>,
    state: Arc<Mutex<FirmwareState>>,
}

impl FirmwareManager {
    /// Rejects new uploads once the server starts shutting down.
    pub(crate) fn mark_stopping(&self) {
        self.stopping.store(true, Ordering::Relaxed);
    }

    /// Cancels queued uploads and joins all in-flight OTA worker threads during host shutdown.
    pub(crate) fn shutdown(&self) {
        self.stopping.store(true, Ordering::Relaxed);
        let workers = {
            let mut state = self.state.lock().expect("firmware manager lock poisoned");
            for job in &mut state.jobs {
                if matches!(job.snapshot.stage, FirmwareTransferStage::Queued) {
                    job.snapshot.stage = FirmwareTransferStage::Failed {
                        error: "cancelled during shutdown".into(),
                        percent: None,
                    };
                }
            }
            std::mem::take(&mut state.workers)
        };
        for worker in workers {
            let _ = worker.join();
        }
    }

    /// Stores a local firmware binary in memory and returns its artifact handle.
    pub fn stage_local_image(
        &self,
        label: String,
        bytes: Vec<u8>,
    ) -> Result<StagedFirmwareImage, String> {
        if bytes.is_empty() {
            return Err("firmware image is empty".into());
        }
        if bytes.len() > MAX_FIRMWARE_BYTES {
            return Err("firmware image exceeds 16 MiB limit".into());
        }
        let label: Box<str> = if label.trim().is_empty() {
            "firmware.bin".into()
        } else {
            label.trim().into()
        };
        let mut state = self.state.lock().expect("firmware manager lock poisoned");
        let incoming = bytes.len();
        state.evict_unprotected(incoming, true);
        if state.retained_bytes().saturating_add(incoming) > MAX_TOTAL_STAGED_BYTES
            || state.artifact_order.len() >= MAX_STAGED_ARTIFACTS
        {
            state.evict_unprotected(incoming, false);
        }
        if state.retained_bytes().saturating_add(incoming) > MAX_TOTAL_STAGED_BYTES {
            return Err(
                "staged firmware memory budget exceeded while OTA jobs are active or retryable"
                    .into(),
            );
        }
        state.next_artifact += 1;
        let artifact_id: Box<str> = format!("local-{}", state.next_artifact).into();
        state.latest_artifact_id = Some(artifact_id.clone());
        state.artifact_order.push(artifact_id.clone());
        state.artifacts.insert(
            artifact_id.clone(),
            StagedArtifact {
                bytes: Arc::from(bytes),
            },
        );
        Ok(StagedFirmwareImage { artifact_id, label })
    }

    /// Discovers Wi-Fi OTA UDP trackers (deduplicated per device) and ESP serial ports,
    /// annotating each with live eligibility metadata.
    #[must_use]
    pub fn discover_targets(
        &self,
        overview: &OverviewSnapshot,
        udp_peers: &BTreeMap<Box<str>, IpAddr>,
    ) -> Vec<FirmwareTargetInfo> {
        let summaries = summarize_udp_overview(overview);
        let mut targets = Vec::new();
        let mut seen_udp: HashSet<&str> = HashSet::new();
        for (device_id, summary) in &summaries {
            let Some(&ip) = udp_peers.get(*device_id) else {
                continue;
            };
            seen_udp.insert(*device_id);
            let (ota_eligible, ineligible_reason) = evaluate_ota_eligibility(
                summary.online,
                summary.board_id.as_deref(),
                summary.battery_pct,
            );
            targets.push(FirmwareTargetInfo {
                id: (*device_id).into(),
                label: (*device_id).into(),
                board_id: summary.board_id.clone(),
                current_version: summary.current_version.clone(),
                online: summary.online,
                battery_pct: summary.battery_pct,
                ota_eligible,
                ineligible_reason,
                method: FirmwareTargetMethod::Ota {
                    host: ip.to_string().into_boxed_str(),
                    port: OTA_PORT,
                },
            });
        }

        // Include known UDP peers even before a tracker row reports its first sensor.
        for (device_id, ip) in udp_peers {
            if seen_udp.contains(device_id.as_ref()) {
                continue;
            }
            targets.push(FirmwareTargetInfo {
                id: device_id.clone(),
                label: device_id.clone(),
                board_id: None,
                current_version: None,
                online: true,
                battery_pct: None,
                ota_eligible: true,
                ineligible_reason: None,
                method: FirmwareTargetMethod::Ota {
                    host: ip.to_string().into_boxed_str(),
                    port: OTA_PORT,
                },
            });
        }

        #[cfg(feature = "serial")]
        {
            for port in crate::serial_console::enumerate_serial_ports() {
                if port.kind == dangofbt_protocol::serial_ota::SerialDeviceKind::EspBridge {
                    targets.push(FirmwareTargetInfo {
                        id: port.id.clone().into_boxed_str(),
                        label: port.label.into_boxed_str(),
                        board_id: None,
                        current_version: None,
                        online: true,
                        battery_pct: None,
                        ota_eligible: true,
                        ineligible_reason: None,
                        method: FirmwareTargetMethod::Serial {
                            port: port.id.into_boxed_str(),
                        },
                    });
                }
            }
        }

        targets
    }

    /// Returns all tracked OTA jobs in creation order.
    #[must_use]
    pub fn jobs(&self) -> Vec<FirmwareJobSnapshot> {
        self.state
            .lock()
            .expect("firmware manager lock poisoned")
            .jobs
            .iter()
            .map(|job| job.snapshot.clone())
            .collect()
    }

    /// Queues one ArduinoOTA upload per eligible target using a previously staged artifact.
    pub(super) fn enqueue_ota(
        &self,
        targets: Vec<FirmwareOtaTarget>,
        artifact_id: &str,
        version: String,
        overview: &OverviewSnapshot,
        logs: &Arc<ServerLogBuffer>,
        observer: Arc<dyn OtaDeviceObserver>,
    ) -> Result<Vec<FirmwareJobSnapshot>, String> {
        self.enqueue_ota_with_timeout(
            targets,
            artifact_id,
            version,
            overview,
            logs,
            observer,
            OTA_RECONNECT_TIMEOUT,
        )
    }

    #[expect(
        clippy::too_many_arguments,
        reason = "testable reconnect timeout override"
    )]
    fn enqueue_ota_with_timeout(
        &self,
        targets: Vec<FirmwareOtaTarget>,
        artifact_id: &str,
        version: String,
        overview: &OverviewSnapshot,
        logs: &Arc<ServerLogBuffer>,
        observer: Arc<dyn OtaDeviceObserver>,
        reconnect_timeout: Duration,
    ) -> Result<Vec<FirmwareJobSnapshot>, String> {
        if self.stopping.load(Ordering::Relaxed) {
            return Err("server is shutting down".into());
        }
        if targets.is_empty() {
            return Err("no firmware targets selected".into());
        }
        let summaries = summarize_udp_overview(overview);
        let version: Box<str> = version.into_boxed_str();
        let mut to_spawn = Vec::with_capacity(targets.len());
        {
            let mut state = self.state.lock().expect("firmware manager lock poisoned");
            state.workers.retain(|handle| !handle.is_finished());
            let Some(artifact) = state.artifacts.get(artifact_id) else {
                return Err(format!("unknown firmware artifact: {artifact_id}"));
            };
            let image = Arc::clone(&artifact.bytes);
            let mut batch_ids = HashSet::with_capacity(targets.len());
            let mut target_meta = Vec::with_capacity(targets.len());
            for target in &targets {
                if !batch_ids.insert(target.id.as_ref()) {
                    return Err(format!(
                        "duplicate firmware target in request: {}",
                        target.label
                    ));
                }
                if target.host.parse::<IpAddr>().is_err() {
                    return Err(format!(
                        "invalid OTA IP address for {}: {}",
                        target.id, target.host
                    ));
                }
                if state.jobs.iter().any(|job| {
                    job.snapshot.target.id == target.id && job.snapshot.stage.is_active()
                }) {
                    return Err(format!("an update is already running for {}", target.label));
                }
                let summary = summaries.get(target.id.as_ref());
                let online =
                    summary.map_or_else(|| observer.device_online(&target.id), |s| s.online);
                let board_id = target
                    .board_id
                    .as_deref()
                    .or_else(|| summary.and_then(|s| s.board_id.as_deref()));
                let battery_pct = summary.and_then(|s| s.battery_pct);
                let (eligible, reason) = evaluate_ota_eligibility(online, board_id, battery_pct);
                if !eligible {
                    let detail = reason
                        .as_deref()
                        .unwrap_or("target is not eligible for OTA");
                    return Err(format!(
                        "{} is not eligible for OTA: {detail}",
                        target.label
                    ));
                }
                target_meta.push((
                    online,
                    battery_pct,
                    board_id.map(Box::from),
                    summary.and_then(|s| s.current_version.clone()),
                ));
            }
            for (target, (online, battery_pct, board_id, current_version)) in
                targets.into_iter().zip(target_meta)
            {
                let ip: IpAddr = target.host.parse().expect("validated IP address");
                state.next_job += 1;
                let job_id: Box<str> = format!("ota-{}", state.next_job).into();
                let snapshot = FirmwareJobSnapshot {
                    id: job_id.clone(),
                    target: FirmwareTargetInfo {
                        id: target.id.clone(),
                        label: target.label.clone(),
                        board_id,
                        current_version,
                        online,
                        battery_pct,
                        ota_eligible: true,
                        ineligible_reason: None,
                        method: FirmwareTargetMethod::Ota {
                            host: target.host.clone(),
                            port: target.port,
                        },
                    },
                    version: version.clone(),
                    stage: FirmwareTransferStage::Queued,
                };
                state.jobs.push(StoredJob {
                    snapshot,
                    artifact_id: artifact_id.into(),
                    host: target.host,
                    port: target.port,
                });
                state.prune_terminal_jobs();
                state.prune_finished_workers();
                to_spawn.push((
                    job_id,
                    target.id,
                    target.label,
                    SocketAddr::new(ip, target.port),
                    Arc::clone(&image),
                ));
            }
        }
        for (job_id, target_id, label, addr, image) in to_spawn {
            self.spawn_ota_worker(
                job_id,
                target_id,
                label,
                addr,
                image,
                Arc::clone(logs),
                Arc::clone(&observer),
                reconnect_timeout,
            );
        }
        Ok(self.jobs())
    }

    /// Replaces a failed OTA job with a fresh attempt if no job is active for that target.
    pub(super) fn retry(
        &self,
        job_id: &str,
        overview: &OverviewSnapshot,
        logs: &Arc<ServerLogBuffer>,
        observer: Arc<dyn OtaDeviceObserver>,
    ) -> Result<Vec<FirmwareJobSnapshot>, String> {
        self.retry_with_timeout(job_id, overview, logs, observer, OTA_RECONNECT_TIMEOUT)
    }

    fn retry_with_timeout(
        &self,
        job_id: &str,
        overview: &OverviewSnapshot,
        logs: &Arc<ServerLogBuffer>,
        observer: Arc<dyn OtaDeviceObserver>,
        reconnect_timeout: Duration,
    ) -> Result<Vec<FirmwareJobSnapshot>, String> {
        if self.stopping.load(Ordering::Relaxed) {
            return Err("server is shutting down".into());
        }
        let summaries = summarize_udp_overview(overview);
        let (new_job_id, target_id, label, addr, image) = {
            let mut state = self.state.lock().expect("firmware manager lock poisoned");
            state.workers.retain(|handle| !handle.is_finished());
            let Some(pos) = state
                .jobs
                .iter()
                .position(|job| job.snapshot.id.as_ref() == job_id)
            else {
                return Err(format!("unknown firmware job: {job_id}"));
            };
            if !matches!(
                state.jobs[pos].snapshot.stage,
                FirmwareTransferStage::Failed { .. }
            ) {
                return Err("only failed firmware jobs can be retried".into());
            }
            let target_id = state.jobs[pos].snapshot.target.id.clone();
            if state
                .jobs
                .iter()
                .any(|job| job.snapshot.target.id == target_id && job.snapshot.stage.is_active())
            {
                return Err("another firmware update is already running for this target".into());
            }
            let summary = summaries.get(target_id.as_ref());
            let online = summary.map_or_else(|| observer.device_online(&target_id), |s| s.online);
            let board_id = state.jobs[pos]
                .snapshot
                .target
                .board_id
                .as_deref()
                .or_else(|| summary.and_then(|s| s.board_id.as_deref()));
            let battery_pct = summary.and_then(|s| s.battery_pct);
            let (eligible, reason) = evaluate_ota_eligibility(online, board_id, battery_pct);
            if !eligible {
                let detail = reason
                    .as_deref()
                    .unwrap_or("target is not eligible for OTA");
                return Err(format!(
                    "{} is not eligible for OTA: {detail}",
                    state.jobs[pos].snapshot.target.label
                ));
            }
            // Validate artifact and address before removing the failed job record.
            let Some(artifact) = state.artifacts.get(&state.jobs[pos].artifact_id) else {
                return Err("the firmware image is no longer staged; choose the file again".into());
            };
            let image = Arc::clone(&artifact.bytes);
            let ip: IpAddr = state.jobs[pos]
                .host
                .parse()
                .map_err(|_| format!("invalid OTA IP address: {}", state.jobs[pos].host))?;
            let mut prev = state.jobs.remove(pos);
            prev.snapshot.target.online = online;
            prev.snapshot.target.battery_pct = battery_pct;
            prev.snapshot.target.ota_eligible = true;
            prev.snapshot.target.ineligible_reason = None;
            state.next_job += 1;
            let next_id: Box<str> = format!("ota-{}", state.next_job).into();
            let label = prev.snapshot.target.label.clone();
            let next = StoredJob {
                snapshot: FirmwareJobSnapshot {
                    id: next_id.clone(),
                    target: prev.snapshot.target,
                    version: prev.snapshot.version,
                    stage: FirmwareTransferStage::Queued,
                },
                artifact_id: prev.artifact_id,
                host: prev.host,
                port: prev.port,
            };
            state.jobs.push(next);
            state.prune_terminal_jobs();
            state.prune_finished_workers();
            (
                next_id,
                target_id,
                label,
                SocketAddr::new(ip, prev.port),
                image,
            )
        };
        self.spawn_ota_worker(
            new_job_id,
            target_id,
            label,
            addr,
            image,
            Arc::clone(logs),
            observer,
            reconnect_timeout,
        );
        Ok(self.jobs())
    }

    #[expect(clippy::too_many_arguments, reason = "worker launch parameters")]
    fn spawn_ota_worker(
        &self,
        job_id: Box<str>,
        target_id: Box<str>,
        label: Box<str>,
        addr: SocketAddr,
        image: Arc<[u8]>,
        logs: Arc<ServerLogBuffer>,
        observer: Arc<dyn OtaDeviceObserver>,
        reconnect_timeout: Duration,
    ) {
        let state = Arc::clone(&self.state);
        let stopping = Arc::clone(&self.stopping);
        let worker_name = format!("dangofbt-ota-{job_id}");
        let worker_job_id = job_id.clone();
        let result = thread::Builder::new().name(worker_name).spawn(move || {
            let baseline_seq = observer.peer_handshake_seq(&target_id);
            set_stage(&state, &worker_job_id, FirmwareTransferStage::Connecting);
            logs.info(
                "firmware",
                format!("Starting ArduinoOTA upload to {label} ({addr}, {} bytes)", image.len()),
            );
            let mut last_percent = 0u8;
            let upload = esp_ota::upload_firmware(addr, &image, |ack, total| {
                let percent = if total == 0 {
                    100
                } else {
                    ((ack as u64 * 100) / total as u64).min(100) as u8
                };
                last_percent = percent;
                let stage = if ack >= total && total > 0 {
                    FirmwareTransferStage::Verifying
                } else {
                    FirmwareTransferStage::Uploading { percent }
                };
                set_stage(&state, &worker_job_id, stage);
            });
            match upload {
                Ok(()) => {
                    set_stage(
                        &state,
                        &worker_job_id,
                        FirmwareTransferStage::Rebooting {
                            detail: "Upload accepted; waiting for tracker to reboot and reconnect..."
                                .into(),
                        },
                    );
                    logs.info(
                        "firmware",
                        format!("OTA upload accepted by {label} ({addr}); waiting for reconnect"),
                    );
                    let deadline = Instant::now() + reconnect_timeout;
                    let mut saw_offline = !observer.device_online(&target_id);
                    loop {
                        let online = observer.device_online(&target_id);
                        if !online {
                            saw_offline = true;
                        }
                        let seq_advanced = observer
                            .peer_handshake_seq(&target_id)
                            .is_some_and(|seq| baseline_seq.map_or(seq > 0, |base| seq > base));
                        if seq_advanced || (saw_offline && online) {
                            set_stage(&state, &worker_job_id, FirmwareTransferStage::Complete);
                            logs.info(
                                "firmware",
                                format!("OTA update completed and {label} reconnected ({addr})"),
                            );
                            return;
                        }
                        if stopping.load(Ordering::Relaxed) {
                            let message =
                                "OTA upload accepted, but server stopped while waiting for tracker reconnect";
                            logs.push(
                                LogLevel::Warn,
                                "firmware",
                                format!("{message} ({label} at {addr})"),
                            );
                            set_stage(
                                &state,
                                &worker_job_id,
                                FirmwareTransferStage::Failed {
                                    error: message.into(),
                                    percent: Some(100),
                                },
                            );
                            return;
                        }
                        if Instant::now() >= deadline {
                            let message = "Upload accepted by tracker, but reconnect timed out after 60s";
                            logs.push(
                                LogLevel::Error,
                                "firmware",
                                format!("{message} ({label} at {addr})"),
                            );
                            set_stage(
                                &state,
                                &worker_job_id,
                                FirmwareTransferStage::Failed {
                                    error: message.into(),
                                    percent: Some(100),
                                },
                            );
                            return;
                        }
                        thread::sleep(OTA_RECONNECT_POLL_INTERVAL);
                    }
                }
                Err(error) => {
                    let message = error.to_string();
                    logs.push(
                        LogLevel::Error,
                        "firmware",
                        format!("OTA upload failed for {label} ({addr}): {message}"),
                    );
                    set_stage(
                        &state,
                        &worker_job_id,
                        FirmwareTransferStage::Failed {
                            error: message.into_boxed_str(),
                            percent: (last_percent > 0).then_some(last_percent),
                        },
                    );
                }
            }
        });
        match result {
            Ok(handle) => {
                self.state
                    .lock()
                    .expect("firmware manager lock poisoned")
                    .workers
                    .push(handle);
            }
            Err(error) => {
                set_stage(
                    &self.state,
                    &job_id,
                    FirmwareTransferStage::Failed {
                        error: format!("failed to spawn OTA worker: {error}").into_boxed_str(),
                        percent: None,
                    },
                );
            }
        }
    }
}

struct UdpDeviceOverview {
    online: bool,
    board_id: Option<Box<str>>,
    current_version: Option<Box<str>>,
    battery_pct: Option<f32>,
}

fn summarize_udp_overview(overview: &OverviewSnapshot) -> BTreeMap<&str, UdpDeviceOverview> {
    let mut map: BTreeMap<&str, UdpDeviceOverview> = BTreeMap::new();
    for row in &overview.trackers {
        let TrackerIdentity::Persistent(HardwareTrackerId::Udp {
            device_mac_or_host, ..
        }) = &row.identity
        else {
            continue;
        };
        let hw = row.hardware.as_deref();
        let board_id = hw.and_then(|h| board_label(h.board_type));
        let current_version = hw
            .map(|h| h.firmware.as_ref())
            .filter(|s| !s.is_empty())
            .map(Box::from);
        let entry = map
            .entry(device_mac_or_host.as_ref())
            .or_insert_with(|| UdpDeviceOverview {
                online: false,
                board_id: None,
                current_version: None,
                battery_pct: None,
            });
        entry.online |= row.status.is_present();
        if entry.board_id.is_none() {
            entry.board_id = board_id;
        }
        if entry.current_version.is_none() {
            entry.current_version = current_version;
        }
        if entry.battery_pct.is_none() {
            entry.battery_pct = row.battery_pct;
        }
    }
    map
}

fn is_non_esp_board(board_id: &str) -> bool {
    matches!(
        board_id,
        "BOARD_OWOTRACK"
            | "BOARD_WRANGLER"
            | "BOARD_MOCOPI"
            | "BOARD_HARITORA"
            | "BOARD_GESTURES"
            | "BOARD_GENERIC_NRF"
            | "BOARD_SLIMEVR_BUTTERFLY_DEV"
            | "BOARD_SLIMEVR_BUTTERFLY"
    )
}

fn evaluate_ota_eligibility(
    online: bool,
    board_id: Option<&str>,
    battery_pct: Option<f32>,
) -> (bool, Option<Box<str>>) {
    if !online {
        return (false, Some("device is offline".into()));
    }
    if let Some(board) = board_id
        && is_non_esp_board(board)
    {
        return (
            false,
            Some(format!("board {board} does not support ESP OTA").into()),
        );
    }
    if let Some(pct) = battery_pct
        && pct.is_finite()
        && pct < MIN_OTA_BATTERY_PCT
    {
        return (
            false,
            Some(format!("battery too low for OTA ({:.0}% < 20%)", pct * 100.0).into()),
        );
    }
    (true, None)
}

fn set_stage(state: &Mutex<FirmwareState>, job_id: &str, stage: FirmwareTransferStage) {
    let mut guard = state.lock().expect("firmware manager lock poisoned");
    if let Some(job) = guard
        .jobs
        .iter_mut()
        .find(|job| job.snapshot.id.as_ref() == job_id)
    {
        job.snapshot.stage = stage;
    }
}

const BOARDS: &[&str] = &[
    "SLIMEVR_LEGACY",
    "SLIMEVR_DEV",
    "NODEMCU",
    "CUSTOM",
    "WROOM32",
    "WEMOSD1MINI",
    "TTGO_TBASE",
    "ESP01",
    "SLIMEVR",
    "LOLIN_C3_MINI",
    "BEETLE32C3",
    "ESP32C3DEVKITM1",
    "OWOTRACK",
    "WRANGLER",
    "MOCOPI",
    "WEMOSWROOM02",
    "XIAO_ESP32C3",
    "HARITORA",
    "ESP32C6DEVKITC1",
    "GLOVE_IMU_SLIMEVR_DEV",
    "GESTURES",
    "SLIMEVR_V1_2",
    "ESP32S3_SUPERMINI",
    "GENERIC_NRF",
    "SLIMEVR_BUTTERFLY_DEV",
    "SLIMEVR_BUTTERFLY",
];

fn board_label(code: u16) -> Option<Box<str>> {
    let idx = usize::from(code.checked_sub(1)?);
    BOARDS
        .get(idx)
        .map(|name| format!("BOARD_{name}").into_boxed_str())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};
    use std::net::{Ipv4Addr, TcpStream, UdpSocket};
    use std::num::NonZeroU64;
    use std::sync::atomic::AtomicU64;
    use std::time::{Duration, Instant};

    use dangofbt_domain::{
        ActiveStatus, ProfileEpoch, Revision, TrackerHardwareMeta, TrackerKey, TrackerStatus,
    };
    use dangofbt_state::TrackerSummary;

    struct MockObserver {
        seq: AtomicU64,
        online: AtomicBool,
    }

    impl MockObserver {
        fn new(seq: u64, online: bool) -> Arc<Self> {
            Arc::new(Self {
                seq: AtomicU64::new(seq),
                online: AtomicBool::new(online),
            })
        }
    }

    impl OtaDeviceObserver for MockObserver {
        fn peer_handshake_seq(&self, _device_id: &str) -> Option<u64> {
            Some(self.seq.load(Ordering::SeqCst))
        }

        fn device_online(&self, _device_id: &str) -> bool {
            self.online.load(Ordering::SeqCst)
        }
    }

    fn empty_overview() -> OverviewSnapshot {
        OverviewSnapshot {
            accepted_revision: Revision(0),
            applied_revision: Revision(0),
            durable_revision: Revision(0),
            profile_epoch: ProfileEpoch(0),
            active_settings_profile: "default".into(),
            active_user_profile: "default".into(),
            tracking_paused: false,
            continuous_calibration_bypassed: false,
            trackers: Box::new([]),
            dongles: Box::new([]),
            checklist_bits: 0,
            checklist_checking: false,
            last_reset: None,
        }
    }

    fn udp_summary(
        device_id: &str,
        status: TrackerStatus,
        board_type: u16,
        battery_pct: Option<f32>,
    ) -> TrackerSummary {
        TrackerSummary {
            key: TrackerKey {
                slot: 1,
                generation: NonZeroU64::MIN,
            },
            row_revision: Revision(1),
            identity: TrackerIdentity::Persistent(HardwareTrackerId::Udp {
                device_mac_or_host: device_id.into(),
                sensor_index: 0,
            }),
            hardware: Some(Arc::new(TrackerHardwareMeta {
                board_type,
                firmware: "0.6.0".into(),
                ..TrackerHardwareMeta::default()
            })),
            dongle_id: None,
            assigned_bone: None,
            status,
            tps: 0,
            battery_pct,
            battery_volts: None,
            battery_runtime_us: None,
            temp_c: None,
            rssi_dbm: None,
            ping_ms: None,
            rotation_deg: None,
            raw_rotation_deg: None,
            rotation_xyzw: None,
            accel_mps2: None,
            position_m: None,
            mag_ut: None,
            packet_loss_pct: None,
            packets_received: None,
            packets_lost: None,
            total_packets_received: None,
            total_packets_lost: None,
            continuous_calibration_yaw_deg: None,
            continuous_calibration_sigma_deg: None,
            mounting_yaw_deg: None,
            mounting_orientation: None,
            mounting_reset_orientation: None,
            last_mounting_method: Default::default(),
            bone_offset: None,
            mounting_fixed: false,
            mounting_mismatch_deg: None,
            continuous_calibration_locked: false,
            drift_rate_deg_per_min: None,
            drift_stability_deg_per_min: None,
            fallback_active: false,
            warmup_state: dangofbt_state::TrackerWarmupState::Unknown,
            firmware_state: dangofbt_state::TrackerFirmwareState::default(),
        }
    }

    #[test]
    fn discover_and_enqueue_enforce_ota_eligibility_rules() {
        let manager = FirmwareManager::default();
        let logs = Arc::new(ServerLogBuffer::default());
        let staged = manager
            .stage_local_image("tracker.bin".into(), vec![1, 2, 3, 4])
            .unwrap();
        let overview = OverviewSnapshot {
            trackers: Box::new([
                udp_summary(
                    "AA:AA:AA:AA:AA:01",
                    TrackerStatus::Disconnected,
                    9,
                    Some(0.9),
                ),
                udp_summary(
                    "AA:AA:AA:AA:AA:02",
                    TrackerStatus::Active(ActiveStatus::Ok),
                    9,
                    Some(0.15),
                ),
                udp_summary(
                    "AA:AA:AA:AA:AA:03",
                    TrackerStatus::Active(ActiveStatus::Ok),
                    24,
                    Some(0.95),
                ), // BOARD_GENERIC_NRF
                udp_summary(
                    "AA:AA:AA:AA:AA:04",
                    TrackerStatus::Active(ActiveStatus::Ok),
                    9,
                    Some(0.50),
                ), // eligible
            ]),
            ..empty_overview()
        };
        let mut peers = BTreeMap::new();
        peers.insert("AA:AA:AA:AA:AA:01".into(), "127.0.0.1".parse().unwrap());
        peers.insert("AA:AA:AA:AA:AA:02".into(), "127.0.0.2".parse().unwrap());
        peers.insert("AA:AA:AA:AA:AA:03".into(), "127.0.0.3".parse().unwrap());
        peers.insert("AA:AA:AA:AA:AA:04".into(), "127.0.0.4".parse().unwrap());

        let discovered = manager.discover_targets(&overview, &peers);
        let by_id = |id: &str| discovered.iter().find(|t| t.id.as_ref() == id).unwrap();
        assert!(!by_id("AA:AA:AA:AA:AA:01").ota_eligible);
        assert!(!by_id("AA:AA:AA:AA:AA:01").online);
        assert!(!by_id("AA:AA:AA:AA:AA:02").ota_eligible);
        assert!(by_id("AA:AA:AA:AA:AA:02").ineligible_reason.is_some());
        assert!(!by_id("AA:AA:AA:AA:AA:03").ota_eligible);
        assert!(by_id("AA:AA:AA:AA:AA:04").ota_eligible);
        assert!(by_id("AA:AA:AA:AA:AA:04").ineligible_reason.is_none());

        let observer = MockObserver::new(1, true);
        for (id, board) in [
            ("AA:AA:AA:AA:AA:01", Some("BOARD_SLIMEVR")),
            ("AA:AA:AA:AA:AA:02", Some("BOARD_SLIMEVR")),
            ("AA:AA:AA:AA:AA:03", Some("BOARD_GENERIC_NRF")),
        ] {
            let err = manager
                .enqueue_ota(
                    vec![FirmwareOtaTarget {
                        id: id.into(),
                        label: id.into(),
                        host: "127.0.0.1".into(),
                        port: 8266,
                        board_id: board.map(Into::into),
                    }],
                    &staged.artifact_id,
                    "tracker.bin".into(),
                    &overview,
                    &logs,
                    Arc::clone(&observer) as Arc<dyn OtaDeviceObserver>,
                )
                .unwrap_err();
            assert!(
                err.contains("not eligible"),
                "unexpected error for {id}: {err}"
            );
        }
    }

    #[test]
    fn loopback_ota_enqueue_waits_for_reboot_and_completes_on_reconnect() {
        let payload = vec![0x5Au8; 1536];
        let udp = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        udp.set_read_timeout(Some(Duration::from_secs(3))).unwrap();
        let port = udp.local_addr().unwrap().port();
        let expected = payload.clone();
        let mock = thread::spawn(move || {
            let mut buf = [0u8; 128];
            let (len, peer) = udp.recv_from(&mut buf).unwrap();
            let invite = std::str::from_utf8(&buf[..len]).unwrap();
            let tcp_port: u16 = invite
                .split_ascii_whitespace()
                .nth(1)
                .unwrap()
                .parse()
                .unwrap();
            udp.send_to(b"OK", peer).unwrap();
            let mut stream = TcpStream::connect((Ipv4Addr::LOCALHOST, tcp_port)).unwrap();
            stream
                .set_read_timeout(Some(Duration::from_secs(3)))
                .unwrap();
            let mut received = vec![0u8; expected.len()];
            stream.read_exact(&mut received[..1024]).unwrap();
            stream.write_all(b"1024").unwrap();
            stream.read_exact(&mut received[1024..]).unwrap();
            stream.write_all(b"512OK").unwrap();
            assert_eq!(received, expected);
        });

        let manager = FirmwareManager::default();
        let logs = Arc::new(ServerLogBuffer::default());
        let staged = manager
            .stage_local_image("tracker.bin".into(), payload)
            .unwrap();
        let observer = MockObserver::new(1, true);
        let target = FirmwareOtaTarget {
            id: "AA:BB:CC:DD:EE:FF".into(),
            label: "Tracker 1".into(),
            host: "127.0.0.1".into(),
            port,
            board_id: Some("BOARD_SLIMEVR".into()),
        };
        let jobs = manager
            .enqueue_ota_with_timeout(
                vec![target],
                &staged.artifact_id,
                "tracker.bin".into(),
                &empty_overview(),
                &logs,
                Arc::clone(&observer) as Arc<dyn OtaDeviceObserver>,
                Duration::from_secs(4),
            )
            .unwrap();
        assert_eq!(jobs.len(), 1);
        let deadline = Instant::now() + Duration::from_secs(4);
        loop {
            let current = manager.jobs();
            if matches!(current[0].stage, FirmwareTransferStage::Rebooting { .. }) {
                break;
            }
            assert!(
                Instant::now() < deadline,
                "expected Rebooting stage, got {:?}",
                current[0].stage
            );
            thread::sleep(Duration::from_millis(15));
        }
        // Simulate tracker handshake sequence incrementing on reconnect.
        observer.seq.store(2, Ordering::SeqCst);
        let deadline = Instant::now() + Duration::from_secs(4);
        loop {
            let current = manager.jobs();
            if current[0].stage == FirmwareTransferStage::Complete {
                break;
            }
            assert!(
                Instant::now() < deadline,
                "OTA job timed out waiting for Complete: {:?}",
                current[0].stage
            );
            thread::sleep(Duration::from_millis(15));
        }
        mock.join().unwrap();
        assert!(
            logs.snapshot()
                .iter()
                .any(|l| l.message.contains("reconnected"))
        );
    }

    #[test]
    fn accepted_ota_completes_when_device_goes_offline_then_online() {
        let udp = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        udp.set_read_timeout(Some(Duration::from_secs(3))).unwrap();
        let port = udp.local_addr().unwrap().port();
        let mock = thread::spawn(move || {
            let mut buf = [0u8; 128];
            let (len, peer) = udp.recv_from(&mut buf).unwrap();
            let invite = std::str::from_utf8(&buf[..len]).unwrap();
            let tcp_port: u16 = invite
                .split_ascii_whitespace()
                .nth(1)
                .unwrap()
                .parse()
                .unwrap();
            udp.send_to(b"OK", peer).unwrap();
            let mut stream = TcpStream::connect((Ipv4Addr::LOCALHOST, tcp_port)).unwrap();
            let mut chunk = [0u8; 4];
            stream.read_exact(&mut chunk).unwrap();
            stream.write_all(b"4OK").unwrap();
        });

        let manager = FirmwareManager::default();
        let logs = Arc::new(ServerLogBuffer::default());
        let staged = manager
            .stage_local_image("mini.bin".into(), vec![1, 2, 3, 4])
            .unwrap();
        let observer = MockObserver::new(3, true);
        manager
            .enqueue_ota_with_timeout(
                vec![FirmwareOtaTarget {
                    id: "AA:BB:CC:DD:EE:02".into(),
                    label: "Tracker OfflineOnline".into(),
                    host: "127.0.0.1".into(),
                    port,
                    board_id: Some("BOARD_SLIMEVR".into()),
                }],
                &staged.artifact_id,
                "mini.bin".into(),
                &empty_overview(),
                &logs,
                Arc::clone(&observer) as Arc<dyn OtaDeviceObserver>,
                Duration::from_secs(4),
            )
            .unwrap();

        let deadline = Instant::now() + Duration::from_secs(4);
        loop {
            if matches!(
                manager.jobs()[0].stage,
                FirmwareTransferStage::Rebooting { .. }
            ) {
                break;
            }
            assert!(Instant::now() < deadline);
            thread::sleep(Duration::from_millis(15));
        }
        // Keep handshake seq unchanged, but toggle online -> false -> true.
        observer.online.store(false, Ordering::SeqCst);
        thread::sleep(Duration::from_millis(80));
        observer.online.store(true, Ordering::SeqCst);
        let deadline = Instant::now() + Duration::from_secs(4);
        loop {
            if manager.jobs()[0].stage == FirmwareTransferStage::Complete {
                break;
            }
            assert!(Instant::now() < deadline);
            thread::sleep(Duration::from_millis(15));
        }
        mock.join().unwrap();
    }

    #[test]
    fn accepted_ota_fails_when_reconnect_times_out() {
        let udp = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        udp.set_read_timeout(Some(Duration::from_secs(3))).unwrap();
        let port = udp.local_addr().unwrap().port();
        let mock = thread::spawn(move || {
            let mut buf = [0u8; 128];
            let (len, peer) = udp.recv_from(&mut buf).unwrap();
            let invite = std::str::from_utf8(&buf[..len]).unwrap();
            let tcp_port: u16 = invite
                .split_ascii_whitespace()
                .nth(1)
                .unwrap()
                .parse()
                .unwrap();
            udp.send_to(b"OK", peer).unwrap();
            let mut stream = TcpStream::connect((Ipv4Addr::LOCALHOST, tcp_port)).unwrap();
            let mut chunk = [0u8; 4];
            stream.read_exact(&mut chunk).unwrap();
            stream.write_all(b"4OK").unwrap();
        });

        let manager = FirmwareManager::default();
        let logs = Arc::new(ServerLogBuffer::default());
        let staged = manager
            .stage_local_image("mini.bin".into(), vec![1, 2, 3, 4])
            .unwrap();
        let observer = MockObserver::new(5, true);
        manager
            .enqueue_ota_with_timeout(
                vec![FirmwareOtaTarget {
                    id: "AA:BB:CC:DD:EE:01".into(),
                    label: "Tracker Timeout".into(),
                    host: "127.0.0.1".into(),
                    port,
                    board_id: Some("BOARD_SLIMEVR".into()),
                }],
                &staged.artifact_id,
                "mini.bin".into(),
                &empty_overview(),
                &logs,
                Arc::clone(&observer) as Arc<dyn OtaDeviceObserver>,
                Duration::from_millis(150),
            )
            .unwrap();

        let deadline = Instant::now() + Duration::from_secs(4);
        loop {
            let current = manager.jobs();
            if let FirmwareTransferStage::Failed { error, percent } = &current[0].stage {
                assert!(error.contains("timed out after 60s"));
                assert_eq!(*percent, Some(100));
                break;
            }
            assert!(
                Instant::now() < deadline,
                "expected timeout failure, got {:?}",
                current[0].stage
            );
            thread::sleep(Duration::from_millis(15));
        }
        mock.join().unwrap();
    }

    #[test]
    fn rejected_ota_can_be_retried() {
        let udp = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        udp.set_read_timeout(Some(Duration::from_secs(3))).unwrap();
        let port = udp.local_addr().unwrap().port();
        let mock = thread::spawn(move || {
            let mut buf = [0u8; 128];
            let (_, peer) = udp.recv_from(&mut buf).unwrap();
            udp.send_to(b"ERROR", peer).unwrap();
            // Second attempt on retry:
            let (len, peer) = udp.recv_from(&mut buf).unwrap();
            let invite = std::str::from_utf8(&buf[..len]).unwrap();
            let tcp_port: u16 = invite
                .split_ascii_whitespace()
                .nth(1)
                .unwrap()
                .parse()
                .unwrap();
            udp.send_to(b"OK", peer).unwrap();
            let mut stream = TcpStream::connect((Ipv4Addr::LOCALHOST, tcp_port)).unwrap();
            let mut chunk = [0u8; 4];
            stream.read_exact(&mut chunk).unwrap();
            stream.write_all(b"4OK").unwrap();
        });

        let manager = FirmwareManager::default();
        let logs = Arc::new(ServerLogBuffer::default());
        let staged = manager
            .stage_local_image("mini.bin".into(), vec![1, 2, 3, 4])
            .unwrap();
        let observer = MockObserver::new(1, true);
        let jobs = manager
            .enqueue_ota_with_timeout(
                vec![FirmwareOtaTarget {
                    id: "11:22:33:44:55:66".into(),
                    label: "Tracker 2".into(),
                    host: "127.0.0.1".into(),
                    port,
                    board_id: None,
                }],
                &staged.artifact_id,
                "mini.bin".into(),
                &empty_overview(),
                &logs,
                Arc::clone(&observer) as Arc<dyn OtaDeviceObserver>,
                Duration::from_secs(4),
            )
            .unwrap();
        let first_id = jobs[0].id.clone();
        let deadline = Instant::now() + Duration::from_secs(4);
        loop {
            if matches!(
                manager.jobs()[0].stage,
                FirmwareTransferStage::Failed { .. }
            ) {
                break;
            }
            assert!(Instant::now() < deadline);
            thread::sleep(Duration::from_millis(15));
        }

        let retried = manager
            .retry_with_timeout(
                &first_id,
                &empty_overview(),
                &logs,
                Arc::clone(&observer) as Arc<dyn OtaDeviceObserver>,
                Duration::from_secs(4),
            )
            .unwrap();
        assert_ne!(retried[0].id, first_id);
        let deadline = Instant::now() + Duration::from_secs(4);
        loop {
            if matches!(
                manager.jobs()[0].stage,
                FirmwareTransferStage::Rebooting { .. }
            ) {
                observer.seq.store(2, Ordering::SeqCst);
            }
            if manager.jobs()[0].stage == FirmwareTransferStage::Complete {
                break;
            }
            assert!(Instant::now() < deadline);
            thread::sleep(Duration::from_millis(15));
        }
        mock.join().unwrap();
    }
}
