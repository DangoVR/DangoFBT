use std::time::Instant;

use dangofbt_domain::ProfileEpoch;
use dangofbt_host::{AutoBonePhase, CalibrationStatusSnapshot, EngineHandle};
use dangofbt_overlay::{Prompt, Surface, SystemEvent};
use dangofbt_solver::ResetLifecycle;
use dangofbt_state::ConfigStore;

use super::{
    Action, Button, Click, Panel, Update, actions::Session, display::Display, menu::MenuState,
    notifications::Notifications,
};
use crate::nsh_exports::guidance::{self, Measurement, Screen};

#[derive(PartialEq, Eq)]
enum Page {
    Standby,
    Menu,
    AwaitClose,
    Guidance,
    Results(u8),
}

struct LastResult {
    profile: ProfileEpoch,
    run: Option<Measurement>,
    status: CalibrationStatusSnapshot,
}

impl LastResult {
    fn panel(&self, locale: &str, page: u8) -> Option<Panel> {
        let screen = match self.run {
            Some(run @ Measurement::AutoBone { .. })
                if self.status.autobone.phase == AutoBonePhase::Ready =>
            {
                Screen::Review(run, page)
            }
            Some(run) => Screen::Measurement(run),
            None if page == 0 => Screen::Guidance,
            None => Screen::Details(page - 1),
        };
        let mut panel = guidance::panel(&self.status, locale, screen)?;
        panel
            .tools
            .retain(|b| matches!(b.action, Action::Next | Action::Previous | Action::Details));
        panel.buttons = vec![back(locale)];
        Some(panel)
    }
}

fn back(locale: &str) -> Button {
    Button {
        action: Action::Back,
        label: guidance::text(locale, "overlay-back"),
    }
}

pub(super) struct App {
    menu: MenuState,
    display: Display,
    notifications: Notifications,
    dashboard: bool,
    tab: bool,
    page: Page,
    session: Option<Session>,
    was_running: bool,
    last: Option<LastResult>,
}

impl App {
    pub(super) fn new(config: ConfigStore) -> Self {
        Self {
            menu: MenuState::default(),
            display: Display::load(config),
            notifications: Notifications::default(),
            dashboard: true,
            tab: false,
            page: Page::Standby,
            session: None,
            was_running: false,
            last: None,
        }
    }

    pub(super) fn set_features(&mut self, dashboard: bool, guide: bool) {
        if self.dashboard != dashboard {
            self.dashboard = dashboard;
            self.tab = false;
            self.notifications = Notifications::default();
            if self.page != Page::Guidance {
                self.leave_menu();
            } else if let Some(session) = &mut self.session {
                session.cancel_countdown();
            }
        }
        if self.menu.guide_enabled() != guide {
            self.menu.set_guide_enabled(guide);
            if !guide {
                self.session = None;
                self.last = None;
                self.was_running = false;
                if matches!(
                    self.page,
                    Page::Guidance | Page::Results(_) | Page::AwaitClose
                ) {
                    self.leave_menu();
                }
            }
        }
    }

    pub(super) fn needs_helper(&self, engine: &EngineHandle) -> bool {
        if self.dashboard || self.page == Page::Guidance {
            return true;
        }
        if !self.menu.guide_enabled() {
            return false;
        }
        let status = engine.calibration_status();
        guidance::active(&status) || Measurement::starting(&status).is_some()
    }

    pub(super) fn standby(&self) -> bool {
        self.page == Page::Standby
    }

    pub(super) fn disconnect(&mut self) {
        self.tab = false;
        self.notifications = Notifications::default();
        self.leave_menu();
    }

    fn leave_menu(&mut self) {
        self.menu.home();
        self.display.close();
        if let Some(session) = &mut self.session {
            session.cancel_countdown();
        }
        self.page = if self.was_running {
            Page::Guidance
        } else if self.tab {
            Page::Menu
        } else {
            Page::Standby
        };
    }

    pub(super) fn system(&mut self, engine: &EngineHandle, event: SystemEvent, now: Instant) {
        if !self.dashboard {
            return;
        }
        match event {
            SystemEvent::DashboardOpened => {
                self.tab = true;
                self.leave_menu();
            }
            SystemEvent::DashboardClosed | SystemEvent::DashboardTabLeft => {
                self.tab = false;
                if event == SystemEvent::DashboardClosed && self.page == Page::AwaitClose {
                    self.page = Page::Menu;
                    if self.menu.advance(
                        engine,
                        &engine.calibration_status(),
                        Some(Action::Start),
                        now,
                    ) {
                        return;
                    }
                }
                self.leave_menu();
            }
            SystemEvent::ToggleMenu if !self.tab => {
                let open = matches!(self.page, Page::Standby | Page::Guidance);
                self.leave_menu();
                if open {
                    self.page = Page::Menu;
                }
            }
            SystemEvent::ToggleMenu => {}
        }
    }

    fn follow(&mut self, engine: &EngineHandle, status: &CalibrationStatusSnapshot) {
        let run = Measurement::starting(status);
        let running = guidance::active(status)
            || run.is_some()
            || self
                .session
                .as_ref()
                .and_then(|s| s.measurement)
                .is_some_and(|m| m.running(status));
        if running
            && (!self.was_running
                || self.session.as_ref().is_none_or(|s| {
                    s.attempt() != status.step_attempt_id
                        || run.is_some() && s.measurement != run
                        || guidance::active(status) && s.measurement.is_some()
                }))
        {
            let mut session = Session::new(engine, status.step_attempt_id);
            session.measurement = run;
            self.session = Some(session);
            self.page = Page::Guidance;
            self.menu.home();
            self.display.close();
        }
        if self.was_running
            && !running
            && let Some(session) = &self.session
        {
            self.display.close();
            let valid = match session.measurement {
                Some(Measurement::AutoBone { .. }) => matches!(
                    status.autobone.phase,
                    AutoBonePhase::Ready | AutoBonePhase::Failed
                ),
                Some(Measurement::Height) => {
                    status.height_status != dangofbt_solver::HeightCalibrationStatus::None
                }
                None => matches!(
                    status.step_mounting_lifecycle,
                    ResetLifecycle::Done | ResetLifecycle::Failed
                ),
            };
            if valid && session.profile() == engine.overview_snapshot().profile_epoch {
                self.last = Some(LastResult {
                    profile: session.profile(),
                    run: session.measurement,
                    status: status.clone(),
                });
            }
        }
        self.was_running = running;
    }

    pub(super) fn panel(
        &mut self,
        engine: &EngineHandle,
        s: &CalibrationStatusSnapshot,
        locale: &str,
        now: Instant,
    ) -> (u64, Panel) {
        if self.menu.guide_enabled() {
            self.follow(engine, s);
        }
        if self.page == Page::Menu && self.menu.confirmed(engine, now) {
            self.leave_menu();
        }
        let t = |key: &str| guidance::text(locale, key);
        let guided = if self.page == Page::Guidance {
            self.session
                .as_mut()
                .and_then(|session| session.view(engine, s, now))
                .and_then(|screen| guidance::panel(s, locale, screen))
        } else {
            None
        };
        if self.page == Page::Guidance && guided.is_none() {
            self.display.close();
            self.menu.home();
            self.page = if self.tab { Page::Menu } else { Page::Standby };
        }
        let notification = if self.dashboard {
            let idle = self.standby() && (!self.menu.guide_enabled() || !super::menu::busy(s));
            self.notifications
                .update(&engine.overview_snapshot(), locale, now, idle)
        } else {
            None
        };
        let mut content = if self.display.is_open() {
            Panel::default()
        } else {
            match self.page {
                Page::Standby => {
                    return (
                        0,
                        notification.map_or_else(
                            || Panel {
                                surface: Surface::Dashboard,
                                ..Panel::default()
                            },
                            |alert| self.display.panel(alert, false, t),
                        ),
                    );
                }
                Page::Menu => self.menu.panel(engine, s, locale, now),
                Page::Guidance => guided.expect("visible session"),
                Page::AwaitClose => Panel {
                    prompt: Prompt {
                        title: t("overlay-ready"),
                        detail: t("overlay-close-dashboard"),
                    },
                    buttons: vec![Button {
                        action: Action::Cancel,
                        label: t("step_mounting-cancel"),
                    }],
                    ..Panel::default()
                },
                Page::Results(page) => self
                    .last
                    .as_ref()
                    .filter(|last| last.profile == engine.overview_snapshot().profile_epoch)
                    .and_then(|last| last.panel(locale, page))
                    .unwrap_or_else(|| Panel {
                        prompt: Prompt {
                            title: t("overlay-results"),
                            detail: t("overlay-no-results"),
                        },
                        buttons: vec![back(locale)],
                        ..Panel::default()
                    }),
            }
        };
        if self.page == Page::Menu && self.menu.is_home() {
            if self.tab {
                content
                    .buttons
                    .retain(|button| button.action != Action::Exit);
            }
            if self.was_running
                && let Some(button) = content
                    .tools
                    .iter_mut()
                    .find(|b| b.action == Action::Results)
            {
                button.label = t("overlay-calibration-active");
            }
        }
        let guidance = self.page == Page::Guidance;
        let allow_settings = guidance && content.offers(Action::Exit);
        let mut panel = self.display.panel(content, allow_settings, t);
        panel.locale = locale.to_owned();
        panel.replay = panel.offers(Action::Replay).then_some(Action::Replay);
        panel.surface = if self.tab {
            Surface::Dashboard
        } else if guidance
            && self
                .session
                .as_ref()
                .is_some_and(|s| s.measurement.is_none())
        {
            Surface::Floating
        } else {
            Surface::Centered
        };
        (if guidance { s.step_attempt_id } else { 0 }, panel)
    }

    pub(super) fn accepts(&self, update: &Update, click: Click) -> bool {
        if self.page == Page::Guidance {
            return self
                .session
                .as_ref()
                .is_some_and(|s| s.accepts(update, click));
        }
        let cancel = self.menu.counting_down() && click.action == Action::Cancel;
        !self.standby()
            && self.menu.allows(click.action)
            && click.attempt == update.attempt
            && (click.revision == update.revision || cancel && click.revision < update.revision)
            && update.panel.offers(click.action)
    }

    pub(super) fn due(&self, now: Instant) -> bool {
        match self.page {
            Page::Menu => self.menu.due(now),
            Page::Guidance => self.session.as_ref().is_some_and(|s| s.due(now)),
            _ => false,
        }
    }

    pub(super) fn advance(
        &mut self,
        engine: &EngineHandle,
        s: &CalibrationStatusSnapshot,
        click: Option<Click>,
        now: Instant,
    ) {
        let action = click.map(|c| c.action);
        if action.is_some_and(|a| !self.menu.allows(a)) {
            return;
        }
        if action.is_some_and(|a| self.display.handle(a)) {
            if let Some(session) = &mut self.session {
                session.interact(now);
            }
            return;
        }
        match self.page {
            Page::Standby => {}
            Page::Guidance => {
                if let Some(session) = &mut self.session
                    && !session.advance(engine, s, click, now)
                {
                    self.was_running = false;
                    self.leave_menu();
                }
            }
            Page::Menu if self.tab && action.is_some_and(|a| self.menu.starts_measurement(a)) => {
                self.page = Page::AwaitClose
            }
            Page::AwaitClose => self.page = Page::Menu,
            Page::Menu if action == Some(Action::Results) => {
                if let Some(session) = &mut self.session
                    && (self.was_running || session.can_reopen(engine, s))
                {
                    session.reopen(now);
                    self.page = Page::Guidance;
                } else {
                    self.page = Page::Results(0);
                }
            }
            Page::Menu => {
                if !self.menu.advance(engine, s, action, now) {
                    self.leave_menu();
                }
            }
            Page::Results(page) => {
                self.page = match action {
                    Some(Action::Next | Action::Details) => Page::Results(page.saturating_add(1)),
                    Some(Action::Previous) => Page::Results(page.saturating_sub(1)),
                    _ if page > 0 && self.last.as_ref().is_some_and(|last| last.run.is_none()) => {
                        Page::Results(0)
                    }
                    _ => Page::Menu,
                };
            }
        }
    }
}
