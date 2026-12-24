use std::time::{Duration, Instant};

use super::{Action, Click, Update};
use dangofbt_domain::{
    CalibrationTarget, Command, CommandReceipt, ProfileEpoch, ResetKind, Revision,
};
use dangofbt_host::{AutoBonePhase, CalibrationStatusSnapshot, EngineHandle, LogLevel};
use dangofbt_overlay::EXPIRES;
use dangofbt_solver::{ResetLifecycle, StepMountingStatus};
use dangofbt_state::{ResetFeedbackEvent, ResetFeedbackKind};

use super::RESULT_DWELL;
use crate::guidance::{self, Screen};

#[cfg(test)]
mod tests;

const CONFIRMATION: Duration = Duration::from_secs(1);
const RESTORE_ACTIONS: Duration = Duration::from_secs(3);

#[derive(Clone, Copy)]
pub(super) struct SaveProgress {
    enabled: bool,
    persistent: Revision,
    durable: Revision,
    failed: Revision,
}

struct ResultDwell {
    since: Instant,
    save_revision: Option<Revision>,
}

struct Countdown {
    action: Action,
    first_revision: u64,
    deadline: Instant,
}

pub(super) struct Session {
    pub(super) measurement: Option<guidance::Measurement>,
    attempt: u64,
    profile: ProfileEpoch,
    last_reset: Option<ResetFeedbackEvent>,
    expected_feedback: Option<ResetFeedbackKind>,
    screen: Screen,
    countdown: Option<Countdown>,
    finish: Option<ResultDwell>,
}

impl Session {
    pub(super) fn new(engine: &EngineHandle, attempt: u64) -> Self {
        let overview = engine.overview_snapshot();
        Self {
            measurement: None,
            attempt,
            profile: overview.profile_epoch,
            last_reset: overview.last_reset,
            expected_feedback: Some(ResetFeedbackKind::Mounting),
            screen: Screen::Guidance,
            countdown: None,
            finish: None,
        }
    }

    pub(super) fn cancel_countdown(&mut self) {
        self.countdown = None;
    }

    fn can_retry_save(&mut self, engine: &EngineHandle, s: &CalibrationStatusSnapshot) -> bool {
        let overview = engine.overview_snapshot();
        if overview.profile_epoch != self.profile
            || self.attempt != s.step_attempt_id
            || self.attempt != engine.step_attempt_id()
        {
            return false;
        }
        match self.measurement {
            Some(guidance::Measurement::AutoBone { job, .. }) => {
                s.autobone.job_id.is_none()
                    || (s.autobone.job_id == Some(job) && s.autobone.phase == AutoBonePhase::Ready)
            }
            Some(guidance::Measurement::Height) => {
                s.height_status == dangofbt_solver::HeightCalibrationStatus::Done
            }
            None => {
                matches!(
                    s.step_mounting_lifecycle,
                    ResetLifecycle::Done | ResetLifecycle::Failed
                ) && self.current(engine, s).is_some()
            }
        }
    }

    pub(super) fn attempt(&self) -> u64 {
        self.attempt
    }

    pub(super) fn view(
        &mut self,
        engine: &EngineHandle,
        status: &CalibrationStatusSnapshot,
        now: Instant,
    ) -> Option<Screen> {
        if let Some(run) = self.measurement {
            if guidance::active(status)
                || guidance::Measurement::starting(status).is_some_and(|current| current != run)
                || engine.overview_snapshot().profile_epoch != self.profile
            {
                return None;
            }
            if run.running(status) && self.screen == Screen::ActionError {
                return Some(Screen::ActionError);
            }
            if run.running(status) {
                self.finish = None;
                return Some(Screen::Measurement(run));
            }
            let height_done = run == guidance::Measurement::Height
                && status.height_status == dangofbt_solver::HeightCalibrationStatus::Done;
            let dwell = self.finish.get_or_insert_with(|| ResultDwell {
                since: now,
                save_revision: height_done.then(|| engine.persistent_snapshot().revision()),
            });
            let elapsed = now.duration_since(dwell.since);
            if elapsed >= RESULT_DWELL {
                return None;
            }
            if let Some(target) = dwell.save_revision {
                if engine.overview_snapshot().durable_revision >= target {
                    return (elapsed < CONFIRMATION).then_some(if height_done {
                        Screen::Measurement(run)
                    } else {
                        Screen::Applied
                    });
                }
                return Some(if engine.failed_save_revision() >= target {
                    if height_done {
                        Screen::HeightSaveFailed
                    } else {
                        Screen::ApplySaveFailed
                    }
                } else {
                    Screen::Saving
                });
            }
            if self.screen == Screen::ActionError {
                return Some(self.screen);
            }
            if matches!(run, guidance::Measurement::AutoBone { .. })
                && status.autobone.phase == AutoBonePhase::Ready
            {
                return Some(match self.screen {
                    Screen::Review(_, _) => self.screen,
                    _ => Screen::Review(run, 0),
                });
            }
            return Some(Screen::Measurement(run));
        }
        if guidance::Measurement::starting(status).is_some() {
            return None;
        }
        let save = self.current(engine, status)?;
        self.screen(status, save, now)
    }

    pub(super) fn current(
        &mut self,
        engine: &EngineHandle,
        status: &CalibrationStatusSnapshot,
    ) -> Option<SaveProgress> {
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
                return None;
            }
            self.last_reset = overview.last_reset;
            self.expected_feedback = None;
        }
        let persistent = engine.persistent_snapshot();
        let settings = persistent.settings();
        (status.step_attempt_id == self.attempt
            && overview.profile_epoch == self.profile
            && !overview.tracking_paused
            && settings
                .step_mounting_algorithm()
                .eq_ignore_ascii_case("enhanced"))
        .then_some(SaveProgress {
            enabled: settings.save_mounting_reset(),
            persistent: persistent.revision(),
            durable: overview.durable_revision,
            failed: engine.failed_save_revision(),
        })
    }

    pub(super) fn screen(
        &mut self,
        status: &CalibrationStatusSnapshot,
        save: SaveProgress,
        now: Instant,
    ) -> Option<Screen> {
        if matches!(
            self.screen,
            Screen::Guidance | Screen::Error(Action::Cancel)
        ) && matches!(
            status.step_mounting_lifecycle,
            ResetLifecycle::Idle | ResetLifecycle::Canceled
        ) {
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
        if guidance::active(status) {
            return Some(self.screen);
        }
        let complete = self.screen == Screen::Guidance && guidance::complete(status);
        let result = self.finish.get_or_insert_with(|| ResultDwell {
            since: now,
            save_revision: if save.enabled && (complete || guidance::has_applied_parts(status)) {
                Some(save.persistent)
            } else {
                complete.then_some(save.durable)
            },
        });
        let elapsed = now.duration_since(result.since);
        if elapsed >= RESULT_DWELL {
            return None;
        }
        if self.screen == Screen::Guidance
            && let Some(target) = result.save_revision
        {
            if save.durable < target && save.failed >= target {
                return Some(Screen::SaveFailed);
            }
            if !complete {
                return Some(Screen::Guidance);
            }
            if elapsed >= CONFIRMATION && save.durable >= target {
                return None;
            }
            if elapsed < CONFIRMATION {
                return Some(Screen::Complete);
            }
            if elapsed < RESTORE_ACTIONS {
                return Some(Screen::Saving);
            }
        }
        Some(self.screen)
    }

    #[cfg(test)]
    pub(super) fn accepts(&self, update: &Update, click: Click) -> bool {
        self.accepts_since(update, update.revision, click)
    }

    pub(super) fn accepts_since(&self, update: &Update, controls_since: u64, click: Click) -> bool {
        // Discrete navigation and display-setting steps require the latest revision so rapid
        // double-clicks cannot skip two pages or two increments against stale state.
        let strict_revision = matches!(
            click.action,
            Action::Details
                | Action::Back
                | Action::Previous
                | Action::Next
                | Action::Settings
                | Action::Decrease
                | Action::Increase
                | Action::TogglePin
                | Action::Defaults
        );
        let first = if let Some(countdown) = &self.countdown {
            countdown.first_revision
        } else if strict_revision {
            update.revision
        } else {
            controls_since.min(update.revision)
        };
        click.attempt == self.attempt
            && (first..=update.revision).contains(&click.revision)
            && click.action != Action::Replay
            && update.panel.offers(click.action)
    }

    pub(super) fn due(&self, now: Instant) -> bool {
        self.countdown
            .as_ref()
            .is_some_and(|pending| now >= pending.deadline)
    }

    pub(super) fn interact(&mut self, now: Instant) {
        if let Some(result) = &mut self.finish {
            result.since = now;
        }
    }

    fn navigate(&mut self, action: Action, now: Instant) -> bool {
        self.screen = match action {
            Action::Details => Screen::Details(0),
            Action::Back => Screen::Guidance,
            Action::Previous | Action::Next => {
                let change = |page: u8| {
                    if action == Action::Next {
                        page.saturating_add(1)
                    } else {
                        page.saturating_sub(1)
                    }
                };
                match (self.screen, self.measurement) {
                    (Screen::Details(page), _) => Screen::Details(change(page)),
                    (Screen::Review(run, page), _) => Screen::Review(run, change(page)),
                    (_, Some(run)) => Screen::Review(run, change(0)),
                    _ => return false,
                }
            }
            _ => return false,
        };
        self.interact(now);
        true
    }

    pub(super) fn advance(
        &mut self,
        engine: &EngineHandle,
        status: &CalibrationStatusSnapshot,
        click: Option<Click>,
        now: Instant,
    ) -> bool {
        if engine.latest_pose_age().is_none_or(|age| age >= EXPIRES) {
            return false;
        }
        if click.is_some_and(|click| self.navigate(click.action, now)) {
            return true;
        }
        if let Some(Click {
            action: action @ (Action::Pause | Action::Resume),
            ..
        }) = click
        {
            let target = match self.measurement {
                Some(guidance::Measurement::Height) => CalibrationTarget::Height,
                Some(guidance::Measurement::AutoBone { job, .. }) => {
                    CalibrationTarget::AutoBone(job)
                }
                None => CalibrationTarget::Guided(self.attempt),
            };
            self.screen = Screen::Guidance;
            if !apply(
                engine,
                Command::SetCalibrationPaused {
                    target,
                    epoch: self.profile,
                    paused: action == Action::Pause,
                },
            ) {
                self.screen = Screen::ActionError;
            }
            return true;
        }
        if click.is_some_and(|click| click.action == Action::RetrySave) {
            if self.can_retry_save(engine, status)
                && let Some(result) = &mut self.finish
                && let Some(revision) = result.save_revision
                && engine.failed_save_revision() >= revision
                && engine.overview_snapshot().durable_revision < revision
                && apply(
                    engine,
                    Command::RetrySave {
                        epoch: self.profile,
                        revision,
                    },
                )
            {
                result.since = now;
                result.save_revision = Some(engine.persistent_snapshot().revision());
            }
            return true;
        }
        if let Some(run) = self.measurement {
            let Some(click) = click else { return true };
            let latest = engine.calibration_status();
            if engine.overview_snapshot().profile_epoch != self.profile {
                return false;
            }
            if run.running(&latest) != run.running(status)
                || latest.autobone.job_id != status.autobone.job_id
                || latest.autobone.phase != status.autobone.phase
            {
                return true;
            }
            let Some(command) = run.command(&latest, click.action) else {
                return click.action != Action::Exit;
            };
            if !apply(engine, command) {
                self.screen = Screen::ActionError;
                return true;
            }
            if click.action != Action::AutoBoneApply {
                return false;
            }
            self.finish = Some(ResultDwell {
                since: now,
                save_revision: Some(engine.persistent_snapshot().revision()),
            });
            return true;
        }
        if self.current(engine, status).is_none() {
            return false;
        }
        if click.is_some_and(|event| event.action == Action::Exit) && !guidance::active(status) {
            return false;
        }
        if click.is_some_and(|event| event.action == Action::Cancel) {
            self.countdown = None;
            self.interact(now);
            return true;
        }
        let latest = engine.calibration_status();
        if latest.step_attempt_id != self.attempt {
            self.countdown = None;
            return true;
        }
        if let Some(click) = click {
            let command = match click.action {
                Action::RepeatMotion => {
                    if !guidance::available(&latest, Action::RepeatMotion)
                        || latest.step_progress.motion != status.step_progress.motion
                        || latest.step_progress.retry != status.step_progress.retry
                    {
                        return true;
                    }
                    Some(Command::RepeatStepMotion {
                        attempt_id: self.attempt,
                        motion: latest.step_progress.motion,
                        retry: latest.step_progress.retry,
                    })
                }
                Action::ArmSwap | Action::DisarmSwap => {
                    if !guidance::available(&latest, click.action) {
                        return true;
                    }
                    Some(Command::SetStepSwap {
                        attempt_id: self.attempt,
                        enabled: click.action == Action::ArmSwap,
                    })
                }
                Action::UndoSwap => {
                    if !guidance::available(&latest, click.action) {
                        return true;
                    }
                    Some(Command::UndoStepSwap {
                        attempt_id: self.attempt,
                    })
                }
                Action::FullReset | Action::Retry | Action::RetryUnapplied | Action::Exit => {
                    if !guidance::available(&latest, click.action) {
                        return true;
                    }
                    None
                }
                _ => return true,
            };
            if let Some(command) = command {
                self.screen = if apply(engine, command) {
                    Screen::Guidance
                } else {
                    Screen::ActionError
                };
                self.interact(now);
                return true;
            }
            self.interact(now);
            if guidance::active(&latest) {
                if !apply(engine, Command::CancelStepMounting) {
                    self.screen = Screen::Error(Action::Cancel);
                    return true;
                }
                self.screen = Screen::Canceled;
            }
            if click.action == Action::Exit {
                return false;
            }
            let delays = engine
                .persistent_snapshot()
                .settings()
                .tracker_action_config();
            let seconds = if click.action != Action::FullReset {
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
        if !guidance::available(&latest, pending.action) {
            return true;
        }
        let command = match pending.action {
            Action::Retry => Command::Reset(ResetKind::MountingStep),
            Action::RetryUnapplied => Command::RetryUnappliedStep {
                attempt_id: self.attempt,
            },
            Action::FullReset => Command::Reset(ResetKind::Full),
            _ => unreachable!("only reset buttons start a countdown"),
        };
        if !apply(engine, command) {
            self.screen = Screen::Error(pending.action);
            return true;
        }
        if pending.action != Action::FullReset {
            return false;
        }
        self.expected_feedback = Some(ResetFeedbackKind::Full);
        self.screen = Screen::ResetDone;
        true
    }
}

fn apply(engine: &EngineHandle, command: Command) -> bool {
    match engine
        .submit_command(command)
        .and_then(|ticket| ticket.wait_blocking())
    {
        Ok(CommandReceipt::Applied { .. } | CommandReceipt::JobStarted { .. }) => true,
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
