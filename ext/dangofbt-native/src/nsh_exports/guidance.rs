mod proportions;

use dangofbt_domain::Bone;
use dangofbt_host::{CalibrationStatusSnapshot, StepSwapStatus};
use dangofbt_overlay::{Action, Button, Motion, Panel, Prompt};
use dangofbt_solver::{
    ResetLifecycle, StepIssue, StepMotion, StepMountingAlgorithm, StepMountingStatus as Stage,
};
pub(crate) use proportions::Measurement;

use super::i18n_glue::I18N_STORE;
use crate::i18n::FluentValue::Number;

#[cfg(windows)]
pub(crate) fn locale() -> String {
    let config = dangofbt_state::ConfigStore::new(crate::runtime_singleton::config_dir());
    let mut preferences = super::ui_state::load_preferences(&config);
    let Some(serde_json::Value::String(locale)) = preferences.remove("locale") else {
        unreachable!("load_preferences normalizes the locale")
    };
    locale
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
    Complete,
    Countdown(Action, u32),
    Canceled,
    ResetDone,
    Error(Action),
}

pub(crate) fn available(status: &CalibrationStatusSnapshot, action: Action) -> bool {
    match action {
        Action::Retry | Action::FullReset => {
            status.step_has_positional_head
                && status.step_has_trackers
                && (action == Action::FullReset || !status.step_mounting_needs_full)
        }
        Action::Exit => true,
        Action::Cancel => false,
    }
}

fn label(action: Action) -> &'static str {
    match action {
        Action::Retry => "step_mounting-start-new",
        Action::FullReset => "reset-full",
        Action::Exit => "android-notification-exit",
        Action::Cancel => "step_mounting-cancel",
    }
}

pub(crate) fn panel(
    status: &CalibrationStatusSnapshot,
    locale: &str,
    screen: Screen,
) -> Option<Panel> {
    let t = |key: &str| I18N_STORE.1.format(locale, key, &[]);
    let button = |action| Button {
        action,
        label: t(label(action)),
    };
    let mut motion = None;
    let prompt = match screen {
        Screen::Measurement(measurement) => return measurement.panel(status, locale),
        Screen::Guidance => {
            let prompt = prompt(status, locale)?;
            if active(status)
                && available(status, Action::FullReset)
                && status.step_progress.prepare_seconds == 0
                && matches!(
                    status.step_mounting_status,
                    Stage::WaitingForMovement | Stage::NeedMoreMovement
                )
            {
                motion = Some(match status.step_progress.motion {
                    StepMotion::Stand => Motion::Stand,
                    StepMotion::Step => Motion::Step,
                    StepMotion::Bend => Motion::Bend,
                    StepMotion::Heels => Motion::Heels,
                    StepMotion::Arms => Motion::Arms,
                    StepMotion::Lean => Motion::Lean,
                });
            }
            prompt
        }
        Screen::Complete => {
            return Some(Panel {
                prompt: result(status, locale),
                motion: None,
                buttons: Vec::new(),
            });
        }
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
                motion: None,
                buttons: vec![button(Action::Cancel)],
            });
        }
        Screen::Error(action) => Prompt {
            title: t(label(action)),
            detail: t(match action {
                Action::Retry => "step_mounting-error-start",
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
    let buttons = [Action::Retry, Action::FullReset, Action::Exit]
        .into_iter()
        .filter(|&action| available(status, action))
        .map(button)
        .collect();
    Some(Panel {
        prompt,
        motion,
        buttons,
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
    let t = |key: &str| I18N_STORE.1.format(locale, key, &[]);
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
        Stage::Done | Stage::Partial => result(status, locale),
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

fn result(status: &CalibrationStatusSnapshot, locale: &str) -> Prompt {
    let t = |key: &str| I18N_STORE.1.format(locale, key, &[]);
    if status.step_swap == Some(StepSwapStatus::Swapped) {
        return Prompt {
            title: t("step_mounting-verify-title"),
            detail: t("step_mounting-side-swapped"),
        };
    }
    let mut total = 0;
    let mut applied = 0;
    let mut unchanged = String::new();
    for bone in Bone::ALL {
        let Some(issue) = status.step_progress.bones[bone.index()] else {
            continue;
        };
        total += 1;
        if is_applied(issue) {
            applied += 1;
            continue;
        }
        let mut key = String::from("body_part-");
        for (i, c) in format!("{bone:?}").chars().enumerate() {
            if i != 0 && c.is_ascii_uppercase() {
                key.push('_');
            }
            key.push(c.to_ascii_uppercase());
        }
        if !unchanged.is_empty() {
            unchanged.push_str(" · ");
        }
        unchanged.push_str(&t(&key));
    }
    let mut detail = if applied == 0 {
        t("step_mounting-result-none")
    } else {
        I18N_STORE.1.format(
            locale,
            if applied == total {
                "step_mounting-result-applied"
            } else {
                "step_mounting-result-partial"
            },
            &[
                ("applied", Number(applied.into())),
                ("total", Number(total.into())),
            ],
        )
    };
    if !unchanged.is_empty() {
        detail.push('\n');
        detail.push_str(&unchanged);
    }
    if status.step_swap.is_some() {
        detail.push('\n');
        detail.push_str(&t("step_mounting-side-warning"));
    }
    Prompt {
        title: t(
            if applied == total && applied > 0 && status.step_swap.is_none() {
                "step_mounting-status-DONE"
            } else {
                "step_mounting-body-results"
            },
        ),
        detail,
    }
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
            Some(Command::StartHeightCalibration)
        ));
        s.height_status = H::Done;
        s.height_result_metres = Some(1.435824);
        assert!(show(&s).prompt.title.contains("153.4"));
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
        assert!(ready.prompt.detail.contains("DangoFBT"));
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
        s.step_progress.prepare_seconds = 0;
        s.step_mounting_status = Stage::Recording;
        assert_eq!(show(&s).motion, None);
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

    fn guided() -> CalibrationStatusSnapshot {
        CalibrationStatusSnapshot {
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
