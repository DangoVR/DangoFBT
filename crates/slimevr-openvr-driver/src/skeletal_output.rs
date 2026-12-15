use slimevr_domain::Bone;
use slimevr_protocol::solarxr::DriverBonePose;

use crate::core::{DriverPose, TRACKING_RESULT_RUNNING_OK};
use crate::hand_skeleton::{HandSkeleton, hand_skeleton};
use crate::math::{UniverseTranslation, quat_normalize};

pub(crate) const HANDS: [Bone; 2] = [Bone::LeftHand, Bone::RightHand];

#[derive(Debug)]
pub(crate) struct HandFrame {
    pub(crate) pose: DriverPose,
    pub(crate) bones: HandSkeleton,
}

impl HandFrame {
    fn new(
        hand: Bone,
        bones: &[DriverBonePose],
        universe: Option<UniverseTranslation>,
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
        })
    }
}

#[derive(Debug, Default)]
pub(crate) struct HandOutput {
    pending: Option<HandFrame>,
    connected: bool,
    disconnect: bool,
}

impl HandOutput {
    pub(crate) fn connected(&self) -> bool {
        self.connected
    }

    pub(crate) fn needs_frame(&self) -> bool {
        self.connected || self.pending.is_some()
    }

    pub(crate) fn stage(
        &mut self,
        hand: Bone,
        bones: &[DriverBonePose],
        universe: Option<UniverseTranslation>,
    ) {
        self.pending = HandFrame::new(hand, bones, universe);
        self.disconnect = self.pending.is_none() && self.connected;
    }

    pub(crate) fn withdraw(&mut self) {
        self.pending = None;
        self.disconnect = self.connected;
    }

    /// Outer None skips unchanged frames. Inner None disconnects a published hand.
    pub(crate) fn take_update(&mut self, blocked: bool) -> Option<Option<HandFrame>> {
        if blocked {
            self.withdraw();
        }
        if self.disconnect {
            self.connected = false;
            self.disconnect = false;
            return Some(None);
        }
        let frame = self.pending.take()?;
        self.connected = true;
        Some(Some(frame))
    }
}
