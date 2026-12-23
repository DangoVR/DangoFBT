use crate::overlay::{Action, Panel};
use dangofbt_domain::{Bone, BoneRegion};
use dangofbt_host::{CalibrationStatusSnapshot, StepSwapStatus};
use dangofbt_native_core::ui_prefs::BONE_DISPLAY_ORDER;
use dangofbt_overlay::Prompt;
use dangofbt_solver::{
    ResetLifecycle, StepIssue, StepMountingAlgorithm, StepMountingStatus as Stage,
};

use super::{I18N_STORE, Number, button, is_applied, text};

pub(super) fn can_retry(status: &CalibrationStatusSnapshot) -> bool {
    let progress = &status.step_progress;
    status.step_mounting_lifecycle == ResetLifecycle::Done
        && status.step_mounting_status == Stage::Partial
        && progress.algorithm == StepMountingAlgorithm::Enhanced
        && status.step_swap.is_none()
        && !progress.reversed.contains(&true)
        && progress.bones.iter().flatten().copied().any(is_applied)
        && progress
            .bones
            .iter()
            .flatten()
            .any(|&issue| !is_applied(issue))
}

pub(super) fn has_details(status: &CalibrationStatusSnapshot) -> bool {
    status.step_progress.algorithm == StepMountingAlgorithm::Enhanced
        && matches!(
            status.step_mounting_lifecycle,
            ResetLifecycle::Done | ResetLifecycle::Failed
        )
        && (status.step_mounting_status == Stage::Partial
            || (status.step_mounting_status == Stage::Done && status.step_swap.is_some()))
        && status.step_progress.bones.iter().any(Option::is_some)
}

pub(crate) fn part_name(locale: &str, bone: Bone) -> String {
    let mut key = String::from("body_part-");
    for (i, c) in format!("{bone:?}").chars().enumerate() {
        if i != 0 && c.is_ascii_uppercase() {
            key.push('_');
        }
        key.push(c.to_ascii_uppercase());
    }
    text(locale, &key)
}

fn side_message(swap: StepSwapStatus) -> &'static str {
    match swap {
        StepSwapStatus::Suggested => "step_mounting-side-warning",
        StepSwapStatus::Armed => "overlay-swap-armed",
        StepSwapStatus::Swapped => "step_mounting-side-swapped",
    }
}

pub(super) fn summary(status: &CalibrationStatusSnapshot, locale: &str) -> Prompt {
    if status.step_swap == Some(StepSwapStatus::Swapped) {
        return Prompt {
            title: text(locale, "step_mounting-verify-title"),
            detail: text(locale, "step_mounting-side-swapped"),
        };
    }
    let mut total = 0;
    let mut applied = 0;
    let mut unchanged = String::new();
    for bone in BONE_DISPLAY_ORDER {
        let Some(issue) = status.step_progress.bones[bone.index()] else {
            continue;
        };
        total += 1;
        if is_applied(issue) {
            applied += 1;
        } else if status.step_swap.is_none() && total - applied <= 2 {
            if !unchanged.is_empty() {
                unchanged.push_str(" · ");
            }
            unchanged.push_str(&part_name(locale, bone));
        }
    }
    let mut detail = if applied == 0 {
        text(locale, "step_mounting-result-none")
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
    if let Some(swap) = status.step_swap {
        detail.push('\n');
        detail.push_str(&text(locale, side_message(swap)));
    } else if !unchanged.is_empty() {
        detail.push('\n');
        detail.push_str(&unchanged);
        if total - applied > 2 {
            detail.push('…');
        }
    }
    Prompt {
        title: text(
            locale,
            if status.step_swap.is_some() {
                "step_mounting-verify-title"
            } else if applied == total && applied > 0 {
                "step_mounting-status-DONE"
            } else {
                "step_mounting-body-results"
            },
        ),
        detail,
    }
}

fn advice(bone: Bone, issue: StepIssue) -> &'static str {
    use BoneRegion::*;
    let arm = matches!(bone.region(), LeftArm | RightArm | LeftHand | RightHand);
    match issue {
        StepIssue::Weak | StepIssue::Inconsistent | StepIssue::Moving
            if matches!(bone, Bone::LeftLowerLeg | Bone::RightLowerLeg) =>
        {
            "step_mounting-shin-next-run"
        }
        StepIssue::Missing | StepIssue::Gap => "step_mounting-issue-Missing",
        StepIssue::Moving => "step_mounting-issue-Moving",
        StepIssue::Applied | StepIssue::AppliedEstimate | StepIssue::Unavailable => {
            if arm {
                "step_mounting-verify-arms"
            } else {
                "step_mounting-verify-description"
            }
        }
        StepIssue::Ready | StepIssue::ReadyEstimate => "step_mounting-start-new",
        StepIssue::Pending | StepIssue::Weak | StepIssue::Inconsistent => match bone.region() {
            LeftArm | RightArm | LeftHand | RightHand => "step_mounting-motion-Arms-description",
            LeftLeg | RightLeg => "step_mounting-motion-Bend-description",
            Feet | Toes => "step_mounting-motion-Heels-description",
            Torso => "step_mounting-motion-Lean-description",
            Head => "step_mounting-keep-facing",
        },
    }
}

pub(super) fn details(status: &CalibrationStatusSnapshot, locale: &str, page: u8) -> Option<Panel> {
    if !has_details(status) {
        return None;
    }
    let progress = &status.step_progress;
    let parts = BONE_DISPLAY_ORDER.iter().copied().filter_map(|bone| {
        let issue = progress.bones[bone.index()]?;
        let swap = status.step_swap.filter(|_| progress.reversed[bone.index()]);
        Some((bone, issue, swap))
    });
    let mut pages = parts
        .clone()
        .filter(|(_, issue, swap)| swap.is_some() || !is_applied(*issue))
        .chain(parts.filter(|(_, issue, swap)| swap.is_none() && is_applied(*issue)));
    let (bone, issue, swap) = pages.nth(usize::from(page))?;
    let reason = match issue {
        StepIssue::ReadyEstimate => text(locale, "step_mounting-unapplied-Ready"),
        StepIssue::Applied | StepIssue::AppliedEstimate => {
            text(locale, &format!("step_mounting-issue-{issue:?}"))
        }
        _ => text(locale, &format!("step_mounting-unapplied-{issue:?}")),
    };
    let recommendation = swap.map_or_else(|| advice(bone, issue), side_message);
    let mut tools = Vec::new();
    if page > 0 {
        tools.push(button(locale, Action::Previous));
    }
    if pages.next().is_some() {
        tools.push(button(locale, Action::Next));
    }
    Some(Panel {
        prompt: Prompt {
            title: part_name(locale, bone),
            detail: format!("{reason}\n{}", text(locale, recommendation)),
        },
        tools,
        buttons: vec![button(locale, Action::Back)],
        ..Panel::default()
    })
}
