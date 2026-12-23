//! Process-wide replay frame mailbox shared between the motion replay session
//! (`ext/dangofbt-native`) and 3D replay viewports (`ext/dangofbt-viewport-nshm`).

use std::sync::{Arc, Mutex, Weak};

use dangofbt_viewport::StagedSkeletonPose;
use dangofbt_viewport::camera::OrbitCamera;

use crate::viewport_presenter::{GameInputs, ViewportPresenter};

/// A decoded replay skeleton pose paired with its side-channel game inputs.
pub type ReplayFrame = (StagedSkeletonPose, GameInputs);

/// Primary view's presented replay frame and orbit camera synced to follower A/B views.
#[derive(Debug, Clone)]
pub struct ReplayView {
    pub frame: ReplayFrame,
    pub camera: OrbitCamera,
}

/// Shared replay pose and primary-view presentation slot owned by the active motion session.
#[derive(Debug, Default)]
pub struct Mailbox {
    pose: Option<ReplayFrame>,
    presented: Option<ReplayView>,
}

impl Mailbox {
    /// Creates an empty replay mailbox.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Publishes the latest decoded replay frame without disturbing the primary view's snapshot.
    pub fn set_pose(&mut self, pose: Option<ReplayFrame>) {
        self.pose = pose;
    }

    /// Publishes the primary view's presented frame and camera for A/B follower views.
    pub fn set_presented(&mut self, presented: Option<ReplayView>) {
        self.presented = presented;
    }

    /// Clears both the decoded frame and primary-view presentation snapshot.
    pub fn clear(&mut self) {
        self.pose = None;
        self.presented = None;
    }

    /// Returns the frame to display for either the primary view (`follower == None`) or a
    /// synchronized follower view (`follower == Some(camera)`), updating `camera` when it differs.
    pub fn frame(
        &self,
        follower: Option<&mut OrbitCamera>,
        changed: &mut bool,
    ) -> Option<&ReplayFrame> {
        let Some(camera) = follower else {
            return self.pose.as_ref();
        };
        let view = self.presented.as_ref()?;
        if *camera != view.camera {
            camera.clone_from(&view.camera);
            *changed = true;
        }
        Some(&view.frame)
    }
}

// A surface may outlive the window that opened the file. It must not own the player.
static ACTIVE: Mutex<Weak<Mutex<Mailbox>>> = Mutex::new(Weak::new());

/// Publishes `mailbox` as the active process-wide replay mailbox via a weak reference.
pub fn set_active(mailbox: &Arc<Mutex<Mailbox>>) {
    *ACTIVE.lock().expect("active replay mailbox lock poisoned") = Arc::downgrade(mailbox);
}

/// Stages the current replay frame onto `presenter`, syncing `inputs` and an optional follower camera.
pub fn refresh_replay(
    presenter: &mut ViewportPresenter,
    inputs: &mut GameInputs,
    follower: Option<&mut OrbitCamera>,
) -> bool {
    let active = ACTIVE
        .lock()
        .expect("active replay mailbox lock poisoned")
        .upgrade();
    let state = active
        .as_ref()
        .map(|mail| mail.lock().expect("replay mailbox lock poisoned"));
    let mut changed = false;
    let frame = state.as_ref().and_then(|s| s.frame(follower, &mut changed));
    let next = frame.map_or_else(GameInputs::default, |(_, inputs)| *inputs);
    changed |= *inputs != next;
    *inputs = next;
    presenter.stage_replay(frame.map(|(pose, _)| pose)) || changed
}

/// Shares view A's frozen camera and presented solve so view B renders the exact same frame
/// even if background decoding advances between surface draws.
pub fn share_replay(pose: Option<&StagedSkeletonPose>, inputs: GameInputs, camera: &OrbitCamera) {
    let active = ACTIVE
        .lock()
        .expect("active replay mailbox lock poisoned")
        .upgrade();
    if let Some(mail) = active {
        mail.lock()
            .expect("replay mailbox lock poisoned")
            .set_presented(pose.map(|pose| ReplayView {
                frame: (*pose, inputs),
                camera: camera.clone(),
            }));
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use dangofbt_viewport::{CameraPreset, guide::GuideMotion};

    use super::*;

    #[test]
    fn second_view_joins_the_panned_camera_and_displayed_solve_not_the_next_decode() {
        let first = GuideMotion::Step.sample(0.0);
        let next = GuideMotion::Step.sample(0.25);
        let mut camera = OrbitCamera::new(CameraPreset::DesktopSidebar, 1.7);
        let mut follower = camera.clone();
        camera.follow_pose(&first, Duration::ZERO);
        camera.on_pan(25.0, 30.0, 400.0);
        let mut inputs = GameInputs::default();
        inputs.support[0].knee = 0.8;
        let mut mail = Mailbox {
            pose: Some((next, GameInputs::default())),
            presented: Some(ReplayView {
                frame: (first, inputs),
                camera: camera.clone(),
            }),
        };
        let mut changed = false;
        let (pose, paired) = mail.frame(Some(&mut follower), &mut changed).unwrap();
        assert!(changed);
        assert_eq!(follower, camera);
        assert_eq!(pose.bones, first.bones);
        assert_eq!(paired.support[0].knee, 0.8);
        assert_eq!(mail.frame(None, &mut changed).unwrap().0.bones, next.bones);
        mail.clear();
        assert!(mail.frame(Some(&mut follower), &mut changed).is_none());
    }

    #[test]
    fn active_mailbox_syncs_primary_and_follower_and_releases_on_drop() {
        let first = GuideMotion::Step.sample(0.0);
        let next = GuideMotion::Step.sample(0.25);
        let mut camera = OrbitCamera::new(CameraPreset::DesktopSidebar, 1.7);
        camera.on_pan(12.0, -8.0, 300.0);

        let mailbox = Arc::new(Mutex::new(Mailbox::new()));
        set_active(&mailbox);
        let mut inputs_a = GameInputs::default();
        inputs_a.support[1].foot = 1.0;
        mailbox.lock().unwrap().set_pose(Some((first, inputs_a)));

        let mut presenter_a = ViewportPresenter::default();
        let mut staged_a = GameInputs::default();
        assert!(refresh_replay(&mut presenter_a, &mut staged_a, None));
        assert_eq!(staged_a.support[1].foot, 1.0);

        share_replay(presenter_a.latest_staged_pose(), staged_a, &camera);
        mailbox
            .lock()
            .unwrap()
            .set_pose(Some((next, GameInputs::default())));

        let mut presenter_b = ViewportPresenter::default();
        let mut staged_b = GameInputs::default();
        let mut follower = OrbitCamera::new(CameraPreset::DesktopSidebar, 1.7);
        assert!(refresh_replay(
            &mut presenter_b,
            &mut staged_b,
            Some(&mut follower)
        ));
        assert_eq!(follower, camera);
        assert_eq!(presenter_b.latest_staged_pose().unwrap().bones, first.bones);
        assert_eq!(staged_b.support[1].foot, 1.0);

        drop(mailbox);
        assert!(refresh_replay(&mut presenter_a, &mut staged_a, None));
        assert!(presenter_a.latest_staged_pose().is_none());
    }
}
