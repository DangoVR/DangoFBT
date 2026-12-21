mod review;
#[cfg(test)]
mod tests;

use crate::overlay::{Action, Button, Panel};
use dangofbt_domain::{AutoBoneCommand, Command, JobId, ProfileEpoch};
use dangofbt_host::{AutoBonePhase, CalibrationStatusSnapshot};
use dangofbt_overlay::{HeightPose, Motion, Prompt};
use dangofbt_solver::HeightCalibrationStatus as Height;

use super::{I18N_STORE, Number};
use crate::nsh_exports::formatters::{autobone_failure_str, recording_cue};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Measurement {
    Height,
    AutoBone {
        job: JobId,
        epoch: ProfileEpoch,
        preserve_user_height: bool,
    },
}

impl Measurement {
    pub(crate) fn starting(s: &CalibrationStatusSnapshot) -> Option<Self> {
        if let Some(rec) = &s.autobone.recording {
            return Some(Self::AutoBone {
                job: s.autobone.job_id?,
                epoch: s.autobone.epoch?,
                preserve_user_height: rec.preserve_user_height,
            });
        }
        Self::Height.running(s).then_some(Self::Height)
    }

    fn matches_job(self, s: &CalibrationStatusSnapshot) -> bool {
        matches!(self, Self::AutoBone { job, epoch, .. }
            if s.autobone.job_id == Some(job) && s.autobone.epoch == Some(epoch))
    }

    pub(crate) fn running(self, s: &CalibrationStatusSnapshot) -> bool {
        match self {
            Self::Height => matches!(
                s.height_status,
                Height::RecordingFloor
                    | Height::WaitingForControllerPitch
                    | Height::WaitingForRise
                    | Height::WaitingForForwardLook
                    | Height::RecordingHeight
            ),
            Self::AutoBone { .. } => {
                self.matches_job(s)
                    && matches!(
                        s.autobone.phase,
                        AutoBonePhase::Recording | AutoBonePhase::Processing
                    )
            }
        }
    }

    fn retry(self, s: &CalibrationStatusSnapshot) -> Option<Command> {
        match self {
            Self::Height
                if matches!(
                    s.height_status,
                    Height::ErrorTimeout | Height::ErrorTooHigh | Height::ErrorTooSmall
                ) && s.arm_from_controllers_available =>
            {
                Some(Command::StartEyeMeasurement)
            }
            Self::AutoBone {
                epoch,
                preserve_user_height,
                ..
            } if matches!(
                s.autobone.phase,
                AutoBonePhase::Failed | AutoBonePhase::Ready
            ) && self.matches_job(s)
                && s.autobone.readiness.is_ready() =>
            {
                Some(Command::AutoBone(AutoBoneCommand::StartRecording {
                    preserve_user_height,
                    epoch,
                }))
            }
            _ => None,
        }
    }

    pub(crate) fn command(self, s: &CalibrationStatusSnapshot, action: Action) -> Option<Command> {
        match action {
            Action::Exit if self.running(s) => Some(match self {
                Self::Height => Command::CancelHeightCalibration,
                Self::AutoBone { job, .. } => Command::AutoBone(AutoBoneCommand::Cancel { job }),
            }),
            Action::Retry => self.retry(s),
            Action::AutoBoneApply | Action::AutoBoneDiscard
                if s.autobone.phase == AutoBonePhase::Ready && self.matches_job(s) =>
            {
                let job = s.autobone.job_id?;
                Some(Command::AutoBone(if action == Action::AutoBoneApply {
                    s.autobone.result.as_ref()?;
                    AutoBoneCommand::Apply {
                        job,
                        epoch: s.autobone.epoch?,
                    }
                } else {
                    AutoBoneCommand::Cancel { job }
                }))
            }
            _ => None,
        }
    }

    pub(super) fn panel(self, s: &CalibrationStatusSnapshot, locale: &str) -> Option<Panel> {
        let t = |key: &str| I18N_STORE.1.format(locale, key, &[]);
        let mut motion = None;
        let prompt = match self {
            Self::Height => {
                let (key, pose) = match s.height_status {
                    Height::None => return None,
                    Height::RecordingFloor => ("RECORDING_FLOOR", Some(HeightPose::TouchFloor)),
                    Height::WaitingForControllerPitch => {
                        ("WAITING_FOR_CONTROLLER_PITCH", Some(HeightPose::PointDown))
                    }
                    Height::WaitingForRise => ("WAITING_FOR_RISE", Some(HeightPose::StandTall)),
                    Height::WaitingForForwardLook => {
                        ("WAITING_FOR_FW_LOOK", Some(HeightPose::LookForward))
                    }
                    Height::RecordingHeight => ("RECORDING_HEIGHT", Some(HeightPose::StandTall)),
                    Height::ErrorTimeout => ("ERROR_TIMEOUT", None),
                    Height::ErrorTooSmall => ("ERROR_TOO_SMALL", None),
                    Height::ErrorTooHigh => ("ERROR_TOO_HIGH", None),
                    Height::Done => ("DONE", None),
                };
                motion = pose.map(Motion::Height);
                let title = if let Some(eye) = s.height_result_metres {
                    format!(
                        "{} {:.1} {}",
                        t("calibration-height-eye"),
                        f64::from(eye) * 100.0,
                        t("unit-cm")
                    )
                } else {
                    t("calibration-height-measure_vr")
                };
                let detail = if s.height_status == Height::Done {
                    t("calibration-height-eye_saved")
                } else if matches!(
                    s.height_status,
                    Height::RecordingFloor | Height::WaitingForControllerPitch
                ) && !s.arm_from_controllers_available
                {
                    t("calibration-height-devices_required")
                } else {
                    t(&format!("onboarding-user_height-calibration-{key}"))
                };
                Prompt { title, detail }
            }
            Self::AutoBone { .. } => {
                let ab = &s.autobone;
                if !self.matches_job(s) {
                    return None;
                }
                match ab.phase {
                    AutoBonePhase::Idle => return None,
                    AutoBonePhase::Recording => {
                        let (cue, seconds) = recording_cue(ab.recording.as_ref()?);
                        motion = Some(match cue {
                            "knees" | "lower" | "repeat" => Motion::Bend,
                            "left" => Motion::ReachLeft,
                            "right" => Motion::ReachRight,
                            _ => Motion::Stand,
                        });
                        let prefix = if matches!(cue, "startNeutral" | "endNeutral") {
                            "phase-"
                        } else {
                            ""
                        };
                        Prompt {
                            title: I18N_STORE.1.format(
                                locale,
                                "calibration-autobone-cue-timer",
                                &[("seconds", Number(seconds.into()))],
                            ),
                            detail: t(&format!("calibration-autobone-recording-{prefix}{cue}")),
                        }
                    }
                    AutoBonePhase::Processing => Prompt {
                        title: t("calibration-autobone-processing-title"),
                        detail: String::new(),
                    },
                    AutoBonePhase::Ready => return self.review(s, locale, 0),
                    AutoBonePhase::Failed => Prompt {
                        title: t("calibration-autobone-failure-title"),
                        detail: t(&format!(
                            "calibration-autobone-failure-{}",
                            autobone_failure_str(ab.failure?)
                        )),
                    },
                }
            }
        };
        let mut panel = Panel {
            prompt,
            motion,
            ..Panel::default()
        };
        if matches!(
            motion,
            Some(Motion::Bend | Motion::ReachLeft | Motion::ReachRight)
        ) {
            panel.tools.push(Button {
                action: Action::Replay,
                label: t("step_mounting-replay"),
            });
        }
        Some(self.with_controls(s, locale, panel))
    }

    fn with_controls(self, s: &CalibrationStatusSnapshot, locale: &str, mut panel: Panel) -> Panel {
        let t = |key: &str| I18N_STORE.1.format(locale, key, &[]);
        if self.retry(s).is_some() {
            panel.buttons.push(Button {
                action: Action::Retry,
                label: t(match self {
                    Self::Height => "settings-continuous_calibration-recorder-start_over",
                    Self::AutoBone { .. } => "calibration-autobone-redo",
                }),
            });
        }
        // Cancel is reserved for countdowns: losing controller focus sends it automatically.
        panel.buttons.push(Button {
            action: Action::Exit,
            label: t(if self.running(s) {
                "step_mounting-cancel"
            } else {
                "step_mounting-close"
            }),
        });
        panel
    }
}
