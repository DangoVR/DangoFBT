use std::time::{Duration, Instant};

use dangofbt_domain::{
    ActiveStatus, AutoBoneCommand, Bone, BoneRegion, Command, GlovePhase, ProfileEpoch, ResetKind,
    Revision,
};
use dangofbt_host::{AutoBonePhase, CalibrationStatusSnapshot, EngineHandle};
use dangofbt_solver::ResetLifecycle;
use dangofbt_state::{OverviewSnapshot, TrackerSummary};

use super::{Action, actions::apply};
use crate::nsh_exports::guidance::Measurement;

mod panels;
#[cfg(test)]
mod tests;

#[derive(Default)]
pub(super) struct MenuState(Page);

#[derive(Clone, Copy, Default)]
enum Page {
    #[default]
    Home,
    Devices(DevicePage),
    Calibrate,
    Resets,
    Preflight(Task, ProfileEpoch),
    Countdown(Task, ProfileEpoch, Instant),
    Applied(ProfileEpoch, Option<Revision>, Instant),
    Feedback(&'static str, &'static str),
}

#[derive(Clone, Copy)]
struct DevicePage {
    index: usize,
    signal: Option<(dangofbt_domain::TrackerKey, i8)>,
}

impl DevicePage {
    fn at(overview: &OverviewSnapshot, index: usize) -> Page {
        let signal = overview
            .trackers
            .get(index)
            .and_then(|row| Some((row.key, row.rssi_dbm?)));
        Page::Devices(Self { index, signal })
    }
}

#[derive(Clone, Copy)]
enum Task {
    Full,
    Yaw,
    Guided,
    Height,
    AutoBone,
    Open,
    Fist,
}

fn busy(s: &CalibrationStatusSnapshot) -> bool {
    s.measurement_paused
        || s.step_mounting_lifecycle == ResetLifecycle::Running
        || Measurement::Height.running(s)
        || matches!(
            s.autobone.phase,
            AutoBonePhase::Recording | AutoBonePhase::Processing
        )
}

fn connected(row: &TrackerSummary) -> bool {
    row.status.active() == Some(ActiveStatus::Ok) && !row.fallback_active
}

fn has_glove(overview: &OverviewSnapshot) -> bool {
    let mut wrists = 0;
    let mut fingers = 0;
    for row in &overview.trackers {
        let Some(bone) = row.assigned_bone else {
            continue;
        };
        let side = match bone.region() {
            BoneRegion::LeftHand => 1,
            BoneRegion::RightHand => 2,
            _ => continue,
        };
        if !connected(row) || row.rotation_xyzw.is_none() {
            continue;
        }
        if matches!(bone, Bone::LeftHand | Bone::RightHand) {
            wrists |= side;
        } else {
            fingers |= side;
        }
        if wrists & fingers != 0 {
            return true;
        }
    }
    false
}

impl Task {
    fn title(self) -> &'static str {
        match self {
            Self::Full => "reset-full",
            Self::Yaw => "reset-yaw",
            Self::Guided => "overlay-guided",
            Self::Height => "overlay-height-calibration",
            Self::AutoBone => "calibration-proportions-autobone",
            Self::Open | Self::Fist => "glove_calibration-title",
        }
    }

    fn blocker(
        self,
        engine: &EngineHandle,
        overview: &OverviewSnapshot,
        s: &CalibrationStatusSnapshot,
    ) -> Option<&'static str> {
        if busy(s) {
            return Some("overlay-calibration-active");
        }
        if overview.tracking_paused {
            return Some("overlay-tracking-paused");
        }
        let ready = s.autobone.readiness;
        match self {
            Self::Full | Self::Yaw
                if !overview.trackers.iter().any(|row| {
                    connected(row) && row.assigned_bone.is_some() && row.rotation_xyzw.is_some()
                }) =>
            {
                Some("home-no_assigned_trackers-title")
            }
            Self::Guided
                if !engine
                    .persistent_snapshot()
                    .settings()
                    .step_mounting_algorithm()
                    .eq_ignore_ascii_case("enhanced") =>
            {
                Some("overlay-require-guided")
            }
            Self::Guided if !s.step_has_positional_head => {
                Some("mounting_method-step-needs_positional_head")
            }
            Self::Guided if !s.step_has_trackers => Some("home-no_assigned_trackers-title"),
            Self::Guided if s.step_mounting_needs_full => {
                Some("reset-error-mounting-need_full_reset")
            }
            Self::Height if !s.arm_from_controllers_available || !s.step_has_positional_head => {
                Some("calibration-height-devices_required")
            }
            Self::AutoBone if !ready.worker_available => {
                Some("calibration-autobone-unavailable_desc")
            }
            Self::AutoBone if ready.busy_other_calibration => {
                Some("calibration-autobone-readiness-busy")
            }
            Self::AutoBone if ready.paused => Some("calibration-autobone-readiness-paused"),
            Self::AutoBone if !ready.is_ready() => Some("calibration-autobone-readiness-not_ready"),
            Self::Open | Self::Fist if !has_glove(overview) => Some("glove_calibration-trackers"),
            _ => None,
        }
    }

    fn command(self, epoch: ProfileEpoch) -> Command {
        match self {
            Self::Full => Command::Reset(ResetKind::Full),
            Self::Yaw => Command::Reset(ResetKind::Yaw),
            Self::Guided => Command::Reset(ResetKind::MountingStep),
            Self::Height => Command::StartHeightCalibration,
            Self::AutoBone => Command::AutoBone(AutoBoneCommand::StartRecording {
                preserve_user_height: true,
                epoch,
            }),
            Self::Open => Command::CalibrateGlove {
                phase: GlovePhase::Open,
                epoch,
            },
            Self::Fist => Command::CalibrateGlove {
                phase: GlovePhase::Fist,
                epoch,
            },
        }
    }
}

impl MenuState {
    pub(super) fn home(&mut self) {
        self.0 = Page::Home;
    }

    pub(super) fn is_home(&self) -> bool {
        matches!(self.0, Page::Home)
    }

    pub(super) fn starts_measurement(&self, action: Action) -> bool {
        action == Action::Start
            && matches!(
                self.0,
                Page::Preflight(Task::Guided | Task::Height | Task::AutoBone, _)
            )
    }

    pub(super) fn confirmed(&self, engine: &EngineHandle, now: Instant) -> bool {
        let Page::Applied(epoch, target, since) = self.0 else {
            return false;
        };
        let overview = engine.overview_snapshot();
        overview.profile_epoch == epoch
            && target.is_none_or(|revision| overview.durable_revision >= revision)
            && now.saturating_duration_since(since) >= Duration::from_secs(1)
    }

    pub(super) fn counting_down(&self) -> bool {
        matches!(self.0, Page::Countdown(..))
    }

    pub(super) fn due(&self, now: Instant) -> bool {
        matches!(self.0, Page::Countdown(_, _, deadline) if now >= deadline)
    }

    pub(super) fn advance(
        &mut self,
        engine: &EngineHandle,
        s: &CalibrationStatusSnapshot,
        action: Option<Action>,
        now: Instant,
    ) -> bool {
        if action == Some(Action::Exit) {
            self.home();
            return false;
        }
        if action.is_none() && !self.due(now) {
            return true;
        }
        if self.counting_down() && action.is_some_and(|a| a != Action::Cancel) {
            return true;
        }
        let overview = engine.overview_snapshot();
        let epoch = overview.profile_epoch;
        let (task, expected) = match (self.0, action) {
            (Page::Countdown(task, epoch, _), None) => (task, epoch),
            (Page::Countdown(Task::Full | Task::Yaw, _, _), Some(Action::Cancel)) => {
                self.0 = Page::Resets;
                return true;
            }
            (Page::Countdown(task, epoch, _), Some(Action::Cancel)) => {
                self.0 = Page::Preflight(task, epoch);
                return true;
            }
            (Page::Preflight(task, epoch), Some(Action::Start))
                if self.starts_measurement(Action::Start) =>
            {
                (task, epoch)
            }
            (Page::Preflight(Task::Open, epoch), Some(Action::GloveOpen)) => (Task::Open, epoch),
            (Page::Preflight(Task::Fist, epoch), Some(Action::GloveFist)) => (Task::Fist, epoch),
            (Page::Resets, Some(Action::FullReset)) => (Task::Full, epoch),
            (Page::Resets, Some(Action::YawReset)) => (Task::Yaw, epoch),
            (Page::Applied(expected, Some(revision), _), Some(Action::RetrySave)) => {
                if epoch == expected
                    && overview.durable_revision < revision
                    && engine.failed_save_revision() >= revision
                    && apply(engine, Command::RetrySave { epoch, revision })
                {
                    self.0 =
                        Page::Applied(epoch, Some(engine.persistent_snapshot().revision()), now);
                }
                return true;
            }
            (Page::Home, Some(Action::ToggleTracking)) => {
                if !busy(s)
                    && !busy(&engine.calibration_status())
                    && !apply(engine, Command::SetPauseTracking(!overview.tracking_paused))
                {
                    self.0 = Page::Feedback("overlay-menu", "overlay-action-error");
                }
                return true;
            }
            (page, Some(action)) => {
                self.0 = match (page, action) {
                    (_, Action::Home) => Page::Home,
                    (Page::Home, Action::Devices) => DevicePage::at(&overview, 0),
                    (Page::Devices(device), Action::Next)
                        if device.index + 1 < overview.trackers.len() =>
                    {
                        DevicePage::at(&overview, device.index + 1)
                    }
                    (Page::Devices(device), Action::Previous) => DevicePage::at(
                        &overview,
                        device
                            .index
                            .min(overview.trackers.len().saturating_sub(1))
                            .saturating_sub(1),
                    ),
                    (Page::Home | Page::Feedback(..), Action::Calibrate) => Page::Calibrate,
                    (
                        Page::Home | Page::Preflight(Task::Guided, _) | Page::Feedback(..),
                        Action::Resets,
                    ) => Page::Resets,
                    (Page::Calibrate, Action::Guided) => Page::Preflight(Task::Guided, epoch),
                    (Page::Calibrate, Action::Height) => Page::Preflight(Task::Height, epoch),
                    (Page::Calibrate, Action::AutoBone) => Page::Preflight(Task::AutoBone, epoch),
                    (Page::Calibrate, Action::Glove) => Page::Preflight(Task::Open, epoch),
                    (Page::Preflight(..), Action::Back) => Page::Calibrate,
                    (_, Action::Back) => Page::Home,
                    _ => page,
                };
                return true;
            }
            (_, None) => return true,
        };
        if epoch != expected {
            self.home();
            return true;
        }
        if let Some(key) = task
            .blocker(engine, &overview, s)
            .or_else(|| task.blocker(engine, &overview, &engine.calibration_status()))
        {
            self.0 = Page::Feedback(task.title(), key);
            return true;
        }
        if action.is_some() {
            let delay = match task {
                Task::Open | Task::Fist => Some(3.0),
                Task::Full | Task::Yaw => {
                    let config = engine
                        .persistent_snapshot()
                        .settings()
                        .tracker_action_config();
                    Some(
                        if matches!(task, Task::Full) {
                            config.full
                        } else {
                            config.yaw
                        }
                        .delay_secs,
                    )
                }
                _ => None,
            };
            if let Some(seconds) = delay {
                self.0 =
                    Page::Countdown(task, epoch, now + Duration::from_secs_f32(seconds.max(3.0)));
                return true;
            }
        }
        let previous = matches!(task, Task::Fist).then(|| engine.persistent_snapshot().revision());
        if !apply(engine, task.command(epoch)) {
            self.0 = Page::Feedback(
                task.title(),
                match task {
                    Task::Fist => "glove_calibration-recapture",
                    Task::Yaw => "reset-error-yaw-need_full_reset",
                    _ => "overlay-action-error",
                },
            );
            return true;
        }
        self.0 = match task {
            Task::Full | Task::Yaw => Page::Feedback(task.title(), "step_mounting-status-DONE"),
            Task::Open => Page::Preflight(Task::Fist, epoch),
            Task::Fist => {
                let target = engine.persistent_snapshot().revision();
                Page::Applied(
                    epoch,
                    previous.is_some_and(|old| target > old).then_some(target),
                    now,
                )
            }
            _ => {
                self.home();
                return false;
            }
        };
        true
    }
}
