use std::time::{Duration, Instant};

use slimevr_domain::{Command, CommandReceipt, ProfileEpoch, ResetKind};
use slimevr_host::{CalibrationStatusSnapshot, EngineHandle, LogLevel};
use slimevr_overlay::{Action, Click, EXPIRES, Update};
use slimevr_solver::{ResetLifecycle, StepMountingStatus};
use slimevr_state::{ResetFeedbackEvent, ResetFeedbackKind};

use super::RESULT_DWELL;
use crate::nsh_exports::guidance::{self, Screen};

#[cfg(test)]
mod tests;

struct Countdown {
    action: Action,
    first_revision: u64,
    deadline: Instant,
}

pub(super) struct Session {
    attempt: u64,
    profile: ProfileEpoch,
    last_reset: Option<ResetFeedbackEvent>,
    expected_feedback: Option<ResetFeedbackKind>,
    menu: Screen,
    countdown: Option<Countdown>,
    finish: Option<Instant>,
}

impl Session {
    pub(super) fn new(engine: &EngineHandle, attempt: u64) -> Self {
        let overview = engine.overview_snapshot();
        Self {
            attempt,
            profile: overview.profile_epoch,
            last_reset: overview.last_reset,
            expected_feedback: Some(ResetFeedbackKind::Mounting),
            menu: Screen::Guidance,
            countdown: None,
            finish: None,
        }
    }

    pub(super) fn current(
        &mut self,
        engine: &EngineHandle,
        status: &CalibrationStatusSnapshot,
    ) -> bool {
        let overview = engine.overview_snapshot();
        // Overview feedback may follow the command receipt or terminal calibration snapshot.
        if overview.last_reset != self.last_reset {
            if !overview.last_reset.is_some_and(|event| {
                Some(event.kind) == self.expected_feedback
                    && event.seq == self.last_reset.map_or(1, |last| last.seq.saturating_add(1))
                    && (event.kind == ResetFeedbackKind::Full
                        || matches!(
                            status.step_mounting_status,
                            StepMountingStatus::Done | StepMountingStatus::Partial
                        ))
            }) {
                return false;
            }
            self.last_reset = overview.last_reset;
            self.expected_feedback = None;
        }
        status.step_attempt_id == self.attempt
            && overview.profile_epoch == self.profile
            && !overview.tracking_paused
            && engine
                .persistent_snapshot()
                .settings()
                .step_mounting_algorithm()
                .eq_ignore_ascii_case("enhanced")
    }

    pub(super) fn screen(
        &mut self,
        status: &CalibrationStatusSnapshot,
        now: Instant,
    ) -> Option<Screen> {
        if matches!(self.menu, Screen::Guidance | Screen::Error(Action::Cancel))
            && matches!(
                status.step_mounting_lifecycle,
                ResetLifecycle::Idle | ResetLifecycle::Canceled
            )
        {
            return None;
        }
        if let Some(pending) = &self.countdown {
            if guidance::available(status, pending.action) {
                let left = pending.deadline.saturating_duration_since(now);
                return Some(Screen::Countdown(
                    pending.action,
                    (left.as_secs_f32().ceil() as u32).max(1),
                ));
            }
            self.countdown = None;
        }
        if !guidance::active(status) && now >= *self.finish.get_or_insert(now + RESULT_DWELL) {
            return None;
        }
        Some(self.menu)
    }

    pub(super) fn accepts(&self, update: &Update, click: Click) -> bool {
        let first = self
            .countdown
            .as_ref()
            .map_or(update.revision, |c| c.first_revision);
        click.attempt == self.attempt
            && (first..=update.revision).contains(&click.revision)
            && update
                .panel
                .buttons
                .iter()
                .any(|button| button.action == click.action)
    }

    pub(super) fn due(&self, now: Instant) -> bool {
        self.countdown
            .as_ref()
            .is_some_and(|pending| now >= pending.deadline)
    }

    pub(super) fn advance(
        &mut self,
        engine: &EngineHandle,
        status: &CalibrationStatusSnapshot,
        click: Option<Click>,
        now: Instant,
    ) -> bool {
        if !self.current(engine, status)
            || engine.latest_pose_age().is_none_or(|age| age >= EXPIRES)
        {
            return false;
        }
        if click.is_some_and(|event| event.action == Action::Cancel) {
            self.countdown = None;
            self.finish = None;
            return true;
        }
        let latest = engine.calibration_status();
        if latest != *status {
            if self
                .countdown
                .as_ref()
                .is_some_and(|pending| !guidance::available(&latest, pending.action))
            {
                self.countdown = None;
            }
            return true;
        }
        self.finish = None;
        if let Some(click) = click {
            if guidance::active(status) {
                if !apply(engine, Command::CancelStepMounting) {
                    self.menu = Screen::Error(Action::Cancel);
                    return true;
                }
                self.menu = Screen::Canceled;
            }
            if click.action == Action::Exit {
                return false;
            }
            let delays = engine
                .persistent_snapshot()
                .settings()
                .tracker_action_config();
            let seconds = if click.action == Action::Retry {
                delays.mounting
            } else {
                delays.full
            }
            .delay_secs;
            self.countdown = Some(Countdown {
                action: click.action,
                first_revision: click.revision + 1,
                deadline: now + Duration::from_secs_f32(seconds.max(3.0)),
            });
            return true;
        }
        if !self.due(now) {
            return true;
        }
        let pending = self.countdown.take().expect("due countdown");
        if !guidance::available(status, pending.action) {
            return true;
        }
        let kind = match pending.action {
            Action::Retry => ResetKind::MountingStep,
            Action::FullReset => ResetKind::Full,
            _ => unreachable!("only reset buttons start a countdown"),
        };
        if !apply(engine, Command::Reset(kind)) {
            self.menu = Screen::Error(pending.action);
            return true;
        }
        if pending.action == Action::Retry {
            return false;
        }
        self.expected_feedback = Some(ResetFeedbackKind::Full);
        self.menu = Screen::ResetDone;
        true
    }
}

fn apply(engine: &EngineHandle, command: Command) -> bool {
    match engine
        .submit_command(command)
        .and_then(|ticket| ticket.wait_blocking())
    {
        Ok(CommandReceipt::Applied { .. }) => true,
        other => {
            engine.push_log(
                LogLevel::Warn,
                "overlay",
                format!("Guided command did not apply: {other:?}"),
            );
            false
        }
    }
}
