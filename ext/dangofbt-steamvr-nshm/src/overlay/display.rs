use super::{Action, Button, Panel};
use dangofbt_overlay::{Placement, Prompt, Surface};
use dangofbt_state::ConfigStore;

#[derive(Clone, Copy, Default)]
enum Setting {
    #[default]
    Distance,
    Height,
    Size,
    Opacity,
}

impl Setting {
    fn next(self) -> Self {
        match self {
            Self::Distance => Self::Height,
            Self::Height => Self::Size,
            Self::Size => Self::Opacity,
            Self::Opacity => Self::Distance,
        }
    }

    fn previous(self) -> Self {
        match self {
            Self::Distance => Self::Opacity,
            Self::Height => Self::Distance,
            Self::Size => Self::Height,
            Self::Opacity => Self::Size,
        }
    }

    fn adjusted(self, mut placement: Placement, increase: bool) -> Placement {
        let step = if increase { 1 } else { -1 };
        match self {
            Self::Distance => {
                placement.distance_cm = placement.distance_cm.saturating_add_signed(step * 10)
            }
            Self::Height => placement.height_cm += step * 5,
            Self::Size => {
                placement.width_percent = placement.width_percent.saturating_add_signed(step * 5)
            }
            Self::Opacity => {
                placement.opacity_percent = placement
                    .opacity_percent
                    .saturating_add_signed((step * 5) as i8)
            }
        }
        placement.bounded()
    }
}

pub(super) struct Display {
    config: ConfigStore,
    placement: Placement,
    setting: Option<Setting>,
    save_error: bool,
}

impl Display {
    pub(super) fn load(config: ConfigStore) -> Self {
        let placement: Placement = config
            .load_overlay_preferences()
            .ok()
            .flatten()
            .and_then(|raw| serde_json::from_str(&raw).ok())
            .unwrap_or_default();
        Self {
            config,
            placement: placement.bounded(),
            setting: None,
            save_error: false,
        }
    }

    pub(super) const fn placement(&self) -> Placement {
        self.placement
    }

    pub(super) fn close(&mut self) {
        self.setting = None;
    }

    pub(super) fn handle(&mut self, action: Action) -> bool {
        if action == Action::Settings {
            self.setting = Some(Setting::default());
            return true;
        }
        let Some(setting) = self.setting else {
            return false;
        };
        self.save_error = false;
        match action {
            Action::Back => self.close(),
            Action::Next => self.setting = Some(setting.next()),
            Action::Previous => self.setting = Some(setting.previous()),
            Action::Decrease | Action::Increase | Action::Defaults | Action::TogglePin => {
                let value = match action {
                    Action::Defaults => Placement::default(),
                    Action::TogglePin => Placement {
                        pinned: !self.placement.pinned,
                        ..self.placement
                    },
                    _ => setting.adjusted(self.placement, action == Action::Increase),
                };
                let json = serde_json::to_vec(&value).expect("integer placement");
                if self.config.save_overlay_preferences(&json).is_ok() {
                    self.placement = value;
                } else {
                    self.save_error = true;
                }
            }
            _ => return false,
        }
        true
    }

    pub(super) fn panel(
        &self,
        mut content: Panel,
        allow_settings: bool,
        t: impl Fn(&str) -> String,
    ) -> Panel {
        if content.surface == Surface::Notification {
            content.placement.opacity_percent = self.placement.opacity_percent;
            return content;
        }
        let button = |action, key| Button {
            action,
            label: t(key),
        };
        let p = self.placement;
        if let Some(setting) = self.setting {
            let (key, value) = match setting {
                Setting::Distance => (
                    "overlay-distance",
                    format!("{} {}", p.distance_cm, t("unit-cm")),
                ),
                Setting::Height => (
                    "overlay-height",
                    format!("{:+} {}", p.height_cm, t("unit-cm")),
                ),
                Setting::Size => ("overlay-size", format!("{}%", p.width_percent)),
                Setting::Opacity => ("overlay-opacity", format!("{}%", p.opacity_percent)),
            };
            let mut detail = value;
            if self.save_error {
                detail.push('\n');
                detail.push_str(&t("overlay-display-error"));
            } else if p.pinned {
                detail.push('\n');
                detail.push_str(&t("overlay-drag"));
            }
            let mut buttons = Vec::with_capacity(3);
            for (action, label) in [(Action::Decrease, "−"), (Action::Increase, "+")] {
                if setting.adjusted(p, action == Action::Increase) != p {
                    buttons.push(Button {
                        action,
                        label: label.into(),
                    });
                }
            }
            buttons.push(button(Action::Back, "overlay-back"));
            let mut tools = vec![
                button(Action::Previous, "overlay-previous"),
                button(Action::Next, "overlay-next"),
                button(
                    Action::TogglePin,
                    if p.pinned {
                        "overlay-unpin"
                    } else {
                        "overlay-pin"
                    },
                ),
            ];
            if p != Placement::default() {
                tools.push(button(Action::Defaults, "overlay-defaults"));
            }
            content = Panel {
                prompt: Prompt {
                    title: t(key),
                    detail,
                },
                buttons,
                tools,
                ..Panel::default()
            };
        } else if allow_settings && content.tools.len() < 4 {
            content
                .tools
                .push(button(Action::Settings, "overlay-display"));
        }
        content.placement = p;
        if content.controls().next().is_some() {
            content.input_hint = t("overlay-input-unavailable");
        }
        content
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn notifications_use_only_guide_opacity_even_while_editing_placement() {
        let mut display = Display::load(ConfigStore::new(std::env::current_exe().unwrap()));
        display.placement = Placement {
            pinned: true,
            distance_cm: 80,
            height_cm: -5,
            width_percent: 95,
            opacity_percent: 85,
        };
        display.handle(Action::Settings);
        let alert = Panel {
            surface: Surface::Notification,
            ..Panel::default()
        };
        let panel = display.panel(alert, false, str::to_owned);
        assert_eq!(panel.surface, Surface::Notification);
        assert!(panel.controls().next().is_none());
        assert_eq!(
            panel.placement,
            Placement {
                opacity_percent: 85,
                ..Placement::default()
            }
        );
    }

    #[test]
    fn adjustments_are_bounded_persisted_and_reversible() {
        let dir = std::env::temp_dir().join(format!("dango-display-{}", std::process::id()));
        let load = || Display::load(ConfigStore::new(&dir));
        let mut display = load();
        assert!(!display.handle(Action::Next));
        assert!(display.handle(Action::Settings));
        for _ in 0..7 {
            display.handle(Action::Decrease);
        }
        let panel = display.panel(Panel::default(), true, str::to_owned);
        assert!(!panel.offers(Action::Decrease));
        assert_eq!(panel.placement.distance_cm, 80);
        for _ in 0..3 {
            display.handle(Action::Next);
            display.handle(Action::Decrease);
        }
        assert_eq!(
            load().placement,
            Placement {
                distance_cm: 80,
                height_cm: -5,
                width_percent: 95,
                opacity_percent: 95,
                pinned: false,
            }
        );
        display.handle(Action::TogglePin);
        assert!(load().placement.pinned);
        let pinned = display.panel(Panel::default(), true, str::to_owned);
        assert!(pinned.tools.iter().any(|b| b.label == "overlay-unpin"));
        assert!(pinned.prompt.detail.contains("overlay-drag"));
        display.handle(Action::Defaults);
        assert_eq!(load().placement, Placement::default());
        assert!(display.handle(Action::Back));
        assert!(!display.handle(Action::Back));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn failed_write_leaves_the_last_visible_position_in_place() {
        let mut display = Display::load(ConfigStore::new(std::env::current_exe().unwrap()));
        display.handle(Action::Settings);
        display.handle(Action::Increase);
        let panel = display.panel(Panel::default(), true, str::to_owned);
        assert!(panel.prompt.detail.contains("overlay-display-error"));
        assert_eq!(panel.placement, Placement::default());
    }
}
