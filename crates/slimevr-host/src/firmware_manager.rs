//! Local firmware image staging, target discovery, and background ArduinoOTA upload queue.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::net::{IpAddr, SocketAddr};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};

use slimevr_domain::{HardwareTrackerId, TrackerIdentity};
use slimevr_state::OverviewSnapshot;

use crate::esp_ota::{self, OTA_PORT};
use crate::server_logs::{LogLevel, ServerLogBuffer};

const MAX_FIRMWARE_BYTES: usize = 16 * 1024 * 1024;
const MAX_STAGED_ARTIFACTS: usize = 16;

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
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FirmwareTargetInfo {
    pub id: Box<str>,
    pub label: Box<str>,
    pub board_id: Option<Box<str>>,
    pub current_version: Option<Box<str>>,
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
    Uploading { percent: u8 },
    Verifying,
    Complete,
    Failed { error: Box<str>, percent: Option<u8> },
}

impl FirmwareTransferStage {
    #[must_use]
    pub const fn is_active(&self) -> bool {
        !matches!(self, Self::Complete | Self::Failed { .. })
    }
}

/// Snapshot of one queued, active, completed, or failed OTA job.
#[derive(Debug, Clone, PartialEq, Eq)]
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
    artifact_order: Vec<Box<str>>,
    artifacts: HashMap<Box<str>, StagedArtifact>,
    jobs: Vec<StoredJob>,
    workers: Vec<JoinHandle<()>>,
}

/// Owns staged local images and the background ESP OTA upload queue.
#[derive(Debug, Default)]
pub struct FirmwareManager {
    stopping: AtomicBool,
    state: Arc<Mutex<FirmwareState>>,
}

impl FirmwareManager {
    /// Rejects new uploads once the server starts shutting down.
    pub(crate) fn mark_stopping(&self) {
        self.stopping.store(true, Ordering::Relaxed);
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
        state.next_artifact += 1;
        let artifact_id: Box<str> = format!("local-{}", state.next_artifact).into();
        if state.artifact_order.len() >= MAX_STAGED_ARTIFACTS
            && let Some(oldest) = state.artifact_order.first().cloned()
        {
            state.artifact_order.remove(0);
            state.artifacts.remove(&oldest);
        }
        state.artifact_order.push(artifact_id.clone());
        state.artifacts.insert(
            artifact_id.clone(),
            StagedArtifact {
                bytes: Arc::from(bytes),
            },
        );
        Ok(StagedFirmwareImage { artifact_id, label })
    }

    /// Discovers OTA-eligible UDP trackers (deduplicated per device) and ESP serial ports.
    #[must_use]
    pub fn discover_targets(
        &self,
        overview: &OverviewSnapshot,
        udp_peers: &BTreeMap<Box<str>, IpAddr>,
    ) -> Vec<FirmwareTargetInfo> {
        let mut targets = Vec::new();
        let mut seen_udp: BTreeMap<&str, usize> = BTreeMap::new();
        for row in &overview.trackers {
            let TrackerIdentity::Persistent(HardwareTrackerId::Udp {
                device_mac_or_host, ..
            }) = &row.identity
            else {
                continue;
            };
            if seen_udp.contains_key(device_mac_or_host.as_ref()) {
                continue;
            }
            let Some(&ip) = udp_peers.get(device_mac_or_host.as_ref()) else {
                continue;
            };
            let hw = row.hardware.as_deref();
            let board_id = hw.and_then(|h| board_label(h.board_type));
            let current_version = hw
                .map(|h| h.firmware.as_ref())
                .filter(|s| !s.is_empty())
                .map(Box::from);
            let idx = targets.len();
            seen_udp.insert(device_mac_or_host.as_ref(), idx);
            targets.push(FirmwareTargetInfo {
                id: device_mac_or_host.clone(),
                label: device_mac_or_host.clone(),
                board_id,
                current_version,
                method: FirmwareTargetMethod::Ota {
                    host: ip.to_string().into_boxed_str(),
                    port: OTA_PORT,
                },
            });
        }

        // Include known UDP peers even before a tracker row reports its first sensor.
        for (device_id, ip) in udp_peers {
            if seen_udp.contains_key(device_id.as_ref()) {
                continue;
            }
            targets.push(FirmwareTargetInfo {
                id: device_id.clone(),
                label: device_id.clone(),
                board_id: None,
                current_version: None,
                method: FirmwareTargetMethod::Ota {
                    host: ip.to_string().into_boxed_str(),
                    port: OTA_PORT,
                },
            });
        }

        #[cfg(feature = "serial")]
        {
            for port in crate::serial_console::enumerate_serial_ports() {
                if port.kind == slimevr_protocol::serial_ota::SerialDeviceKind::EspBridge {
                    targets.push(FirmwareTargetInfo {
                        id: port.id.clone().into_boxed_str(),
                        label: port.label.into_boxed_str(),
                        board_id: None,
                        current_version: None,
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

    /// Queues one ArduinoOTA upload per target using a previously staged artifact.
    pub fn enqueue_ota(
        &self,
        targets: Vec<FirmwareOtaTarget>,
        artifact_id: &str,
        version: String,
        logs: &Arc<ServerLogBuffer>,
    ) -> Result<Vec<FirmwareJobSnapshot>, String> {
        if self.stopping.load(Ordering::Relaxed) {
            return Err("server is shutting down".into());
        }
        if targets.is_empty() {
            return Err("no firmware targets selected".into());
        }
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
            for target in &targets {
                if !batch_ids.insert(target.id.as_ref()) {
                    return Err(format!("duplicate firmware target in request: {}", target.label));
                }
                if target.host.parse::<IpAddr>().is_err() {
                    return Err(format!("invalid OTA IP address for {}: {}", target.id, target.host));
                }
                if state
                    .jobs
                    .iter()
                    .any(|job| job.snapshot.target.id == target.id && job.snapshot.stage.is_active())
                {
                    return Err(format!("an update is already running for {}", target.label));
                }
            }
            for target in targets {
                let ip: IpAddr = target.host.parse().expect("validated IP address");
                state.next_job += 1;
                let job_id: Box<str> = format!("ota-{}", state.next_job).into();
                let snapshot = FirmwareJobSnapshot {
                    id: job_id.clone(),
                    target: FirmwareTargetInfo {
                        id: target.id.clone(),
                        label: target.label.clone(),
                        board_id: target.board_id.clone(),
                        current_version: None,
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
                to_spawn.push((
                    job_id,
                    target.label,
                    SocketAddr::new(ip, target.port),
                    Arc::clone(&image),
                ));
            }
        }
        for (job_id, label, addr, image) in to_spawn {
            self.spawn_ota_worker(job_id, label, addr, image, Arc::clone(logs));
        }
        Ok(self.jobs())
    }

    /// Replaces a failed OTA job with a fresh attempt if no job is active for that target.
    pub fn retry(
        &self,
        job_id: &str,
        logs: &Arc<ServerLogBuffer>,
    ) -> Result<Vec<FirmwareJobSnapshot>, String> {
        if self.stopping.load(Ordering::Relaxed) {
            return Err("server is shutting down".into());
        }
        let (new_job_id, label, addr, image) = {
            let mut state = self.state.lock().expect("firmware manager lock poisoned");
            state.workers.retain(|handle| !handle.is_finished());
            let Some(pos) = state.jobs.iter().position(|job| job.snapshot.id.as_ref() == job_id)
            else {
                return Err(format!("unknown firmware job: {job_id}"));
            };
            if !matches!(state.jobs[pos].snapshot.stage, FirmwareTransferStage::Failed { .. }) {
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
            // Validate artifact and address before removing the failed job record.
            let Some(artifact) = state.artifacts.get(&state.jobs[pos].artifact_id) else {
                return Err("the firmware image is no longer staged; choose the file again".into());
            };
            let image = Arc::clone(&artifact.bytes);
            let ip: IpAddr = state.jobs[pos]
                .host
                .parse()
                .map_err(|_| format!("invalid OTA IP address: {}", state.jobs[pos].host))?;
            let prev = state.jobs.remove(pos);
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
            (next_id, label, SocketAddr::new(ip, prev.port), image)
        };
        self.spawn_ota_worker(new_job_id, label, addr, image, Arc::clone(logs));
        Ok(self.jobs())
    }

    fn spawn_ota_worker(
        &self,
        job_id: Box<str>,
        label: Box<str>,
        addr: SocketAddr,
        image: Arc<[u8]>,
        logs: Arc<ServerLogBuffer>,
    ) {
        let state = Arc::clone(&self.state);
        let worker_name = format!("slimevr-ota-{job_id}");
        let worker_job_id = job_id.clone();
        let result = thread::Builder::new().name(worker_name).spawn(move || {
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
                    set_stage(&state, &worker_job_id, FirmwareTransferStage::Complete);
                    logs.info("firmware", format!("OTA upload completed for {label} ({addr})"));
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
    use std::time::{Duration, Instant};

    #[test]
    fn loopback_ota_enqueue_completes_and_enforces_single_active_job() {
        let payload = vec![0x5Au8; 1536];
        let udp = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        udp.set_read_timeout(Some(Duration::from_secs(3))).unwrap();
        let port = udp.local_addr().unwrap().port();
        let expected = payload.clone();
        let mock = thread::spawn(move || {
            let mut buf = [0u8; 128];
            let (len, peer) = udp.recv_from(&mut buf).unwrap();
            let invite = std::str::from_utf8(&buf[..len]).unwrap();
            let tcp_port: u16 = invite.split_ascii_whitespace().nth(1).unwrap().parse().unwrap();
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
        let target = FirmwareOtaTarget {
            id: "AA:BB:CC:DD:EE:FF".into(),
            label: "Tracker 1".into(),
            host: "127.0.0.1".into(),
            port,
            board_id: Some("BOARD_SLIMEVR".into()),
        };
        let jobs = manager
            .enqueue_ota(vec![target], &staged.artifact_id, "tracker.bin".into(), &logs)
            .unwrap();
        assert_eq!(jobs.len(), 1);
        let deadline = Instant::now() + Duration::from_secs(4);
        loop {
            let current = manager.jobs();
            if current[0].stage == FirmwareTransferStage::Complete {
                break;
            }
            assert!(
                Instant::now() < deadline,
                "OTA job timed out: {:?}",
                current[0].stage
            );
            thread::sleep(Duration::from_millis(15));
        }
        mock.join().unwrap();
        assert!(logs.snapshot().iter().any(|l| l.message.contains("completed")));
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
            let tcp_port: u16 = invite.split_ascii_whitespace().nth(1).unwrap().parse().unwrap();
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
        let jobs = manager
            .enqueue_ota(
                vec![FirmwareOtaTarget {
                    id: "11:22:33:44:55:66".into(),
                    label: "Tracker 2".into(),
                    host: "127.0.0.1".into(),
                    port,
                    board_id: None,
                }],
                &staged.artifact_id,
                "mini.bin".into(),
                &logs,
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

        let retried = manager.retry(&first_id, &logs).unwrap();
        assert_ne!(retried[0].id, first_id);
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
}
