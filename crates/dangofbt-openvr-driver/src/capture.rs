//! Observation-only pre-coalesced native controller callback capture (§8.5.1).

use std::fs::File;
use std::io::{self, BufWriter, Write};
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, SyncSender};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use dangofbt_protocol::solarxr::{DriverArmAnchorPose, SkeletonSyncMeta};

use crate::fallback::{ControllerCandidate, NativePoseSample};

pub const CAPTURE_PATH_ENV: &str = "DANGOFBT_FALLBACK_CAPTURE_PATH";
const FLUSH_INTERVAL: Duration = Duration::from_millis(250);

#[derive(Debug, Default)]
pub(crate) struct CaptureBindings {
    last: Option<Vec<ControllerCandidate>>,
    revision: u64,
}

impl CaptureBindings {
    pub(crate) fn update(
        &mut self,
        recorder: &ObservationRecorder,
        at_ns: u64,
        candidates: Vec<ControllerCandidate>,
    ) {
        if self.last.as_ref() == Some(&candidates) {
            return;
        }
        // Match FallbackEngine: a connectivity change alone does not rebind a controller.
        fn identity(list: &[ControllerCandidate]) -> [Option<(u32, &str)>; 2] {
            let mut ids = [None; 2];
            for c in list {
                if let Some(slot) = ids.get_mut(c.side) {
                    *slot = Some((c.device_index, c.serial.as_str()));
                }
            }
            ids
        }
        if identity(self.last.as_deref().unwrap_or_default()) != identity(&candidates) {
            self.revision = self.revision.wrapping_add(1).max(1);
        }
        recorder.record_session_meta(at_ns, self.revision, &candidates);
        self.last = Some(candidates);
    }
}

#[allow(
    clippy::large_enum_variant,
    reason = "Keep frequent native callbacks inline to avoid per-pose allocation"
)]
enum CaptureEvent {
    Candidates {
        at_ns: u64,
        binding_revision: u64,
        candidates: Vec<ControllerCandidate>,
    },
    Native {
        sample: NativePoseSample,
        is_deactivation_synthetic: bool,
        dropped_total: u64,
        mailbox_dropped_total: u64,
    },
    Arm {
        rx_ns: u64,
        sync: Option<SkeletonSyncMeta>,
        arm: DriverArmAnchorPose,
    },
}

#[derive(Debug)]
pub struct ObservationRecorder {
    sender: Option<SyncSender<CaptureEvent>>,
    writer: Option<JoinHandle<io::Result<()>>>,
    dropped_total: AtomicU64,
    mailbox_dropped_total: AtomicU64,
}

impl ObservationRecorder {
    #[must_use]
    pub fn from_env() -> Option<Self> {
        let path = std::env::var_os(CAPTURE_PATH_ENV)
            .filter(|path| !path.is_empty())
            .or_else(|| std::env::var_os("SLIMEVR_FALLBACK_CAPTURE_PATH"))?;
        Self::open(path).ok()
    }

    pub fn open(path: impl AsRef<Path>) -> io::Result<Self> {
        let file = File::create(path)?;
        let (sender, receiver) = mpsc::sync_channel(2048);
        let writer = thread::Builder::new()
            .name("dangofbt-fb-capture".into())
            .spawn(move || write_events(file, receiver))?;
        Ok(Self {
            sender: Some(sender),
            writer: Some(writer),
            dropped_total: AtomicU64::new(0),
            mailbox_dropped_total: AtomicU64::new(0),
        })
    }

    fn record(&self, event: CaptureEvent) {
        if let Some(sender) = &self.sender
            && sender.try_send(event).is_err()
        {
            self.dropped_total.fetch_add(1, Ordering::Relaxed);
        }
    }

    #[must_use]
    pub fn dropped_count(&self) -> u64 {
        self.dropped_total.load(Ordering::Relaxed)
    }

    pub fn record_session_meta(
        &self,
        at_ns: u64,
        binding_revision: u64,
        candidates: &[ControllerCandidate],
    ) {
        self.record(CaptureEvent::Candidates {
            at_ns,
            binding_revision,
            candidates: candidates.to_vec(),
        });
    }

    pub fn record_native_callback(
        &self,
        sample: NativePoseSample,
        is_deactivation_synthetic: bool,
        mailbox_full: bool,
    ) {
        if mailbox_full {
            self.mailbox_dropped_total.fetch_add(1, Ordering::Relaxed);
        }
        self.record(CaptureEvent::Native {
            sample,
            is_deactivation_synthetic,
            dropped_total: self.dropped_count(),
            mailbox_dropped_total: self.mailbox_dropped_total.load(Ordering::Relaxed),
        });
    }

    pub fn record_arm_anchor(
        &self,
        rx_ns: u64,
        sync: Option<SkeletonSyncMeta>,
        arm: DriverArmAnchorPose,
    ) {
        self.record(CaptureEvent::Arm { rx_ns, sync, arm });
    }

    pub fn shutdown(&mut self) -> io::Result<()> {
        self.sender.take();
        if let Some(writer) = self.writer.take() {
            writer
                .join()
                .map_err(|_| io::Error::other("capture writer panicked"))??;
        }
        Ok(())
    }
}

impl Drop for ObservationRecorder {
    fn drop(&mut self) {
        let _ = self.shutdown();
    }
}

fn write_events(file: File, receiver: Receiver<CaptureEvent>) -> io::Result<()> {
    let mut out = BufWriter::new(file);
    let mut deadline = Instant::now() + FLUSH_INTERVAL;
    loop {
        match receiver.recv_timeout(deadline.saturating_duration_since(Instant::now())) {
            Ok(event) => event.write_line(&mut out)?,
            Err(RecvTimeoutError::Disconnected) => return out.flush(),
            Err(RecvTimeoutError::Timeout) => {}
        }
        if Instant::now() >= deadline {
            out.flush()?;
            deadline = Instant::now() + FLUSH_INTERVAL;
        }
    }
}

fn string(out: &mut impl Write, value: &str) -> io::Result<()> {
    out.write_all(b"\"")?;
    for ch in value.chars() {
        match ch {
            '"' | '\\' => write!(out, "\\{ch}")?,
            '\0'..='\x1f' => write!(out, "\\u{:04x}", ch as u32)?,
            _ => write!(out, "{ch}")?,
        }
    }
    out.write_all(b"\"")
}

fn number(
    out: &mut impl Write,
    value: impl Into<f64> + std::fmt::Display + Copy,
) -> io::Result<()> {
    if value.into().is_finite() {
        write!(out, "{value}")
    } else {
        out.write_all(b"null")
    }
}

fn array(
    out: &mut impl Write,
    key: &str,
    values: &[impl Into<f64> + std::fmt::Display + Copy],
) -> io::Result<()> {
    write!(out, ",\"{key}\":[")?;
    for (i, &value) in values.iter().enumerate() {
        if i != 0 {
            out.write_all(b",")?;
        }
        number(out, value)?;
    }
    out.write_all(b"]")
}

impl CaptureEvent {
    fn write_line(self, out: &mut impl Write) -> io::Result<()> {
        match self {
            Self::Candidates {
                at_ns,
                binding_revision,
                candidates,
            } => {
                write!(
                    out,
                    r#"{{"kind":"candidates","at_ns":{at_ns},"binding_revision":{binding_revision},"candidates":["#
                )?;
                for (i, c) in candidates.iter().enumerate() {
                    if i != 0 {
                        out.write_all(b",")?;
                    }
                    write!(
                        out,
                        r#"{{"side":{},"device_index":{},"connected":{},"serial":"#,
                        c.side, c.device_index, c.connected
                    )?;
                    string(out, &c.serial)?;
                    out.write_all(b"}")?;
                }
                out.write_all(b"]")?;
            }
            Self::Native {
                sample,
                is_deactivation_synthetic,
                dropped_total,
                mailbox_dropped_total,
            } => {
                let p = sample.pose;
                write!(
                    out,
                    r#"{{"kind":"native_callback","rx_ns":{},"seq":{},"device_index":{},"is_deactivation_synthetic":{is_deactivation_synthetic},"dropped_total":{dropped_total},"mailbox_dropped_total":{mailbox_dropped_total},"pose_time_offset":"#,
                    sample.rx_ns, sample.seq, sample.device_index
                )?;
                number(out, p.pose_time_offset)?;
                write!(
                    out,
                    r#", "tracking_result":{},"device_is_connected":{},"pose_is_valid":{},"will_drift_in_yaw":{},"should_apply_head_model":{}"#,
                    p.tracking_result,
                    p.device_is_connected,
                    p.pose_is_valid,
                    p.will_drift_in_yaw,
                    p.should_apply_head_model
                )?;
                array(out, "pos", &p.pos)?;
                array(out, "rot_wxyz", &p.rot_wxyz)?;
                array(out, "vel", &p.vel)?;
                array(out, "acc", &p.acc)?;
                array(out, "ang_vel", &p.ang_vel)?;
                array(out, "ang_acc", &p.ang_acc)?;
                array(out, "w_pos", &p.world_from_driver_pos)?;
                array(out, "w_rot_wxyz", &p.world_from_driver_rot_wxyz)?;
                array(out, "h_pos", &p.driver_from_head_pos)?;
                array(out, "h_rot_wxyz", &p.driver_from_head_rot_wxyz)?;
            }
            Self::Arm { rx_ns, sync, arm } => {
                let a = arm.anchor;
                write!(out, r#"{{"kind":"arm_anchor","rx_ns":{rx_ns},"#)?;
                if let Some(s) = sync {
                    write!(
                        out,
                        r#""solved_at_ns":{},"pose_sequence":{},"#,
                        s.solved_at_ns, s.pose_sequence
                    )?;
                } else {
                    out.write_all(br#""solved_at_ns":null,"pose_sequence":null,"#)?;
                }
                write!(
                    out,
                    r#""side":{},"direct_obs_mask":{},"max_arm_obs_age_ms":{}"#,
                    arm.side, a.direct_obs_mask, a.max_arm_obs_age_ms
                )?;
                array(out, "shoulder_pos", &a.shoulder_pos)?;
                array(out, "elbow_pos", &a.elbow_pos)?;
                array(out, "wrist_pos", &a.wrist_pos)?;
                array(out, "upper_arm_rot_xyzw", &a.upper_arm_rot_xyzw)?;
                array(out, "lower_arm_rot_xyzw", &a.lower_arm_rot_xyzw)?;
                out.write_all(br#", "upper_arm_length_m":"#)?;
                number(out, a.upper_arm_length_m)?;
                out.write_all(br#", "lower_arm_length_m":"#)?;
                number(out, a.lower_arm_length_m)?;
            }
        }
        out.write_all(b"}\n")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fallback::tests::native;

    #[test]
    fn capture_full_queue_counts_loss_separately_from_mailbox_eviction() {
        let (sender, receiver) = mpsc::sync_channel(1);
        let recorder = ObservationRecorder {
            sender: Some(sender),
            writer: None,
            dropped_total: AtomicU64::new(0),
            mailbox_dropped_total: AtomicU64::new(0),
        };
        recorder.record_native_callback(native(1, 11), false, false);
        recorder.record_native_callback(native(2, 12), false, true);
        recorder.record_native_callback(native(3, 13), true, false);
        assert_eq!(recorder.dropped_count(), 2);
        receiver.try_recv().expect("first event");
        let mut sample = native(4, 14);
        sample.pose.pos = [1.0, f64::NAN, f64::INFINITY];
        recorder.record_native_callback(sample, false, false);
        let mut bytes = Vec::new();
        receiver
            .try_recv()
            .expect("after overflow")
            .write_line(&mut bytes)
            .expect("serialize");
        let line = String::from_utf8(bytes).expect("JSONL");
        assert!(line.contains(r#""dropped_total":2,"mailbox_dropped_total":1"#));
        assert!(line.contains(r#""pos":[1,null,null]"#));
    }

    #[test]
    fn capture_anchor_preserves_sync_and_sensor_order() {
        let event = CaptureEvent::Arm {
            rx_ns: 7,
            sync: Some(SkeletonSyncMeta {
                pose_sequence: 42,
                calibration_generation: 1,
                solved_at_ns: 5,
                fallback_revision: 1,
            }),
            arm: DriverArmAnchorPose {
                side: 1,
                anchor: dangofbt_domain::FallbackArmAnchor {
                    upper_arm_rot_xyzw: [1.0, 2.0, 3.0, 4.0],
                    lower_arm_length_m: f32::NAN,
                    ..Default::default()
                },
            },
        };
        let mut bytes = Vec::new();
        event.write_line(&mut bytes).expect("serialize");
        let line = String::from_utf8(bytes).expect("JSONL");
        assert!(line.contains(r#""rx_ns":7,"solved_at_ns":5,"pose_sequence":42,"side":1"#));
        assert!(line.contains(r#""upper_arm_rot_xyzw":[1,2,3,4]"#));
        assert!(line.ends_with("\"lower_arm_length_m\":null}\n"));
    }
}
