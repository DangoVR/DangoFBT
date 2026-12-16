use super::*;
use crate::nsh_exports::guidance;
use crate::overlay::{Button, Panel};
use dangofbt_state::{ConfigStore, HandSlotClass, MountingMethod, hand_side_for_bone};

const MODES: [(Action, &str, &str); 3] = [
    (
        Action::ModeGuided,
        "enhanced",
        "settings-general-step_mounting_algorithm-enhanced",
    ),
    (
        Action::ModeQuick,
        "quick",
        "settings-general-step_mounting_algorithm-quick",
    ),
    (
        Action::ModeClassic,
        "classic",
        "settings-general-step_mounting_algorithm-classic",
    ),
];
const PICKS: [Action; 3] = [Action::SelectBone, Action::SelectBone2, Action::SelectBone3];

pub(super) enum Edit {
    Modes,
    Profiles(Profiles),
    Switch(Profiles),
    Assign(Assignment),
    Confirm(Assignment, Option<Bone>, Option<TrackerKey>),
}

pub(super) struct Profiles {
    names: Vec<String>,
    index: usize,
}

pub(super) struct Assignment {
    device: DevicePage,
    from: Option<Bone>,
    first: usize,
}

impl Assignment {
    fn row<'a>(&self, overview: &'a OverviewSnapshot) -> Option<&'a TrackerSummary> {
        let row = &overview.trackers[self.device.index(overview)?];
        (row.assigned_bone == self.from).then_some(row)
    }

    fn displaced(&self, overview: &OverviewSnapshot, bone: Option<Bone>) -> Option<TrackerKey> {
        let bone = bone?;
        let row = self.row(overview)?;
        overview
            .trackers
            .iter()
            .find(|other| {
                other.key != row.key
                    && other.assigned_bone == Some(bone)
                    && (hand_side_for_bone(bone).is_none()
                        || HandSlotClass::for_identity(&other.identity)
                            == HandSlotClass::for_identity(&row.identity))
            })
            .map(|other| other.key)
    }
}

impl Edit {
    pub(super) fn profiles(engine: &EngineHandle, overview: &OverviewSnapshot) -> Self {
        let mut names = ConfigStore::new(engine.config_dir()).list_user_profiles();
        let index = names
            .iter()
            .position(|name| name == overview.active_user_profile.as_ref())
            .unwrap_or_else(|| {
                names.push(overview.active_user_profile.to_string());
                names.len() - 1
            });
        Self::Profiles(Profiles { names, index })
    }

    pub(super) fn assignment(overview: &OverviewSnapshot, device: DevicePage) -> Page {
        let Some(index) = device.index(overview) else {
            return Page::Devices(Some(device));
        };
        let from = overview.trackers[index].assigned_bone;
        let first = from.map_or(0, Bone::index) / PICKS.len() * PICKS.len();
        Page::Edit(
            overview.profile_epoch,
            Self::Assign(Assignment {
                device,
                from,
                first,
            }),
        )
    }

    pub(super) fn advance(
        self,
        engine: &EngineHandle,
        overview: &OverviewSnapshot,
        action: Action,
    ) -> Page {
        let epoch = overview.profile_epoch;
        let next = match (self, action) {
            (Self::Modes, Action::Back) | (Self::Profiles(_), Action::Back) => {
                return Page::Calibrate;
            }
            (Self::Modes, choice) => {
                let Some(&(_, value, _)) = MODES.iter().find(|m| m.0 == choice) else {
                    return Page::Edit(epoch, Self::Modes);
                };
                let snapshot = engine.persistent_snapshot();
                let settings = snapshot.settings();
                let set = |key: &str, value: &str| {
                    apply(
                        engine,
                        Command::SetEngineSetting {
                            key: key.into(),
                            json: format!("\"{value}\"").into(),
                        },
                    )
                };
                if (!settings
                    .step_mounting_algorithm()
                    .eq_ignore_ascii_case(value)
                    && !set("stepMountingAlgorithm", value))
                    || (settings.mounting_method() != MountingMethod::Step
                        && !set("mountingMethod", "step"))
                {
                    return Page::Feedback("mounting_method-step", "overlay-action-error");
                }
                Self::Modes
            }
            (Self::Profiles(mut profiles), Action::Next | Action::Previous) => {
                profiles.index = if action == Action::Next {
                    (profiles.index + 1).min(profiles.names.len() - 1)
                } else {
                    profiles.index.saturating_sub(1)
                };
                Self::Profiles(profiles)
            }
            (Self::Profiles(profiles), Action::SelectProfile)
                if profiles.names[profiles.index] != overview.active_user_profile.as_ref() =>
            {
                Self::Switch(profiles)
            }
            (Self::Switch(profiles), Action::Back) => Self::Profiles(profiles),
            (Self::Switch(mut profiles), Action::Confirm) => {
                let name = profiles.names.swap_remove(profiles.index);
                return if apply(engine, Command::SwitchUserProfile(name.into_boxed_str())) {
                    Page::Calibrate
                } else {
                    Page::Feedback("settings-profiles-user", "settings-profiles-error-failed")
                };
            }
            (Self::Assign(edit), Action::Back) => return Page::Devices(Some(edit.device)),
            (Self::Assign(mut edit), Action::Next | Action::Previous) => {
                if action == Action::Previous {
                    edit.first = edit.first.saturating_sub(PICKS.len());
                } else if edit.first + PICKS.len() < Bone::ALL.len() {
                    edit.first += PICKS.len();
                }
                Self::Assign(edit)
            }
            (Self::Assign(edit), choice) => {
                let bone = if choice == Action::Unassign {
                    None
                } else if let Some(i) = PICKS.iter().position(|a| *a == choice)
                    && let Some(&bone) = Bone::ALL.get(edit.first + i)
                {
                    Some(bone)
                } else {
                    return Page::Edit(epoch, Self::Assign(edit));
                };
                if edit.from == bone || edit.row(overview).is_none() {
                    return Page::Devices(Some(edit.device));
                }
                let displaced = edit.displaced(overview, bone);
                Self::Confirm(edit, bone, displaced)
            }
            (Self::Confirm(edit, ..), Action::Back) => Self::Assign(edit),
            (Self::Confirm(edit, bone, displaced), Action::Confirm) => {
                return if edit.row(overview).is_some()
                    && edit.displaced(overview, bone) == displaced
                    && apply(
                        engine,
                        Command::AssignTracker {
                            tracker: edit.device.key,
                            epoch,
                            bone,
                        },
                    ) {
                    Page::Devices(Some(edit.device))
                } else {
                    Page::Feedback(
                        "tracker-settings-assignment_section",
                        "overlay-action-error",
                    )
                };
            }
            (other, _) => other,
        };
        Page::Edit(epoch, next)
    }

    pub(super) fn panel(
        &self,
        engine: &EngineHandle,
        overview: &OverviewSnapshot,
        locale: &str,
    ) -> Panel {
        let t = |key| guidance::text(locale, key);
        let button = |action, key| Button {
            action,
            label: t(key),
        };
        let back = button(Action::Back, "overlay-back");
        let mut panel = Panel::default();
        let part = |bone: Option<Bone>| {
            bone.map_or_else(|| t("body_part-NONE"), |b| guidance::part_name(locale, b))
        };
        match self {
            Self::Modes => {
                panel.prompt.title = t("settings-general-step_mounting_algorithm");
                let snapshot = engine.persistent_snapshot();
                let settings = snapshot.settings();
                panel.prompt.detail = match settings.mounting_method() {
                    MountingMethod::Manual => t("mounting_method-manual"),
                    MountingMethod::Pose => t("mounting_method-pose"),
                    MountingMethod::Unknown => {
                        t("settings-general-step_mounting_algorithm-description")
                    }
                    MountingMethod::Step => String::new(),
                };
                for (action, value, key) in MODES {
                    if settings.mounting_method() == MountingMethod::Step
                        && settings
                            .step_mounting_algorithm()
                            .eq_ignore_ascii_case(value)
                    {
                        panel.prompt.detail = t(key);
                    }
                    panel.buttons.push(button(action, key));
                }
                panel.tools.push(back);
            }
            Self::Profiles(profiles) => {
                let i = profiles.index;
                let name = &profiles.names[i];
                panel.prompt.title = t("settings-profiles-user");
                panel.prompt.detail = format!("{name}\n{} / {}", i + 1, profiles.names.len());
                if name == overview.active_user_profile.as_ref() {
                    panel.prompt.title = t("settings-profiles-active");
                } else {
                    panel
                        .buttons
                        .push(button(Action::SelectProfile, "mounting_method-select"));
                }
                if i > 0 {
                    panel
                        .buttons
                        .push(button(Action::Previous, "overlay-previous"));
                }
                if i + 1 < profiles.names.len() {
                    panel.buttons.push(button(Action::Next, "overlay-next"));
                }
                panel.buttons.push(back);
            }
            Self::Switch(profiles) => {
                panel.prompt.title = t("settings-profiles-user");
                panel.prompt.detail = format!(
                    "{} → {}",
                    overview.active_user_profile, profiles.names[profiles.index]
                );
                panel.buttons = vec![
                    button(
                        Action::Confirm,
                        "settings-osc-vrchat-status-oscquery-switch",
                    ),
                    back,
                ];
            }
            Self::Assign(edit) | Self::Confirm(edit, ..) => {
                let Some(row) = edit.row(overview) else {
                    panel.prompt.title = t("tracker-settings-assignment_section");
                    panel.prompt.detail = t("overlay-action-error");
                    panel.buttons.push(back);
                    return panel;
                };
                panel.prompt.title = panels::tracker_prompt(engine, locale, row).title;
                if let Self::Confirm(_, bone, displaced) = self {
                    panel.prompt.detail = format!("{} → {}", part(edit.from), part(*bone));
                    if edit.displaced(overview, *bone) != *displaced {
                        panel.prompt.detail = t("overlay-action-error");
                    } else if let Some(other) = displaced {
                        panel.prompt.detail.push_str(&format!(
                            "\n{} #{}",
                            t("onboarding-assign_trackers-replace_confirm"),
                            other.slot + 1
                        ));
                        panel.buttons.push(button(
                            Action::Confirm,
                            "onboarding-assign_trackers-replace_confirm",
                        ));
                    } else {
                        panel
                            .buttons
                            .push(button(Action::Confirm, "calibration-proportions-apply"));
                    }
                    panel.buttons.push(back);
                    return panel;
                }
                panel.prompt.detail = format!(
                    "{} · {} / {}",
                    part(edit.from),
                    edit.first / PICKS.len() + 1,
                    Bone::ALL.len().div_ceil(PICKS.len())
                );
                for (action, &bone) in PICKS.into_iter().zip(&Bone::ALL[edit.first..]) {
                    panel.buttons.push(Button {
                        action,
                        label: guidance::part_name(locale, bone),
                    });
                }
                if edit.first > 0 {
                    panel
                        .tools
                        .push(button(Action::Previous, "overlay-previous"));
                }
                if edit.first + PICKS.len() < Bone::ALL.len() {
                    panel.tools.push(button(Action::Next, "overlay-next"));
                }
                if edit.from.is_some() {
                    panel.tools.push(button(
                        Action::Unassign,
                        "body_assignment_menu-unassign_tracker",
                    ));
                }
                panel.tools.push(back);
            }
        }
        panel
    }
}
