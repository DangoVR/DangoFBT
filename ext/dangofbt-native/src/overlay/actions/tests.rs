use super::*;
use dangofbt_domain::{
    Bone, ChannelIndex, HardwareTrackerId, IngressEvent, LiveChannel, Point, PoseTime, RawRotation,
    RawSample, TrackerHardwareMeta, TrackerIdentity, TransportOrigin,
};
use dangofbt_host::{HostOptions, RunningServer};
use dangofbt_solver::{StepIssue, StepMountingAlgorithm, StepProgress};

fn completed() -> (Session, CalibrationStatusSnapshot) {
    let mut progress = StepProgress {
        algorithm: StepMountingAlgorithm::Enhanced,
        ..Default::default()
    };
    progress.bones[Bone::UpperChest.index()] = Some(StepIssue::Applied);
    let status = CalibrationStatusSnapshot {
        measurement_paused: false,
        mounting_available: true,
        arm_from_controllers_available: false,
        height_status: Default::default(),
        height_result_metres: None,
        step_mounting_lifecycle: ResetLifecycle::Done,
        step_mounting_status: StepMountingStatus::Done,
        step_progress: progress,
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
    };
    let session = Session {
        measurement: None,
        attempt: 1,
        profile: ProfileEpoch(1),
        last_reset: None,
        expected_feedback: None,
        menu: Screen::Guidance,
        countdown: None,
        finish: None,
    };
    (session, status)
}

const PENDING: SaveProgress = SaveProgress {
    enabled: true,
    persistent: Revision(8),
    durable: Revision(7),
    failed: Revision(0),
};

#[test]
fn confirmation_lasts_one_second_when_saved_or_no_write_is_needed() {
    let start = Instant::now();
    for save in [
        SaveProgress {
            enabled: false,
            ..PENDING
        },
        SaveProgress {
            persistent: Revision(7),
            ..PENDING
        },
        PENDING,
    ] {
        let (mut session, status) = completed();
        let acknowledged = SaveProgress {
            durable: save.persistent,
            ..save
        };
        let next = if save.enabled { acknowledged } else { save };
        assert_eq!(session.screen(&status, save, start), Some(Screen::Complete));
        assert_eq!(
            session.screen(&status, next, start + Duration::from_millis(999)),
            Some(Screen::Complete)
        );
        assert_eq!(
            session.screen(&status, next, start + Duration::from_secs(1)),
            None
        );
    }
}

#[test]
fn pending_save_restores_controls_and_tracks_only_the_completion_revision() {
    let start = Instant::now();
    let after = |s| start + Duration::from_secs(s);
    let (mut session, status) = completed();
    assert_eq!(
        session.screen(&status, PENDING, start),
        Some(Screen::Complete)
    );
    let later = SaveProgress {
        persistent: Revision(10),
        ..PENDING
    };
    assert_eq!(
        session.screen(&status, later, after(2)),
        Some(Screen::Saving)
    );
    let screen = session.screen(&status, later, after(3)).unwrap();
    let update = Update {
        attempt: 1,
        revision: 3,
        panel: guidance::panel(&status, "en", screen).unwrap(),
    };
    for action in [Action::Retry, Action::FullReset, Action::Exit] {
        assert!(session.accepts(
            &update,
            Click {
                attempt: 1,
                revision: 3,
                action
            }
        ));
    }
    let saved = SaveProgress {
        durable: Revision(8),
        ..later
    };
    assert_eq!(session.screen(&status, saved, after(4)), None);
}

#[test]
fn a_failed_write_is_not_a_slow_save_and_a_later_success_closes_the_result() {
    let now = Instant::now();
    let (mut session, status) = completed();
    let mut progress = PENDING;
    progress.failed = Revision(7);
    assert_eq!(
        session.screen(&status, progress, now),
        Some(Screen::Complete)
    );
    progress.failed = Revision(9);
    assert_eq!(
        session.screen(&status, progress, now),
        Some(Screen::SaveFailed)
    );
    progress.durable = Revision(10);
    assert_eq!(session.screen(&status, progress, now + CONFIRMATION), None);
}

#[test]
fn failed_saves_keep_applied_parts_and_side_advice_available_for_review() {
    let now = Instant::now();
    let failed = SaveProgress {
        failed: PENDING.persistent,
        ..PENDING
    };
    for action in [Action::RetryUnapplied, Action::ArmSwap] {
        let (mut session, mut status) = completed();
        if action == Action::ArmSwap {
            status.step_swap = Some(dangofbt_host::StepSwapStatus::Suggested);
        } else {
            status.step_mounting_status = StepMountingStatus::Partial;
            status.step_progress.bones[Bone::LeftLowerLeg.index()] = Some(StepIssue::Weak);
        }
        assert_eq!(
            session.screen(&status, PENDING, now),
            Some(Screen::Guidance)
        );
        let screen = session.screen(&status, failed, now).unwrap();
        assert_eq!(screen, Screen::SaveFailed);
        let panel = guidance::panel(&status, "en", screen).unwrap();
        assert!(panel.offers(Action::RetrySave) && panel.offers(action));
        assert!(session.navigate(Action::Details, now));
        assert_eq!(
            session.screen(&status, failed, now),
            Some(Screen::Details(0))
        );
        assert!(session.navigate(Action::Back, now));
        let saved = SaveProgress {
            durable: failed.persistent,
            ..failed
        };
        assert_eq!(
            session.screen(&status, saved, now + CONFIRMATION),
            Some(Screen::Guidance)
        );
    }
    let (mut session, mut status) = completed();
    status.step_mounting_status = StepMountingStatus::Partial;
    status.step_progress.bones[Bone::UpperChest.index()] = Some(StepIssue::Weak);
    assert_eq!(session.screen(&status, failed, now), Some(Screen::Guidance));
}

#[test]
fn failed_resume_keeps_the_error_and_paused_controls_visible() {
    let (mut session, mut status) = completed();
    status.step_mounting_lifecycle = ResetLifecycle::Running;
    status.step_mounting_status = StepMountingStatus::Recording;
    status.measurement_paused = true;
    session.menu = Screen::ActionError;
    let screen = session.screen(&status, PENDING, Instant::now()).unwrap();
    let panel = guidance::panel(&status, "en", screen).unwrap();
    assert_eq!(
        panel.prompt.title,
        guidance::text("en", "overlay-action-error")
    );
    assert_eq!(panel.prompt.detail, guidance::text("en", "overlay-paused"));
    assert!(panel.offers(Action::Resume) && panel.offers(Action::Exit));
}

#[test]
fn details_are_attempt_and_page_bound_and_do_not_restart_the_measurement() {
    let (mut session, mut status) = completed();
    status.step_mounting_status = StepMountingStatus::Partial;
    status.step_progress.bones[Bone::LeftLowerLeg.index()] = Some(StepIssue::Weak);
    let now = Instant::now();
    assert!(session.navigate(Action::Details, now));
    let screen = session.screen(&status, PENDING, now).unwrap();
    let page = Update {
        attempt: session.attempt,
        revision: 4,
        panel: guidance::panel(&status, "en", screen).unwrap(),
    };
    let back = Click {
        attempt: 1,
        revision: 4,
        action: Action::Back,
    };
    assert!(session.accepts(&page, back));
    assert!(!session.accepts(
        &page,
        Click {
            revision: 3,
            ..back
        }
    ));
    assert!(!session.accepts(
        &page,
        Click {
            action: Action::FullReset,
            ..back
        }
    ));
    assert!(session.navigate(Action::Back, now));
    assert_eq!(
        session.screen(&status, PENDING, now),
        Some(Screen::Guidance)
    );
    assert!(!session.due(now));
}

#[test]
fn unacknowledged_save_keeps_the_normal_result_timeout() {
    let start = Instant::now();
    let (mut session, status) = completed();
    assert_eq!(
        session.screen(&status, PENDING, start),
        Some(Screen::Complete)
    );
    assert_eq!(
        session.screen(&status, PENDING, start + Duration::from_secs(19)),
        Some(Screen::Guidance)
    );
    assert_eq!(
        session.screen(&status, PENDING, start + Duration::from_secs(20)),
        None
    );
}

#[test]
fn late_save_does_not_interrupt_a_retry_countdown() {
    let start = Instant::now();
    let (mut session, status) = completed();
    assert_eq!(
        session.screen(&status, PENDING, start),
        Some(Screen::Complete)
    );
    assert_eq!(
        session.screen(&status, PENDING, start + Duration::from_secs(3)),
        Some(Screen::Guidance)
    );
    session.countdown = Some(Countdown {
        action: Action::Retry,
        first_revision: 4,
        deadline: start + Duration::from_secs(6),
    });
    let saved = SaveProgress {
        durable: Revision(9),
        ..PENDING
    };
    assert_eq!(
        session.screen(&status, saved, start + Duration::from_secs(4)),
        Some(Screen::Countdown(Action::Retry, 2))
    );
}

fn start_server(name: &str) -> (RunningServer, std::path::PathBuf) {
    let dir = std::env::temp_dir().join(format!("dangofbt-overlay-{name}-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    let server = RunningServer::start(HostOptions {
        config_dir: dir.clone(),
        udp_tracker_port: 0,
        solarxr_ws_port: None,
        solarxr_ws_compat_port: None,
        enable_desktop_ipc: false,
        enable_hid: false,
        auto_allow_unknown_udp: false,
        enable_oscquery: false,
        bindings_provider_auto_start: false,
        bind_loopback_only: true,
    })
    .unwrap();
    (server, dir)
}

#[test]
fn last_results_retries_a_failed_guided_save_after_exit_without_new_samples() {
    use crate::overlay::app::App;
    use dangofbt_overlay::SystemEvent;

    let (server, dir) = start_server("save");
    let engine = server.handle();
    let selector = dir.join("global.json");
    if selector.is_file() {
        std::fs::remove_file(&selector).unwrap();
    }
    std::fs::create_dir(&selector).unwrap();
    assert!(apply(
        &engine,
        Command::SetEngineSetting {
            key: "saveMountingReset".into(),
            json: "true".into(),
        }
    ));
    let revision = engine.persistent_snapshot().revision();
    let deadline = Instant::now() + Duration::from_secs(3);
    while engine.failed_save_revision() < revision {
        assert!(Instant::now() < deadline, "missing save failure");
        std::thread::sleep(Duration::from_millis(5));
    }
    let now = Instant::now();
    let mut app = App::new(dangofbt_state::ConfigStore::new(&dir));
    let mut status = completed().1;
    status.step_attempt_id = engine.step_attempt_id();
    let mut running = status.clone();
    running.step_mounting_lifecycle = ResetLifecycle::Running;
    running.step_mounting_status = StepMountingStatus::Recording;
    app.panel(&engine, &running, "en", now);
    let select = |app: &mut App, action, revision| {
        let (attempt, panel) = app.panel(&engine, &status, "en", now);
        let click = Click {
            attempt,
            revision,
            action,
        };
        let update = Update {
            attempt,
            revision,
            panel,
        };
        assert!(app.accepts(&update, click));
        app.advance(&engine, &status, Some(click), now);
    };
    select(&mut app, Action::Exit, 1);
    assert!(app.standby());
    app.system(&engine, SystemEvent::ToggleMenu, now);
    select(&mut app, Action::Results, 2);
    assert!(
        app.panel(&engine, &status, "en", now)
            .1
            .offers(Action::RetrySave)
    );

    let mut stale = Session::new(&engine, status.step_attempt_id);
    assert_eq!(stale.view(&engine, &status, now), Some(Screen::SaveFailed));
    let retry = Click {
        attempt: status.step_attempt_id,
        revision: 3,
        action: Action::RetrySave,
    };
    let mut next = status.clone();
    next.step_attempt_id += 1;
    assert!(!stale.can_reopen(&engine, &next));
    stale.advance(&engine, &next, Some(retry), now);
    stale.profile.0 += 1;
    assert!(!stale.can_reopen(&engine, &status));
    stale.advance(&engine, &status, Some(retry), now);
    assert_eq!(engine.persistent_snapshot().revision(), revision);

    std::fs::remove_dir(&selector).unwrap();
    select(&mut app, Action::RetrySave, 3);
    let retried = engine.persistent_snapshot().revision();
    assert!(retried > revision);
    let deadline = Instant::now() + Duration::from_secs(3);
    while engine.overview_snapshot().durable_revision < retried {
        assert!(Instant::now() < deadline, "retry did not reach disk");
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(selector.is_file());
    assert_eq!(engine.step_attempt_id(), status.step_attempt_id);
    app.panel(&engine, &status, "en", now + CONFIRMATION);
    assert!(app.standby());
    server.shutdown().unwrap();
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn dashboard_and_guide_can_run_independently() {
    use crate::overlay::app::App;
    use dangofbt_overlay::{Surface, SystemEvent};

    let (server, dir) = start_server("overlay-features");
    let engine = server.handle();
    let now = Instant::now();
    let mut app = App::new(dangofbt_state::ConfigStore::new(&dir));
    let mut running = completed().1;
    running.step_attempt_id = engine.step_attempt_id();
    running.step_mounting_lifecycle = ResetLifecycle::Running;
    running.step_mounting_status = StepMountingStatus::Recording;

    app.set_features(false, false);
    app.system(&engine, SystemEvent::ToggleMenu, now);
    app.panel(&engine, &running, "en", now);
    assert!(app.standby());
    assert!(!app.needs_helper(&engine));

    app.set_features(false, true);
    assert!(!app.needs_helper(&engine));
    app.system(&engine, SystemEvent::DashboardOpened, now);
    app.system(&engine, SystemEvent::ToggleMenu, now);
    assert!(app.standby());
    let (attempt, panel) = app.panel(&engine, &running, "en", now);
    assert!(app.needs_helper(&engine));
    assert_eq!(panel.surface, Surface::Floating);
    assert!(panel.offers(Action::Retry));
    let update = Update {
        attempt,
        revision: 1,
        panel,
    };
    let retry = Click {
        attempt,
        revision: 1,
        action: Action::Retry,
    };
    assert!(app.accepts(&update, retry));

    app.set_features(true, false);
    assert!(!app.accepts(&update, retry));
    app.panel(&engine, &running, "en", now);
    assert!(app.standby());
    assert!(app.needs_helper(&engine));
    app.system(&engine, SystemEvent::DashboardOpened, now);
    let home = app
        .panel(&engine, &engine.calibration_status(), "en", now)
        .1;
    assert_eq!(home.surface, Surface::Dashboard);
    for action in [Action::Calibrate, Action::Results] {
        assert!(!home.offers(action));
    }
    for action in [
        Action::Devices,
        Action::Settings,
        Action::ToggleTracking,
        Action::Resets,
        Action::Profiles,
        Action::Modes,
    ] {
        assert!(home.offers(action), "missing {action:?}");
    }
    app.set_features(true, true);
    let home = app
        .panel(&engine, &engine.calibration_status(), "en", now)
        .1;
    assert!(home.offers(Action::Calibrate) && home.offers(Action::Results));
    assert!(
        app.panel(&engine, &running, "en", now)
            .1
            .offers(Action::Retry)
    );
    app.set_features(false, true);
    assert_eq!(
        app.panel(&engine, &running, "en", now).1.surface,
        Surface::Floating
    );
    let mut finished = completed().1;
    finished.step_attempt_id = attempt;
    app.panel(&engine, &finished, "en", now);
    app.panel(&engine, &finished, "en", now + RESULT_DWELL);
    assert!(!app.needs_helper(&engine));
    server.shutdown().unwrap();
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn guided_controls_stop_measurement_and_require_a_fresh_uncanceled_countdown() {
    let (server, dir) = start_server("controls");
    let engine = server.handle();
    let register = |origin, identity, intended_role| {
        let port = server.mint_ingress(origin);
        let channel = LiveChannel {
            session: port.open_session().unwrap(),
            channel: ChannelIndex(0),
        };
        port.push_lifecycle(IngressEvent::TrackerRegistered {
            channel,
            identity: TrackerIdentity::Persistent(identity),
            meta: TrackerHardwareMeta {
                intended_role,
                reliable_reference: intended_role.is_some(),
                ..Default::default()
            },
        })
        .unwrap();
        (port, channel)
    };
    let head = register(
        TransportOrigin::Driver,
        HardwareTrackerId::Driver {
            hardware_id: "guided-head".into(),
        },
        Some(Bone::Head),
    );
    let id = HardwareTrackerId::HidRadioV3 {
        hardware_id: [81; 8],
    };
    let chest = register(TransportOrigin::HidV3, id.clone(), None);
    let identity = TrackerIdentity::Persistent(id);
    let deadline = Instant::now() + Duration::from_secs(1);
    let (tracker, epoch) = loop {
        let overview = engine.overview_snapshot();
        if let Some(row) = overview
            .trackers
            .iter()
            .find(|row| row.identity == identity)
        {
            break (row.key, overview.profile_epoch);
        }
        assert!(Instant::now() < deadline, "missing chest tracker");
        std::thread::sleep(Duration::from_millis(5));
    };
    assert!(apply(
        &engine,
        Command::AssignTracker {
            tracker,
            bone: Some(Bone::UpperChest),
            epoch
        }
    ));
    let feed = || {
        for ((port, channel), position) in
            [(&head, Some(Point::new(0.0, 1.7, 0.0))), (&chest, None)]
        {
            let captured_at = port.now();
            port.try_push_sample(
                *channel,
                RawSample {
                    captured_at,
                    pose_time: PoseTime(captured_at.0),
                    rotation: Some(RawRotation::from_wire_xyzw([0.0, 0.0, 0.0, 1.0])),
                    position,
                    accel_mps2: None,
                    mag_ut: None,
                },
            )
            .unwrap();
        }
    };
    feed();
    assert!(apply(&engine, Command::Reset(ResetKind::Full)));
    let deadline = Instant::now() + Duration::from_secs(1);
    let before = loop {
        if let Some(event) = engine.overview_snapshot().last_reset {
            break event;
        }
        assert!(Instant::now() < deadline, "missing baseline feedback");
        feed();
        std::thread::sleep(Duration::from_millis(5));
    };
    use crate::overlay::{ClientEvent, app::App};
    use dangofbt_overlay::{Surface, SystemEvent};
    let mut app = App::new(dangofbt_state::ConfigStore::new(&dir));
    let now = Instant::now();
    let select = |app: &mut App, action| {
        let status = engine.calibration_status();
        let (attempt, panel) = app.panel(&engine, &status, "en", now);
        assert!(
            panel.offers(action),
            "{action:?} unavailable on {:?}",
            panel.prompt
        );
        let msg = Update {
            attempt,
            revision: 3,
            panel,
        };
        let bytes = serde_json::to_vec(&dangofbt_overlay::Click {
            attempt,
            revision: msg.revision,
            action: serde_json::to_value(action).unwrap(),
        })
        .unwrap();
        let ClientEvent::Click(click) = serde_json::from_slice(&bytes).unwrap() else {
            panic!("not a click")
        };
        assert!(app.accepts(&msg, click));
        assert!(!app.accepts(
            &msg,
            Click {
                revision: 2,
                ..click
            }
        ));
        app.advance(&engine, &status, Some(click), now);
    };
    assert!(app.standby());
    app.system(&engine, SystemEvent::ToggleMenu, now);
    let home = app
        .panel(&engine, &engine.calibration_status(), "zh-Hans", now)
        .1;
    assert_eq!(home.surface, Surface::Centered);
    assert_eq!(home.menu.as_ref().unwrap().metrics[0].value, "2");
    select(&mut app, Action::Settings);
    select(&mut app, Action::Back);
    select(&mut app, Action::Results);
    select(&mut app, Action::Back);
    select(&mut app, Action::Resets);
    select(&mut app, Action::FullReset);
    app.disconnect();
    assert!(!app.due(now + Duration::from_secs(100)));
    app.system(&engine, SystemEvent::DashboardOpened, now);
    select(&mut app, Action::Calibrate);
    select(&mut app, Action::Guided);
    select(&mut app, Action::Start);
    app.set_features(true, false);
    app.system(&engine, SystemEvent::DashboardClosed, now);
    assert!(!guidance::active(&engine.calibration_status()));
    app.set_features(true, true);
    for event in [SystemEvent::DashboardTabLeft, SystemEvent::DashboardClosed] {
        feed();
        app.system(&engine, SystemEvent::DashboardOpened, now);
        let tab = app
            .panel(&engine, &engine.calibration_status(), "en", now)
            .1;
        assert_eq!(tab.surface, Surface::Dashboard);
        assert!(!tab.offers(Action::Exit));
        select(&mut app, Action::Calibrate);
        select(&mut app, Action::Guided);
        select(&mut app, Action::Start);
        assert!(!guidance::active(&engine.calibration_status()));
        select(&mut app, Action::Cancel);
        select(&mut app, Action::Start);
        app.system(&engine, event, now);
        assert_eq!(
            guidance::active(&engine.calibration_status()),
            event == SystemEvent::DashboardClosed
        );
    }
    let deadline = Instant::now() + Duration::from_secs(1);
    while engine.latest_pose_age().is_none_or(|age| age >= EXPIRES) {
        assert!(Instant::now() < deadline, "missing fresh pose before pause");
        feed();
        std::thread::sleep(Duration::from_millis(5));
    }
    let attempt = engine.calibration_status().step_attempt_id;
    app.set_features(false, false);
    assert!(!app.needs_helper(&engine));
    app.set_features(false, true);
    assert!(app.needs_helper(&engine));
    select(&mut app, Action::Pause);
    app.set_features(true, true);
    assert!(engine.calibration_status().measurement_paused);
    assert!(!engine.overview_snapshot().tracking_paused);
    feed();
    select(&mut app, Action::Resume);
    assert!(!engine.calibration_status().measurement_paused);
    assert_eq!(engine.calibration_status().step_attempt_id, attempt);
    let start = Instant::now();
    let live = engine.calibration_status();
    assert!(guidance::active(&live));
    let mut finished = completed().1;
    finished.step_attempt_id = live.step_attempt_id;
    app.panel(&engine, &finished, "en", start);
    app.panel(&engine, &finished, "en", start + RESULT_DWELL);
    assert!(app.standby());
    app.system(&engine, SystemEvent::ToggleMenu, start + RESULT_DWELL);
    let (attempt, home) = app.panel(&engine, &finished, "en", start + RESULT_DWELL);
    assert!(home.offers(Action::Results));
    app.advance(
        &engine,
        &finished,
        Some(Click {
            attempt,
            revision: 4,
            action: Action::Results,
        }),
        start + RESULT_DWELL,
    );
    let (_, result) = app.panel(&engine, &finished, "en", start + RESULT_DWELL);
    assert_eq!(
        result.prompt,
        guidance::panel(&finished, "en", Screen::Guidance)
            .unwrap()
            .prompt
    );
    assert!(result.offers(Action::Back));
    assert!(!result.offers(Action::Retry));
    let attempt = live.step_attempt_id;
    let mut session = Session::new(&engine, attempt);
    assert_eq!(session.view(&engine, &live, start), Some(Screen::Guidance));
    let click = |revision, action| Click {
        attempt,
        revision,
        action,
    };
    let update = |status: &CalibrationStatusSnapshot, revision, screen| Update {
        attempt,
        revision,
        panel: guidance::panel(status, "en", screen).unwrap(),
    };
    let current = update(&live, 2, Screen::Guidance);
    let retry = click(2, Action::Retry);
    assert!(session.accepts(&current, retry));
    assert!(!session.accepts(
        &current,
        Click {
            attempt: attempt + 1,
            ..retry
        }
    ));
    assert!(!session.accepts(&current, click(1, Action::Exit)));
    assert!(!session.accepts(&current, click(2, Action::Cancel)));
    assert!(session.advance(&engine, &live, Some(retry), start));
    let stopped = engine.calibration_status();
    let save = session.current(&engine, &stopped).unwrap();
    assert_eq!(stopped.step_mounting_lifecycle, ResetLifecycle::Canceled);
    let after = |seconds| start + Duration::from_secs(seconds);
    assert_eq!(
        session.screen(&stopped, save, start),
        Some(Screen::Countdown(Action::Retry, 3))
    );
    assert!(!session.due(after(2)));
    let pending = update(
        &stopped,
        5,
        session.screen(&stopped, save, after(2)).unwrap(),
    );
    let cancel = click(3, Action::Cancel);
    assert!(session.accepts(&pending, cancel));
    assert!(!session.accepts(&pending, click(2, Action::Cancel)));
    assert!(!session.accepts(&pending, click(5, Action::FullReset)));
    assert!(session.advance(&engine, &stopped, Some(cancel), after(3)));
    assert!(!session.due(after(4)));
    assert_eq!(
        session.screen(&stopped, save, after(4)),
        Some(Screen::Canceled)
    );
    assert_eq!(engine.step_attempt_id(), attempt);
    assert!(session.advance(
        &engine,
        &stopped,
        Some(click(6, Action::FullReset)),
        after(4)
    ));
    let pending = update(
        &stopped,
        7,
        session.screen(&stopped, save, after(4)).unwrap(),
    );
    assert!(!session.accepts(&pending, cancel));
    let mut lost = stopped.clone();
    lost.step_has_positional_head = false;
    assert_eq!(
        session.screen(&lost, save, after(5)),
        Some(Screen::Canceled)
    );
    assert!(!session.due(after(7)));
    assert_eq!(engine.overview_snapshot().last_reset, Some(before));
    assert!(session.advance(
        &engine,
        &stopped,
        Some(click(8, Action::FullReset)),
        after(8)
    ));
    assert!(session.due(after(11)));
    assert!(session.advance(&engine, &stopped, None, after(11)));
    let reset = engine.calibration_status();
    let feedback_deadline = Instant::now() + Duration::from_secs(1);
    while engine.overview_snapshot().last_reset == Some(before) {
        assert!(
            Instant::now() < feedback_deadline,
            "missing full reset feedback"
        );
        feed();
        std::thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(
        engine.overview_snapshot().last_reset.unwrap().seq,
        before.seq + 1
    );
    let save = session.current(&engine, &reset).unwrap();
    assert_eq!(reset.step_attempt_id, attempt);
    assert_eq!(
        session.screen(&reset, save, after(11)),
        Some(Screen::ResetDone)
    );
    assert!(!session.due(after(12)));
    assert!(session.advance(&engine, &reset, Some(click(10, Action::Retry)), after(12)));
    assert!(!session.advance(&engine, &reset, None, after(15)));
    let retried = engine.calibration_status();
    assert_eq!(retried.step_attempt_id, attempt + 1);
    assert!(guidance::active(&retried));
    assert!(session.current(&engine, &retried).is_none());
    let mut next = Session::new(&engine, retried.step_attempt_id);
    let exit = Click {
        attempt: retried.step_attempt_id,
        revision: 1,
        action: Action::Exit,
    };
    assert!(!next.advance(&engine, &retried, Some(exit), after(16)));
    assert_eq!(
        engine.calibration_status().step_mounting_lifecycle,
        ResetLifecycle::Canceled
    );
    assert!(
        Session::new(&engine, retried.step_attempt_id)
            .screen(&engine.calibration_status(), save, after(17))
            .is_none()
    );
    server.shutdown().unwrap();
    std::fs::remove_dir_all(dir).unwrap();
}
