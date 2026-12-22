mod proportions;
mod results;

use crate::overlay::{Action, Button, Panel};
#[cfg(test)]
use dangofbt_domain::Bone;
use dangofbt_host::{CalibrationStatusSnapshot, StepSwapStatus};
use dangofbt_overlay::{Motion, Prompt};
use dangofbt_solver::{
    ResetLifecycle, StepIssue, StepMotion, StepMountingAlgorithm, StepMountingStatus as Stage,
};
pub(crate) use proportions::Measurement;
pub(crate) use results::part_name;

use super::i18n_glue::I18N_STORE;
use crate::i18n::FluentValue::Number;

#[cfg(any(windows, target_os = "linux"))]
#[derive(Debug)]
pub(crate) struct OverlayPreferences {
    pub(crate) dashboard: bool,
    pub(crate) guide: bool,
    pub(crate) locale: String,
}

#[cfg(any(windows, target_os = "linux"))]
impl OverlayPreferences {
    pub(crate) fn load(config: &dangofbt_state::ConfigStore) -> Self {
        Self::from_preferences(&super::ui_state::load_preferences(config))
    }

    pub(super) fn from_preferences(values: &serde_json::Map<String, serde_json::Value>) -> Self {
        Self {
            dashboard: values["steamVrOverlay"]
                .as_bool()
                .expect("normalized overlay"),
            guide: values["steamVrCalibrationGuide"]
                .as_bool()
                .expect("normalized guide"),
            locale: values["locale"]
                .as_str()
                .expect("normalized locale")
                .to_owned(),
        }
    }
}

pub(crate) fn active(status: &CalibrationStatusSnapshot) -> bool {
    status.step_progress.algorithm == StepMountingAlgorithm::Enhanced
        && status.step_mounting_lifecycle == ResetLifecycle::Running
        && matches!(
            status.step_mounting_status,
            Stage::WaitingForMovement
                | Stage::NeedMoreMovement
                | Stage::Recording
                | Stage::Processing
        )
}

fn is_applied(issue: StepIssue) -> bool {
    matches!(issue, StepIssue::Applied | StepIssue::AppliedEstimate)
}

pub(crate) fn has_applied_parts(status: &CalibrationStatusSnapshot) -> bool {
    status.step_mounting_lifecycle == ResetLifecycle::Done
        && matches!(status.step_mounting_status, Stage::Done | Stage::Partial)
        && status
            .step_progress
            .bones
            .iter()
            .flatten()
            .copied()
            .any(is_applied)
}

pub(crate) fn complete(status: &CalibrationStatusSnapshot) -> bool {
    if status.step_progress.algorithm != StepMountingAlgorithm::Enhanced
        || status.step_mounting_lifecycle != ResetLifecycle::Done
        || status.step_mounting_status != Stage::Done
        || status.step_swap.is_some()
    {
        return false;
    }
    let mut parts = status.step_progress.bones.iter().flatten().copied();
    parts.next().is_some_and(is_applied) && parts.all(is_applied)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Screen {
    Guidance,
    Measurement(Measurement),
    Review(Measurement, u8),
    Details(u8),
    Saving,
    SaveFailed,
    ApplySaveFailed,
    HeightSaveFailed,
    Applied,
    ActionError,
    Complete,
    Countdown(Action, u32),
    Canceled,
    ResetDone,
    Error(Action),
}

fn live_motion(status: &CalibrationStatusSnapshot) -> bool {
    active(status)
        && status.step_has_positional_head
        && status.step_has_trackers
        && status.step_progress.prepare_seconds == 0
        && matches!(
            status.step_mounting_status,
            Stage::WaitingForMovement | Stage::NeedMoreMovement
        )
}

pub(crate) fn available(status: &CalibrationStatusSnapshot, action: Action) -> bool {
    let tracked = status.step_has_positional_head && status.step_has_trackers;
    match action {
        Action::FullReset => tracked,
        Action::Retry => tracked && !status.step_mounting_needs_full,
        Action::RetryUnapplied => {
            tracked && !status.step_mounting_needs_full && results::can_retry(status)
        }
        Action::RepeatMotion | Action::Replay => {
            live_motion(status) && status.step_progress.motion != StepMotion::Stand
        }
        Action::Details => results::has_details(status),
        Action::ArmSwap => status.step_swap == Some(StepSwapStatus::Suggested),
        Action::DisarmSwap => status.step_swap == Some(StepSwapStatus::Armed),
        Action::UndoSwap => status.step_swap == Some(StepSwapStatus::Swapped),
        Action::Exit => true,
        _ => false,
    }
}

pub(crate) fn text(locale: &str, key: &str) -> String {
    I18N_STORE.1.format(locale, key, &[])
}

fn label(action: Action) -> &'static str {
    match action {
        Action::Retry => "step_mounting-start-new",
        Action::Pause => "overlay-pause",
        Action::Resume => "overlay-resume",
        Action::RetrySave => "overlay-retry-save",
        Action::FullReset => "reset-full",
        Action::Exit => "android-notification-exit",
        Action::Cancel => "step_mounting-cancel",
        Action::Replay => "step_mounting-replay",
        Action::RepeatMotion => "overlay-repeat-motion",
        Action::RetryUnapplied => "overlay-retry-unapplied",
        Action::Details => "overlay-details",
        Action::ArmSwap => "step_mounting-side-arm",
        Action::DisarmSwap => "step_mounting-side-disarm",
        Action::UndoSwap => "step_mounting-side-undo",
        Action::Previous => "overlay-previous",
        Action::Next => "overlay-next",
        Action::Back => "overlay-back",
        _ => "overlay-action-error",
    }
}

fn button(locale: &str, action: Action) -> Button {
    Button {
        action,
        label: text(locale, label(action)),
    }
}

pub(crate) fn panel(
    status: &CalibrationStatusSnapshot,
    locale: &str,
    screen: Screen,
) -> Option<Panel> {
    let t = |key: &str| text(locale, key);
    let button = |action| button(locale, action);
    let measuring = matches!(screen, Screen::Guidance)
        && active(status)
        && status.step_mounting_status != Stage::Processing
        || matches!(screen, Screen::Measurement(run) if run.running(status)
            && (run == Measurement::Height || status.autobone.recording.is_some()));
    if measuring && status.measurement_paused {
        return Some(Panel {
            prompt: Prompt {
                title: t("overlay-paused"),
                detail: String::new(),
            },
            buttons: vec![button(Action::Resume), button(Action::Exit)],
            ..Panel::default()
        });
    }
    let mut motion = None;
    let mut tools = Vec::new();
    let prompt = match screen {
        Screen::Measurement(measurement) => {
            let mut panel = measurement.panel(status, locale)?;
            if measuring {
                panel.tools.push(button(Action::Pause));
            }
            return Some(panel);
        }
        Screen::Review(measurement, page) => return measurement.review(status, locale, page),
        Screen::Details(page) => return results::details(status, locale, page),
        Screen::Guidance => {
            let prompt = prompt(status, locale)?;
            if live_motion(status) {
                motion = Some(match status.step_progress.motion {
                    StepMotion::Stand => Motion::Stand,
                    StepMotion::Step => Motion::Step,
                    StepMotion::Bend => Motion::Bend,
                    StepMotion::Heels => Motion::Heels,
                    StepMotion::Arms => Motion::Arms,
                    StepMotion::Lean => Motion::Lean,
                });
                if status.step_progress.motion != StepMotion::Stand {
                    tools = vec![button(Action::Replay), button(Action::RepeatMotion)];
                }
            }
            prompt
        }
        Screen::SaveFailed => Prompt {
            title: t("overlay-save-failed"),
            detail: results::summary(status, locale).detail,
        },
        Screen::HeightSaveFailed => Prompt {
            title: t("overlay-save-failed"),
            detail: t("calibration-height-eye_saved"),
        },
        Screen::Complete => results::summary(status, locale),
        Screen::Saving => Prompt {
            title: t("overlay-saving"),
            ..Prompt::default()
        },
        Screen::Applied | Screen::ApplySaveFailed => Prompt {
            title: t(if screen == Screen::Applied {
                "onboarding-automatic_proportions-done-title"
            } else {
                "overlay-save-failed"
            }),
            detail: t("calibration-autobone-applied"),
        },
        Screen::ActionError => Prompt {
            title: t("overlay-action-error"),
            detail: if status.measurement_paused {
                t("overlay-paused")
            } else {
                String::new()
            },
        },
        Screen::Countdown(action, seconds) => {
            return Some(Panel {
                prompt: Prompt {
                    title: I18N_STORE.1.format(
                        locale,
                        "step_mounting-countdown",
                        &[("seconds", Number(seconds.into()))],
                    ),
                    detail: t(label(action)),
                },
                buttons: vec![button(Action::Cancel)],
                cancel_on_blur: Some(Action::Cancel),
                ..Panel::default()
            });
        }
        Screen::Error(action) => Prompt {
            title: t(label(action)),
            detail: t(match action {
                Action::Retry | Action::RetryUnapplied => "step_mounting-error-start",
                Action::FullReset => "step_mounting-error-reset",
                _ => "step_mounting-error-cancel",
            }),
        },
        Screen::Canceled | Screen::ResetDone => Prompt {
            title: t(if screen == Screen::ResetDone {
                "reset-full"
            } else {
                "step_mounting-title"
            }),
            detail: t(if !status.step_has_positional_head {
                "mounting_method-step-needs_positional_head"
            } else if !status.step_has_trackers {
                "reset-error-no_trackers"
            } else if status.step_mounting_needs_full {
                "reset-error-mounting-need_full_reset"
            } else if screen == Screen::ResetDone {
                "step_mounting-status-DONE"
            } else {
                "calibration-mounting-step_canceled"
            }),
        },
    };
    if matches!(
        screen,
        Screen::Guidance | Screen::SaveFailed | Screen::Error(_)
    ) && matches!(status.step_mounting_status, Stage::Done | Stage::Partial)
    {
        tools = [
            Action::Details,
            Action::RetryUnapplied,
            Action::ArmSwap,
            Action::DisarmSwap,
            Action::UndoSwap,
        ]
        .into_iter()
        .filter(|&action| available(status, action))
        .map(button)
        .collect();
    }
    if measuring {
        tools.push(button(Action::Pause));
    }
    let buttons = match screen {
        Screen::Saving | Screen::Applied | Screen::Complete => Vec::new(),
        Screen::SaveFailed | Screen::ApplySaveFailed | Screen::HeightSaveFailed => {
            vec![button(Action::RetrySave), button(Action::Exit)]
        }
        Screen::ActionError if status.measurement_paused => {
            vec![button(Action::Resume), button(Action::Exit)]
        }
        Screen::ActionError => vec![button(Action::Exit)],
        _ => [Action::Retry, Action::FullReset, Action::Exit]
            .into_iter()
            .filter(|&action| available(status, action))
            .map(button)
            .collect(),
    };
    Some(Panel {
        prompt,
        motion,
        buttons,
        tools,
        ..Panel::default()
    })
}

fn prompt(status: &CalibrationStatusSnapshot, locale: &str) -> Option<Prompt> {
    let progress = &status.step_progress;
    if progress.algorithm != StepMountingAlgorithm::Enhanced
        || matches!(
            status.step_mounting_lifecycle,
            ResetLifecycle::Idle | ResetLifecycle::Canceled
        )
    {
        return None;
    }
    let t = |key: &str| text(locale, key);
    let pair = |title, detail| Prompt {
        title: t(title),
        detail: t(detail),
    };
    let running = active(status);
    if running {
        if !status.step_has_positional_head {
            return Some(pair(
                "step_mounting-checking",
                "mounting_method-step-needs_positional_head",
            ));
        }
        if !status.step_has_trackers {
            return Some(pair("step_mounting-checking", "reset-error-no_trackers"));
        }
    }
    let failure = |reason| pair("calibration-mounting-calibrate_error", reason);
    Some(match status.step_mounting_status {
        Stage::None => return None,
        Stage::ErrorHeadTracking => failure("step_mounting-status-ERROR_HEAD_TRACKING"),
        Stage::ErrorNoData => failure("step_mounting-status-ERROR_NO_DATA"),
        Stage::ErrorThresholdExceeded => failure("step_mounting-error-directions"),
        Stage::ErrorTimeout => failure("step_mounting-status-ERROR_TIMEOUT"),
        Stage::Done | Stage::Partial => results::summary(status, locale),
        _ if !running => return None,
        Stage::Recording => pair(
            "step_mounting-status-RECORDING",
            "step_mounting-instructions-RECORDING",
        ),
        Stage::Processing => pair(
            "step_mounting-status-PROCESSING",
            "step_mounting-instructions-PROCESSING",
        ),
        Stage::WaitingForMovement | Stage::NeedMoreMovement => {
            let motion = progress.motion;
            let motion_title = || t(&format!("step_mounting-motion-{motion:?}-title"));
            let repeat = progress.retry > 0;
            if progress.prepare_seconds > 0 {
                let cue = t(if repeat {
                    "step_mounting-prepare-repeat"
                } else {
                    "step_mounting-prepare-next"
                });
                Prompt {
                    title: I18N_STORE.1.format(
                        locale,
                        "step_mounting-countdown",
                        &[("seconds", Number(progress.prepare_seconds.into()))],
                    ),
                    detail: format!("{cue} · {}", motion_title()),
                }
            } else if motion == StepMotion::Step
                && status.step_mounting_status == Stage::NeedMoreMovement
            {
                Prompt {
                    title: motion_title(),
                    detail: t("step_mounting-motion-Step-again"),
                }
            } else {
                Prompt {
                    title: if repeat {
                        t("step_mounting-repeat-now")
                    } else {
                        motion_title()
                    },
                    detail: t(&format!("step_mounting-motion-{motion:?}-description")),
                }
            }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use dangofbt_solver::StepProgress;

    #[test]
    fn height_guidance_follows_the_sensor_and_closes_without_starting_another_measurement() {
        use dangofbt_domain::Command;
        use dangofbt_overlay::HeightPose;
        use dangofbt_solver::HeightCalibrationStatus as H;
        let mut s = guided();
        s.step_mounting_lifecycle = ResetLifecycle::Idle;
        s.height_status = H::RecordingFloor;
        s.arm_from_controllers_available = true;
        let run = Measurement::starting(&s).unwrap();
        let show =
            |s: &CalibrationStatusSnapshot| panel(s, "zh-Hans", Screen::Measurement(run)).unwrap();
        assert!(show(&s).prompt.detail.contains("地面"));
        assert_eq!(
            show(&s).motion,
            Some(Motion::Height(HeightPose::TouchFloor))
        );
        assert!(matches!(
            run.command(&s, Action::Exit),
            Some(Command::CancelHeightCalibration)
        ));
        s.height_status = H::WaitingForControllerPitch;
        assert_eq!(show(&s).motion, Some(Motion::Height(HeightPose::PointDown)));
        s.height_status = H::WaitingForRise;
        assert!(show(&s).prompt.detail.contains("站直"));
        assert_eq!(show(&s).motion, Some(Motion::Height(HeightPose::StandTall)));
        s.height_status = H::WaitingForForwardLook;
        assert_eq!(
            show(&s).motion,
            Some(Motion::Height(HeightPose::LookForward))
        );
        s.height_status = H::ErrorTimeout;
        assert!(show(&s).motion.is_none());
        assert_eq!(show(&s).buttons[0].label, "重新开始");
        assert!(matches!(
            run.command(&s, Action::Retry),
            Some(Command::StartEyeMeasurement)
        ));
        s.height_status = H::Done;
        s.height_result_metres = Some(1.435824);
        assert!(show(&s).prompt.title.contains("143.6"));
        assert_eq!(show(&s).buttons.len(), 1);
        assert!(run.command(&s, Action::Exit).is_none());
        s.height_status = H::None;
        assert!(panel(&s, "en", Screen::Measurement(run)).is_none());
    }

    #[test]
    fn recording_guidance_tracks_phase_time_and_retries_only_the_failed_job() {
        use dangofbt_domain::{AutoBoneCommand, Command, JobId, ProfileEpoch};
        use dangofbt_host::{AutoBonePhase, AutoBoneRecordingProgressSnapshot};
        use dangofbt_solver::{AutoBoneFailure, AutoBoneReadiness, AutoBoneRecordingSubPhase::*};
        let mut s = guided();
        s.step_mounting_lifecycle = ResetLifecycle::Idle;
        s.autobone.job_id = Some(JobId(7.try_into().unwrap()));
        s.autobone.epoch = Some(ProfileEpoch(4));
        s.autobone.phase = AutoBonePhase::Recording;
        s.autobone.recording = Some(AutoBoneRecordingProgressSnapshot {
            sub_phase: StartNeutral,
            elapsed_secs: 0.0,
            total_secs: 40.0,
            progress_ratio: 0.0,
            hmd_excursion_m: 0.0,
            knee_excursion_deg: 0.0,
            torso_pitch_excursion_deg: 0.0,
            can_finish_early: false,
            usable_frames: 0,
            preserve_user_height: false,
        });
        let run = Measurement::starting(&s).unwrap();
        let screen = Screen::Measurement(run);
        for (elapsed, phase, seconds, motion, text) in [
            (0., StartNeutral, 4, Motion::Stand, "目视前方"),
            (4., Moving, 8, Motion::Bend, "浅蹲"),
            (12., Moving, 6, Motion::ReachLeft, "左膝"),
            (18., Moving, 6, Motion::ReachRight, "右膝"),
            (24., Moving, 8, Motion::Bend, "蹲低"),
            (32., Moving, 4, Motion::Stand, "原地"),
            (37., EndNeutral, 3, Motion::Stand, "静止"),
        ] {
            let rec = s.autobone.recording.as_mut().unwrap();
            rec.sub_phase = phase;
            rec.elapsed_secs = elapsed;
            let cue = panel(&s, "zh-Hans", screen).unwrap();
            assert_eq!(cue.prompt.title, format!("还剩 {seconds} 秒"));
            assert!(cue.prompt.detail.contains(text), "{cue:?}");
            assert_eq!(cue.motion, Some(motion));
        }
        let rec = s.autobone.recording.as_mut().unwrap();
        rec.elapsed_secs = 27.0;
        rec.total_secs = 29.0;
        assert_eq!(panel(&s, "en", screen).unwrap().prompt.title, "2 s left");
        s.autobone.recording = None;
        s.autobone.phase = AutoBonePhase::Processing;
        assert!(panel(&s, "en", screen).unwrap().motion.is_none());
        s.autobone.phase = AutoBonePhase::Ready;
        let ready = panel(&s, "en", screen).unwrap();
        assert!(!ready.offers(Action::AutoBoneApply));
        assert!(run.command(&s, Action::Exit).is_none());
        s.autobone.phase = AutoBonePhase::Failed;
        s.autobone.failure = Some(AutoBoneFailure::HighResidual);
        assert!(
            panel(&s, "zh-Hans", screen)
                .unwrap()
                .prompt
                .detail
                .contains("身高")
        );
        assert_eq!(panel(&s, "en", screen).unwrap().buttons.len(), 1);
        s.autobone.readiness = AutoBoneReadiness {
            worker_available: true,
            has_head_position: true,
            has_head_rotation: true,
            has_torso: true,
            has_legs: true,
            ..Default::default()
        };
        let failed = panel(&s, "en", screen).unwrap();
        assert_eq!(failed.buttons[0].action, Action::Retry);
        assert_eq!(failed.buttons[0].label, "Record Again");
        assert!(matches!(
            run.command(&s, Action::Retry),
            Some(Command::AutoBone(AutoBoneCommand::StartRecording {
                preserve_user_height: false,
                epoch: ProfileEpoch(4)
            }))
        ));
        s.autobone.job_id = Some(JobId(8.try_into().unwrap()));
        assert!(run.command(&s, Action::Retry).is_none());
        assert!(panel(&s, "zh-Hans", screen).is_none());
    }

    #[test]
    fn guidance_shows_only_actionable_controls_and_current_motion() {
        let mut s = guided();
        s.step_progress.motion = StepMotion::Bend;
        let show = |s: &CalibrationStatusSnapshot| panel(s, "en", Screen::Guidance).unwrap();
        let live = show(&s);
        assert_eq!(live.motion, Some(Motion::Bend));
        assert!(live.offers(Action::Replay) && live.offers(Action::RepeatMotion));
        assert_eq!(
            live.buttons
                .iter()
                .map(|b| b.label.as_str())
                .collect::<Vec<_>>(),
            ["Start new calibration", "Full Reset", "Exit"]
        );
        let restart = panel(&s, "zh-Hans", Screen::Countdown(Action::Retry, 3)).unwrap();
        assert_eq!(restart.prompt.detail, "重新开始校准");
        s.step_progress.prepare_seconds = 1;
        assert_eq!(show(&s).motion, None);
        assert!(show(&s).tools.iter().map(|b| b.action).eq([Action::Pause]));
        s.step_progress.prepare_seconds = 0;
        s.step_mounting_status = Stage::Recording;
        assert_eq!(show(&s).motion, None);
        assert!(show(&s).tools.iter().map(|b| b.action).eq([Action::Pause]));
        s.measurement_paused = true;
        let paused = show(&s);
        assert_eq!(paused.motion, None);
        assert!(
            paused
                .controls()
                .map(|b| b.action)
                .eq([Action::Resume, Action::Exit])
        );
        s.measurement_paused = false;
        s.step_mounting_status = Stage::NeedMoreMovement;
        assert!(show(&s).offers(Action::RepeatMotion));
        s.step_progress.motion = StepMotion::Stand;
        assert!(show(&s).tools.iter().map(|b| b.action).eq([Action::Pause]));
        s.step_mounting_status = Stage::WaitingForMovement;
        s.step_has_trackers = false;
        let lost = show(&s);
        assert_eq!(lost.motion, None);
        assert_eq!(
            lost.buttons.iter().map(|b| b.action).collect::<Vec<_>>(),
            [Action::Exit]
        );
        s.step_has_trackers = true;
        s.step_mounting_needs_full = true;
        assert_eq!(
            show(&s)
                .buttons
                .iter()
                .map(|b| b.action)
                .collect::<Vec<_>>(),
            [Action::FullReset, Action::Exit]
        );
        let pending = panel(&s, "zh-Hans", Screen::Countdown(Action::FullReset, 3)).unwrap();
        assert_eq!(pending.motion, None);
        assert_eq!(pending.prompt.title, "保持静止，3 秒后开始");
        assert_eq!(
            pending.buttons.iter().map(|b| b.action).collect::<Vec<_>>(),
            [Action::Cancel]
        );
        assert!(
            panel(&s, "en", Screen::Canceled)
                .unwrap()
                .prompt
                .detail
                .contains("full reset")
        );
        assert_eq!(
            panel(&s, "en", Screen::Error(Action::Retry))
                .unwrap()
                .prompt
                .detail,
            "Couldn’t start mounting calibration."
        );
        s.step_mounting_needs_full = false;
        let reset = panel(&s, "en", Screen::ResetDone).unwrap();
        assert_eq!(reset.prompt.detail, "Done!");
        assert_eq!(reset.buttons[0].action, Action::Retry);
    }

    pub(super) fn guided() -> CalibrationStatusSnapshot {
        CalibrationStatusSnapshot {
            measurement_paused: false,
            mounting_available: true,
            arm_from_controllers_available: false,
            height_status: Default::default(),
            height_result_metres: None,
            step_mounting_lifecycle: ResetLifecycle::Running,
            step_mounting_status: Stage::WaitingForMovement,
            step_progress: StepProgress {
                algorithm: StepMountingAlgorithm::Enhanced,
                ..Default::default()
            },
            step_applied_yaw_deg: [None; dangofbt_domain::BONE_COUNT],
            step_attempt_id: 1,
            step_swap: None,
            step_mounting_needs_full: false,
            step_has_positional_head: true,
            step_has_trackers: true,
            driver_connected: true,
            tracked_physical_bones: 0,
            routing_bones: 0,
            last_tap_setup: None,
            autobone: Default::default(),
        }
    }

    #[test]
    fn guided_only_and_never_after_cancellation() {
        let mut s = guided();
        for algorithm in [StepMountingAlgorithm::Classic, StepMountingAlgorithm::Quick] {
            s.step_progress.algorithm = algorithm;
            assert!(!active(&s));
            assert!(prompt(&s, "en").is_none());
        }
        s.step_progress.algorithm = StepMountingAlgorithm::Enhanced;
        s.step_mounting_lifecycle = ResetLifecycle::Canceled;
        assert!(!active(&s));
        assert!(prompt(&s, "en").is_none());
    }

    #[test]
    fn guided_movements_have_localized_titles_and_instructions() {
        let mut s = guided();
        let locales = crate::i18n::embedded_locales();
        for motion in [
            StepMotion::Stand,
            StepMotion::Step,
            StepMotion::Bend,
            StepMotion::Heels,
            StepMotion::Arms,
            StepMotion::Lean,
        ] {
            s.step_progress.motion = motion;
            let english = prompt(&s, "en").unwrap();
            for locale in locales.iter().filter(|locale| *locale != "en") {
                let cue = prompt(&s, locale).unwrap();
                assert_ne!(cue.title, english.title, "{locale} {motion:?}");
                assert_ne!(cue.detail, english.detail, "{locale} {motion:?}");
            }
        }
    }

    #[test]
    fn countdown_precedes_retry_and_short_step_allows_safe_reverse() {
        let mut s = guided();
        assert!(active(&s));
        assert_eq!(
            prompt(&s, "en").unwrap().title,
            "Stand upright and hold still"
        );
        s.step_mounting_status = Stage::NeedMoreMovement;
        s.step_progress.motion = StepMotion::Bend;
        s.step_progress.prepare_seconds = 2;
        let next = prompt(&s, "zh-Hans").unwrap();
        assert_eq!(next.title, "保持静止，2 秒后开始");
        assert_eq!(next.detail, "下一个动作 · 浅屈膝一次");
        s.step_progress.retry = 1;
        s.step_progress.prepare_seconds = 1;
        let retry = prompt(&s, "zh-Hans").unwrap();
        assert_eq!(retry.title, "保持静止，1 秒后开始");
        assert!(retry.detail.contains("请准备再做一次"));
        s.step_progress.prepare_seconds = 0;
        let now = prompt(&s, "zh-Hans").unwrap();
        assert_eq!(now.title, "现在请再做一次");
        assert!(now.detail.contains("脚跟贴地"));
        s.step_progress.motion = StepMotion::Step;
        let short = prompt(&s, "en").unwrap();
        assert!(short.detail.contains("too short"));
        assert!(short.detail.contains("backward if safe"));
    }

    #[test]
    fn recording_and_tracking_loss_replace_motion_even_during_retry() {
        let mut s = guided();
        s.step_progress.motion = StepMotion::Step;
        assert!(prompt(&s, "en").unwrap().detail.contains("left foot"));
        s.step_mounting_status = Stage::Recording;
        assert!(prompt(&s, "en").unwrap().detail.contains("Keep still"));
        s.step_mounting_status = Stage::NeedMoreMovement;
        s.step_progress.retry = 1;
        s.step_has_positional_head = false;
        let lost = prompt(&s, "en").unwrap();
        assert_eq!(
            lost.detail,
            "Needs a headset or a tracker with position tracking."
        );
        assert!(!lost.title.contains("step"));
        s.step_mounting_lifecycle = ResetLifecycle::Failed;
        s.step_mounting_status = Stage::ErrorHeadTracking;
        assert!(!active(&s));
        assert!(
            prompt(&s, "en")
                .unwrap()
                .detail
                .contains("wait for stable tracking")
        );
    }

    #[test]
    fn complete_shows_the_applied_result_without_controls() {
        let mut s = guided();
        s.step_mounting_lifecycle = ResetLifecycle::Done;
        s.step_mounting_status = Stage::Done;
        s.step_progress.bones[Bone::LeftFoot.index()] = Some(StepIssue::AppliedEstimate);
        assert!(complete(&s));
        s.step_progress.bones[Bone::RightFoot.index()] = Some(StepIssue::Applied);
        assert!(complete(&s));

        let confirmation = panel(&s, "en", Screen::Complete).unwrap();
        assert_eq!(confirmation.prompt.title, "Done!");
        assert!(confirmation.prompt.detail.contains("2 of 2"));
        assert!(confirmation.buttons.is_empty());
        assert_eq!(confirmation.motion, None);
        let pending = panel(&s, "en", Screen::Guidance).unwrap();
        assert_eq!(pending.prompt.detail, confirmation.prompt.detail);
        assert!(pending.buttons.iter().any(|b| b.action == Action::Retry));
    }

    #[test]
    fn completion_requires_a_clean_terminal_guided_result() {
        let mut s = guided();
        s.step_mounting_lifecycle = ResetLifecycle::Done;
        s.step_mounting_status = Stage::Done;
        assert!(!complete(&s));
        s.step_progress.bones[Bone::LeftFoot.index()] = Some(StepIssue::Applied);
        for issue in [
            StepIssue::Ready,
            StepIssue::ReadyEstimate,
            StepIssue::Unavailable,
        ] {
            s.step_progress.bones[Bone::RightFoot.index()] = Some(issue);
            assert!(!complete(&s));
        }
        s.step_progress.bones[Bone::RightFoot.index()] = None;
        for swap in [StepSwapStatus::Suggested, StepSwapStatus::Swapped] {
            s.step_swap = Some(swap);
            assert!(!complete(&s));
        }
        s.step_swap = None;
        for stage in [Stage::Partial, Stage::ErrorTimeout, Stage::Processing] {
            s.step_mounting_status = stage;
            assert!(!complete(&s));
        }
        s.step_mounting_status = Stage::Done;
        s.step_mounting_lifecycle = ResetLifecycle::Failed;
        assert!(!complete(&s));
        s.step_mounting_lifecycle = ResetLifecycle::Done;
        s.step_progress.algorithm = StepMountingAlgorithm::Quick;
        assert!(!complete(&s));
    }

    #[test]
    fn terminal_counts_only_applied_parts_and_names_unchanged_parts() {
        let mut s = guided();
        s.step_mounting_lifecycle = ResetLifecycle::Done;
        s.step_mounting_status = Stage::Partial;
        s.step_progress.bones[Bone::LeftUpperLeg.index()] = Some(StepIssue::AppliedEstimate);
        s.step_progress.bones[Bone::RightFoot.index()] = Some(StepIssue::ReadyEstimate);
        s.step_progress.bones[Bone::LeftFoot.index()] = Some(StepIssue::Unavailable);
        assert!(!active(&s));
        let partial = prompt(&s, "zh-Hans").unwrap();
        assert!(partial.detail.contains("3 个部位中的 1 个"));
        assert!(partial.detail.contains("左脚") && partial.detail.contains("右脚"));
        assert!(!partial.detail.contains("左大腿"));
        s.step_progress.bones[Bone::LeftUpperLeg.index()] = Some(StepIssue::Ready);
        assert!(
            prompt(&s, "en")
                .unwrap()
                .detail
                .contains("No mounting changes were applied")
        );
    }

    fn partial() -> CalibrationStatusSnapshot {
        let mut s = guided();
        s.step_mounting_lifecycle = ResetLifecycle::Done;
        s.step_mounting_status = Stage::Partial;
        s.step_progress.bones[Bone::LeftUpperLeg.index()] = Some(StepIssue::AppliedEstimate);
        s.step_progress.bones[Bone::RightLowerLeg.index()] = Some(StepIssue::Weak);
        s
    }

    #[test]
    fn details_show_the_unresolved_shin_first_and_stop_at_the_last_part() {
        let mut s = partial();
        assert!(
            panel(&s, "en", Screen::Guidance)
                .unwrap()
                .offers(Action::Details)
        );
        let first = panel(&s, "en", Screen::Details(0)).unwrap();
        assert_eq!(first.prompt.title, "Right ankle");
        assert!(first.prompt.detail.contains("direction was unclear"));
        assert!(first.prompt.detail.contains("heels flat"));
        assert!(first.offers(Action::Back) && first.offers(Action::Next));
        assert!(!first.offers(Action::Previous));
        let last = panel(&s, "en", Screen::Details(1)).unwrap();
        assert_eq!(last.prompt.title, "Left thigh");
        assert!(last.prompt.detail.contains("Applied (estimate)"));
        assert!(last.offers(Action::Previous) && !last.offers(Action::Next));
        assert!(panel(&s, "en", Screen::Details(2)).is_none());
        s.step_progress.bones[Bone::RightLowerLeg.index()] = Some(StepIssue::ReadyEstimate);
        assert!(
            panel(&s, "en", Screen::Details(0))
                .unwrap()
                .prompt
                .detail
                .contains("not applied")
        );
    }

    #[test]
    fn remeasure_requires_a_mixed_result_without_assignment_or_tracking_conflicts() {
        let mut s = partial();
        let retry = |s: &CalibrationStatusSnapshot| available(s, Action::RetryUnapplied);
        assert!(retry(&s));
        let countdown = panel(&s, "en", Screen::Countdown(Action::RetryUnapplied, 2)).unwrap();
        assert!(countdown.offers(Action::Cancel));
        let error = panel(&s, "en", Screen::Error(Action::RetryUnapplied)).unwrap();
        assert_eq!(error.prompt.title, countdown.prompt.detail);
        assert!(error.prompt.detail.contains("start mounting calibration"));
        s.step_progress.reversed[Bone::LeftUpperLeg.index()] = true;
        assert!(!retry(&s));
        s.step_progress.reversed.fill(false);
        s.step_has_positional_head = false;
        assert!(!retry(&s));
        s.step_has_positional_head = true;
        s.step_has_trackers = false;
        assert!(!retry(&s));
        s.step_has_trackers = true;
        s.step_mounting_needs_full = true;
        assert!(!retry(&s));
        s.step_mounting_needs_full = false;
        s.step_progress.algorithm = StepMountingAlgorithm::Quick;
        assert!(!retry(&s));
        s.step_progress.algorithm = StepMountingAlgorithm::Enhanced;
        s.step_progress.bones[Bone::RightLowerLeg.index()] = Some(StepIssue::Applied);
        assert!(!retry(&s));
        s.step_progress.bones.fill(Some(StepIssue::Missing));
        assert!(!retry(&s));
        let summary = panel(&s, "en", Screen::Guidance).unwrap();
        assert!(summary.prompt.detail.ends_with('…'));
        assert!(!summary.prompt.detail.contains("Right foot"));
    }

    #[test]
    fn saving_and_autobone_do_not_offer_step_actions() {
        let s = partial();
        let show = |screen| panel(&s, "en", screen).unwrap();
        let saving = show(Screen::Saving);
        assert!(saving.controls().next().is_none());
        assert!(saving.prompt.detail.is_empty());
        let failed = show(Screen::SaveFailed);
        assert_eq!(failed.prompt.detail, show(Screen::Guidance).prompt.detail);
        assert!(failed.offers(Action::RetryUnapplied) && failed.offers(Action::Details));
        let applied = show(Screen::Applied);
        assert!(applied.prompt.detail.contains("AutoBone"));
        assert!(applied.controls().next().is_none());
        let unsaved = show(Screen::ApplySaveFailed);
        assert_eq!(unsaved.prompt.title, failed.prompt.title);
        assert_eq!(unsaved.prompt.detail, applied.prompt.detail);
        for error in [failed, unsaved] {
            assert!(
                error
                    .buttons
                    .iter()
                    .map(|b| b.action)
                    .eq([Action::RetrySave, Action::Exit])
            );
        }
        assert!(
            show(Screen::ActionError)
                .controls()
                .map(|b| b.action)
                .eq([Action::Exit])
        );
    }

    #[test]
    fn side_checks_offer_only_the_matching_swap_action_instead_of_remeasurement() {
        let mut s = partial();
        for (swap, action) in [
            (StepSwapStatus::Suggested, Action::ArmSwap),
            (StepSwapStatus::Armed, Action::DisarmSwap),
            (StepSwapStatus::Swapped, Action::UndoSwap),
        ] {
            s.step_swap = Some(swap);
            let result = panel(&s, "en", Screen::Guidance).unwrap();
            assert!(
                result
                    .tools
                    .iter()
                    .map(|b| b.action)
                    .eq([Action::Details, action])
            );
            assert!(!available(&s, Action::RetryUnapplied));
        }
    }

    #[test]
    fn swapped_assignments_require_a_reset_instead_of_claiming_success() {
        let mut s = guided();
        s.step_mounting_lifecycle = ResetLifecycle::Done;
        s.step_mounting_status = Stage::Done;
        s.step_progress.bones[Bone::RightFoot.index()] = Some(StepIssue::Applied);
        assert!(prompt(&s, "en").unwrap().detail.contains("1 of 1"));
        s.step_swap = Some(StepSwapStatus::Suggested);
        assert!(
            prompt(&s, "en")
                .unwrap()
                .detail
                .contains("Right moved first")
        );
        s.step_mounting_status = Stage::Partial;
        s.step_progress.bones[Bone::RightFoot.index()] = Some(StepIssue::Unavailable);
        s.step_swap = Some(StepSwapStatus::Swapped);
        assert_eq!(
            prompt(&s, "zh-Hans").unwrap().detail,
            "已对调左右两侧。请先完整重置，再重新校准。"
        );
    }
}
