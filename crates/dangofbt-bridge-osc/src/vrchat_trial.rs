//! Session-only VRChat binding experiment. Samples are taken at the OSC encoder,
//! never from a second read of the pose pool.

use std::io;
use std::net::SocketAddr;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver, SyncSender};

use dangofbt_domain::{
    BONE_COUNT, BindingOffset, Point, PoseFrame, PoseTime, Revision, WorldSpace,
};
use dangofbt_protocol::osc::vrchat::TRACKER_COUNT;

use crate::pose::encode_vrchat;

pub type Offsets = [BindingOffset; TRACKER_COUNT];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HeadPosition {
    Off,
    Pulse,
    Continuous,
}

#[derive(Debug, Clone, Copy)]
pub struct TrialPoint {
    pub original: Point<WorldSpace>,
    pub output: Point<WorldSpace>,
}

#[derive(Debug)]
pub struct Sample {
    pub sequence: u64,
    pub solved_at: PoseTime,
    pub topology: Revision,
    pub candidate: bool,
    pub head_position: bool,
    pub points: [Option<TrialPoint>; TRACKER_COUNT],
}

#[derive(Debug)]
pub struct Transmission {
    pub sample: Sample,
    pub sent_ms: f64,
    pub target: SocketAddr,
}

/// Appends one real OSC bundle. `None` keeps the physical points for calibration A.
pub fn encode_sample(
    frame: &PoseFrame,
    routes: &[u8; BONE_COUNT],
    offsets: Option<&Offsets>,
    head_position: bool,
    out: &mut Vec<u8>,
) -> io::Result<Sample> {
    let mut points = [None; TRACKER_COUNT];
    encode_vrchat(
        frame,
        routes,
        head_position,
        |slot, bone| {
            let output = offsets.map_or(bone.tail, |values| values[slot].position(bone));
            points[slot] = Some(TrialPoint {
                original: bone.tail,
                output,
            });
            output
        },
        out,
    )?;
    Ok(Sample {
        sequence: frame.sequence,
        solved_at: frame.solved_at,
        topology: frame.topology_revision,
        candidate: offsets.is_some(),
        head_position,
        points,
    })
}

#[derive(Debug)]
pub struct Trial {
    offsets: Offsets,
    active: AtomicBool,
    head: HeadPosition,
    pulse: AtomicBool,
    samples: SyncSender<Transmission>,
    dropped: AtomicU64,
}

impl Trial {
    /// Starts on the physical baseline. Drain the receiver off the OSC thread.
    pub fn new(offsets: Offsets, head: HeadPosition) -> (Arc<Self>, Receiver<Transmission>) {
        let (samples, receiver) = mpsc::sync_channel(128);
        let trial = Self {
            offsets,
            active: AtomicBool::new(false),
            head,
            pulse: AtomicBool::new(false),
            samples,
            dropped: AtomicU64::new(0),
        };
        (Arc::new(trial), receiver)
    }

    pub fn use_candidate(&self, active: bool) {
        self.active.store(active, Ordering::Relaxed);
    }

    /// Requests one physical neck position on the next successful send in pulse mode.
    pub fn pulse_head_position(&self) {
        self.pulse.store(true, Ordering::Relaxed);
    }

    pub fn dropped_samples(&self) -> u64 {
        self.dropped.load(Ordering::Relaxed)
    }

    pub(crate) fn encode(
        &self,
        frame: &PoseFrame,
        routes: &[u8; BONE_COUNT],
        out: &mut Vec<u8>,
    ) -> io::Result<Sample> {
        let head_position = match self.head {
            HeadPosition::Off => false,
            HeadPosition::Pulse => self.pulse.load(Ordering::Relaxed),
            HeadPosition::Continuous => true,
        };
        let offsets = self.active.load(Ordering::Relaxed).then_some(&self.offsets);
        encode_sample(frame, routes, offsets, head_position, out)
    }

    pub(crate) fn sent(&self, sample: Sample, sent_ms: f64, target: SocketAddr) {
        if self.head == HeadPosition::Pulse && sample.head_position {
            self.pulse.store(false, Ordering::Relaxed);
        }
        if self
            .samples
            .try_send(Transmission {
                sample,
                sent_ms,
                target,
            })
            .is_err()
        {
            self.dropped.fetch_add(1, Ordering::Relaxed);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use dangofbt_domain::{
        BoneState, Metres, MonoTime, ProfileEpoch, ROUTE_VMC, ROUTE_VRCHAT, Rotation,
    };
    use dangofbt_protocol::osc::{self, OscPacket, vrchat};

    use super::*;

    #[test]
    fn vrchat_binding_trial_preserves_physical_and_neutral_packets_for_each_tracker_set() {
        let frame = PoseFrame {
            sequence: 29,
            profile_epoch: ProfileEpoch(3),
            topology_revision: Revision(8),
            solved_at: PoseTime(MonoTime::from_elapsed(Duration::from_millis(64))),
            bones: [BoneState::new(
                Point::ORIGIN,
                Point::new(0.2, 0.4, -0.1),
                Rotation::IDENTITY,
            ); BONE_COUNT],
            head_position: None,
        };
        let offsets = [BindingOffset {
            up: Metres(0.04),
            forward: Metres(-0.01),
        }; vrchat::TRACKER_COUNT];
        for count in [0, 3, 5, 6, 8] {
            let mut routes = [ROUTE_VMC; BONE_COUNT];
            for bone in vrchat::tracker_bones().take(count) {
                routes[bone.index()] |= ROUTE_VRCHAT;
            }
            let mut original = Vec::new();
            encode_vrchat(&frame, &routes, true, |_, bone| bone.tail, &mut original).unwrap();
            for candidate in [None, Some(&Offsets::default())] {
                let mut bytes = Vec::new();
                let sample = encode_sample(&frame, &routes, candidate, true, &mut bytes).unwrap();
                assert_eq!(bytes, original);
                assert_eq!(sample.points.iter().flatten().count(), count);
            }
            let mut bytes = Vec::new();
            let sample = encode_sample(&frame, &routes, Some(&offsets), false, &mut bytes).unwrap();
            if count == 0 {
                assert!(bytes.is_empty());
                continue;
            }
            let OscPacket::Bundle(bundle) = osc::decode(&bytes).unwrap() else {
                panic!()
            };
            assert_eq!(bundle.contents.len(), count * 2);
            for (index, point) in sample.points.iter().enumerate() {
                assert_eq!(point.is_some(), index < count);
                if let Some(point) = point {
                    assert_eq!(point.original, Point::new(0.2, 0.4, -0.1));
                    assert!(point.output.distance(Point::new(0.2, 0.44, -0.09)) < 1e-6);
                }
            }
        }
    }
}
