use std::time::Instant;

use dangofbt_host::{AutoBonePhase, CalibrationStatusSnapshot, EngineHandle};
use dangofbt_native_core::ui_prefs::OverlayPreferences;
use dangofbt_overlay::Surface;
use dangofbt_solver::ResetLifecycle;
use dangofbt_state::ConfigStore;

use super::{
    Action, Click, Panel, Update, actions::Session, display::Display, notifications::Notifications,
};
use crate::guidance::{self, Measurement};

pub(super) struct App {
    display: Display,
    notifications: Notifications,
    dashboard: bool,
    guide: bool,
    notifications_suppressed: bool,
    session: Option<Session>,
    was_running: bool,
}

impl App {
    pub(super) fn new(config: ConfigStore) -> Self {
        Self {
            display: Display::load(config),
            notifications: Notifications::default(),
            dashboard: true,
            guide: true,
            notifications_suppressed: false,
            session: None,
            was_running: false,
        }
    }

    pub(super) fn set_notifications_suppressed(&mut self, suppressed: bool) {
        self.notifications_suppressed = suppressed;
    }

    pub(super) fn set_features(&mut self, prefs: &OverlayPreferences) {
        self.notifications.set_preferences(prefs);
        if self.dashboard != prefs.dashboard {
            self.dashboard = prefs.dashboard;
            self.notifications.clear();
            if let Some(session) = &mut self.session {
                session.cancel_countdown();
            }
        }
        self.guide = prefs.guide;
        if !self.guide {
            self.dismiss();
        }
    }

    pub(super) fn needs_helper(&self, engine: &EngineHandle) -> bool {
        self.dashboard
            || self.session.is_some()
            || self.guide && Self::starting(&engine.calibration_status())
    }

    fn starting(status: &CalibrationStatusSnapshot) -> bool {
        guidance::active(status) || Measurement::starting(status).is_some()
    }

    pub(super) const fn placement(&self) -> dangofbt_overlay::Placement {
        self.display.placement()
    }

    pub(super) fn standby(&self) -> bool {
        self.session.is_none()
    }

    fn dismiss(&mut self) {
        self.display.close();
        self.session = None;
        self.was_running = false;
    }

    pub(super) fn helper_lost(&mut self) {
        self.notifications.clear();
        self.display.close();
        if let Some(session) = &mut self.session {
            session.cancel_countdown();
        }
    }

    pub(super) fn disconnect(&mut self) {
        self.helper_lost();
        if !self.was_running {
            self.session = None;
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
            self.display.close();
        } else if self.was_running && !running {
            self.display.close();
        }
        self.was_running = running;
    }

    pub(super) fn refresh(
        &mut self,
        engine: &EngineHandle,
        locale: &str,
        now: Instant,
        previous: &mut Option<CalibrationStatusSnapshot>,
        force: bool,
    ) -> Option<(u64, Panel)> {
        if !self.guide {
            *previous = None;
            return force.then(|| (0, self.idle(engine, locale, now, false)));
        }
        let status = engine.calibration_status();
        let changed = previous
            .as_ref()
            .map_or_else(|| Self::starting(&status), |s| *s != status);
        if !force && !changed {
            return None;
        }
        let update = self.panel(engine, &status, locale, now);
        *previous = (!self.standby()).then_some(status);
        Some(update)
    }

    fn idle(&mut self, engine: &EngineHandle, locale: &str, now: Instant, busy: bool) -> Panel {
        let suppressed = busy || self.notifications_suppressed;
        if self.dashboard
            && let Some(alert) =
                self.notifications
                    .update(&engine.overview_snapshot(), locale, now, !suppressed)
        {
            return self
                .display
                .panel(alert, false, |key| guidance::text(locale, key));
        }
        Panel {
            surface: Surface::Idle,
            ..Panel::default()
        }
    }

    pub(super) fn panel(
        &mut self,
        engine: &EngineHandle,
        s: &CalibrationStatusSnapshot,
        locale: &str,
        now: Instant,
    ) -> (u64, Panel) {
        if self.guide {
            self.follow(engine, s);
        }
        let guided = self
            .session
            .as_mut()
            .and_then(|session| session.view(engine, s, now))
            .and_then(|screen| guidance::panel(s, locale, screen));
        if self.session.is_some() && guided.is_none() {
            self.dismiss();
        }
        let Some(content) = guided else {
            let busy = self.guide
                && (s.measurement_paused
                    || s.step_mounting_lifecycle == ResetLifecycle::Running
                    || Measurement::Height.running(s)
                    || matches!(
                        s.autobone.phase,
                        AutoBonePhase::Recording | AutoBonePhase::Processing
                    ));
            return (0, self.idle(engine, locale, now, busy));
        };
        if self.dashboard {
            self.notifications
                .update(&engine.overview_snapshot(), locale, now, false);
        }
        let allow_settings = content.offers(Action::Exit);
        let mut panel = self
            .display
            .panel(content, allow_settings, |key| guidance::text(locale, key));
        panel.locale = locale.to_owned();
        panel.replay = panel.offers(Action::Replay).then_some(Action::Replay);
        panel.surface = if self
            .session
            .as_ref()
            .is_some_and(|s| s.measurement.is_some())
        {
            Surface::Centered
        } else {
            Surface::Floating
        };
        (s.step_attempt_id, panel)
    }

    #[cfg(test)]
    pub(super) fn accepts(&self, update: &Update, click: Click) -> bool {
        self.session
            .as_ref()
            .is_some_and(|s| s.accepts(update, click))
    }

    pub(super) fn accepts_since(&self, update: &Update, controls_since: u64, click: Click) -> bool {
        self.session
            .as_ref()
            .is_some_and(|s| s.accepts_since(update, controls_since, click))
    }

    pub(super) fn due(&self, now: Instant) -> bool {
        self.session.as_ref().is_some_and(|s| s.due(now))
    }

    pub(super) fn advance(
        &mut self,
        engine: &EngineHandle,
        s: &CalibrationStatusSnapshot,
        click: Option<Click>,
        now: Instant,
    ) {
        let Some(session) = &mut self.session else {
            return;
        };
        if click.is_some_and(|c| self.display.handle(c.action)) {
            session.interact(now);
        } else if !session.advance(engine, s, click, now) {
            self.dismiss();
        }
    }
}
