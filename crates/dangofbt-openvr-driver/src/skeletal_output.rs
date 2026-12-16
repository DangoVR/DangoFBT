use std::time::{Duration, Instant};

use dangofbt_domain::Bone;
use dangofbt_protocol::solarxr::DriverBonePose;

use crate::core::{DriverPose, TRACKING_RESULT_RUNNING_OK};
use crate::hand_skeleton::{HandSkeleton, hand_skeleton};
use crate::math::{UniverseTranslation, quat_normalize};

pub(crate) const HANDS: [Bone; 2] = [Bone::LeftHand, Bone::RightHand];

const HAND_TIMEOUT: Duration = Duration::from_millis(200);

#[derive(Debug, Clone, Copy)]
pub struct HandFrame {
    pub pose: DriverPose,
    pub bones: HandSkeleton,
    /// Three bits per digit from thumb to little finger, plus the wrist in bit 15.
    pub coverage: u16,
    /// Only the selected controller's skeleton is writable. None selects a virtual hand.
    pub controller_index: Option<u32>,
}

impl HandFrame {
    fn new(
        hand: Bone,
        bones: &[DriverBonePose],
        universe: Option<UniverseTranslation>,
        coverage: u16,
    ) -> Option<Self> {
        let wrist = bones.iter().find(|b| b.bone == hand)?;
        let [x, y, z, w] = wrist.rotation?;
        // The skeleton root is the wrist, not the legacy tracker's palm tip.
        let mut pose = DriverPose {
            pos: wrist.head?.map(f64::from),
            rot_wxyz: quat_normalize([w, x, y, z].map(f64::from))?,
            pose_is_valid: true,
            device_is_connected: true,
            tracking_result: TRACKING_RESULT_RUNNING_OK,
            ..DriverPose::default()
        };
        if let Some(universe) = universe {
            (pose.world_from_driver_pos, pose.world_from_driver_rot_wxyz) =
                universe.world_from_driver();
        }
        Some(Self {
            pose,
            bones: hand_skeleton(hand, bones)?,
            coverage,
            controller_index: None,
        })
    }
}

#[derive(Debug, Default)]
pub(crate) struct HandOutput {
    latest: Option<(Instant, HandFrame)>,
    coverage: u16,
    connected: bool,
    dirty: bool,
}

impl HandOutput {
    pub(crate) fn connected(&self) -> bool {
        self.connected
    }

    pub(crate) fn needs_frame(&self) -> bool {
        self.connected || self.latest.is_some()
    }

    pub(crate) fn has_measured_fingers(&self) -> bool {
        self.coverage & 0x7fff != 0
    }

    pub(crate) fn set_coverage(&mut self, coverage: u16) {
        if self.coverage != coverage {
            // A newly measured joint must not promote a cached estimate to a real sample.
            self.withdraw();
            self.coverage = coverage;
        }
    }

    pub(crate) fn stage(
        &mut self,
        hand: Bone,
        bones: &[DriverBonePose],
        universe: Option<UniverseTranslation>,
    ) {
        self.latest = HandFrame::new(hand, bones, universe, self.coverage)
            .map(|frame| (Instant::now(), frame));
        self.dirty = true;
    }

    pub(crate) fn withdraw(&mut self) {
        self.latest = None;
    }

    /// Outer None skips unchanged frames. Inner None restores native input or disconnects the hand.
    pub(crate) fn take_update(
        &mut self,
        controller_index: Option<u32>,
        fallback: bool,
        now: Instant,
    ) -> Option<Option<HandFrame>> {
        if self
            .latest
            .as_ref()
            .is_some_and(|(at, _)| now.saturating_duration_since(*at) >= HAND_TIMEOUT)
        {
            self.withdraw();
        }
        let allowed = if controller_index.is_some() {
            self.has_measured_fingers()
        } else {
            !fallback || self.has_measured_fingers() && self.coverage & 0x8000 != 0
        };
        if allowed && let Some((_, frame)) = &mut self.latest {
            if !self.dirty && self.connected && frame.controller_index == controller_index {
                return None;
            }
            frame.controller_index = controller_index;
            self.connected = true;
            self.dirty = false;
            return Some(Some(*frame));
        }
        std::mem::take(&mut self.connected).then_some(None)
    }
}
