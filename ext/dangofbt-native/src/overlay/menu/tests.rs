use super::*;
use dangofbt_domain::{
    ChannelIndex, HardwareTrackerId, IngressEvent, LiveChannel, PoseTime, RawRotation, RawSample,
    Rotation, TrackerHardwareMeta, TrackerIdentity, TransportOrigin, WorldSpace,
};
use dangofbt_host::{HostOptions, RunningServer};
use dangofbt_state::ResetFeedbackKind;

fn with_server(name: &str, run: impl FnOnce(&RunningServer, &EngineHandle)) {
    let dir = std::env::temp_dir().join(format!("dangofbt-menu-{name}-{}", std::process::id()));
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
    run(&server, &server.handle());
    server.shutdown().unwrap();
    std::fs::remove_dir_all(dir).unwrap();
}

fn until(mut done: impl FnMut() -> bool) {
    let deadline = Instant::now() + Duration::from_secs(2);
    while !done() {
        assert!(
            Instant::now() < deadline,
            "engine did not publish the expected state"
        );
        std::thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn menu_gates_device_dependent_controls_and_does_not_pause_a_measurement() {
    with_server("preflight", |_, engine| {
        let now = Instant::now();
        let mut menu = MenuState::default();
        let mut s = engine.calibration_status();
        let home = menu.panel(engine, &s, "en", now);
        assert_eq!(home.prompt.title, "DangoFBT");
        assert_eq!(home.menu.unwrap().metrics[0].value, "0");
        assert_eq!(
            home.buttons.iter().map(|b| b.action).collect::<Vec<_>>(),
            [Action::Calibrate, Action::Resets, Action::Exit]
        );
        assert_eq!(
            home.tools.iter().map(|b| b.action).collect::<Vec<_>>(),
            [
                Action::Devices,
                Action::Results,
                Action::Settings,
                Action::ToggleTracking
            ]
        );
        s.autobone.phase = AutoBonePhase::Processing;
        assert!(
            !menu
                .panel(engine, &s, "en", now)
                .offers(Action::ToggleTracking)
        );
        menu.advance(engine, &s, Some(Action::ToggleTracking), now);
        s = engine.calibration_status();
        menu.advance(engine, &s, Some(Action::Calibrate), now);
        for task in [
            Action::Guided,
            Action::Height,
            Action::AutoBone,
            Action::Glove,
        ] {
            assert!(menu.panel(engine, &s, "en", now).offers(task));
            menu.advance(engine, &s, Some(task), now);
            let blocked = menu.panel(engine, &s, "en", now);
            assert!(!blocked.prompt.detail.is_empty());
            assert!(!blocked.offers(Action::Start) && !blocked.offers(Action::GloveOpen));
            menu.advance(engine, &s, Some(Action::Back), now);
        }
        menu.advance(engine, &s, Some(Action::Height), now);
        s.step_has_positional_head = true;
        s.arm_from_controllers_available = true;
        assert!(menu.panel(engine, &s, "en", now).offers(Action::Start));
        assert!(menu.starts_measurement(Action::Start));
        assert!(menu.advance(engine, &s, Some(Action::Start), now));
        assert!(!Measurement::Height.running(&engine.calibration_status()));
        menu.home();
        menu.advance(
            engine,
            &engine.calibration_status(),
            Some(Action::ToggleTracking),
            now,
        );
        until(|| engine.overview_snapshot().tracking_paused);
        let paused = menu.panel(engine, &engine.calibration_status(), "en", now);
        assert!(paused.tools.iter().any(|b| b.label == "Resume tracking"));
        menu.advance(
            engine,
            &engine.calibration_status(),
            Some(Action::ToggleTracking),
            now,
        );
        until(|| !engine.overview_snapshot().tracking_paused);
    });
}

#[test]
fn step_modes_update_desktop_settings_without_starting_a_measurement() {
    with_server("modes", |_, engine| {
        let now = Instant::now();
        let mut menu = MenuState::default();
        let click = |menu: &mut MenuState, action| {
            let s = engine.calibration_status();
            assert!(menu.panel(engine, &s, "en", now).offers(action));
            assert!(menu.advance(engine, &s, Some(action), now));
        };
        click(&mut menu, Action::Calibrate);
        click(&mut menu, Action::Modes);
        for (action, algorithm) in [
            (Action::ModeQuick, "quick"),
            (Action::ModeClassic, "classic"),
            (Action::ModeGuided, "enhanced"),
        ] {
            click(&mut menu, action);
            let snapshot = engine.persistent_snapshot();
            let settings = snapshot.settings();
            assert_eq!(
                settings.mounting_method(),
                dangofbt_state::MountingMethod::Step
            );
            assert!(
                settings
                    .step_mounting_algorithm()
                    .eq_ignore_ascii_case(algorithm)
            );
            let s = engine.calibration_status();
            assert!(!busy(&s));
            if action != Action::ModeGuided {
                click(&mut menu, Action::Back);
                click(&mut menu, Action::Guided);
                assert!(!menu.panel(engine, &s, "en", now).offers(Action::Start));
                click(&mut menu, Action::Modes);
            }
        }
        let mut running = engine.calibration_status();
        running.step_mounting_lifecycle = ResetLifecycle::Running;
        assert!(
            !menu
                .panel(engine, &running, "en", now)
                .offers(Action::ModeQuick)
        );
        menu.advance(engine, &running, Some(Action::ModeQuick), now);
        assert!(
            engine
                .persistent_snapshot()
                .settings()
                .step_mounting_algorithm()
                .eq_ignore_ascii_case("enhanced")
        );
    });
}

#[test]
fn profile_switch_requires_confirmation_and_rejects_a_stale_epoch() {
    with_server("profiles", |_, engine| {
        assert!(apply(
            engine,
            Command::CreateProfile {
                user: true,
                name: "sam".into()
            }
        ));
        let now = Instant::now();
        let mut menu = MenuState::default();
        let click = |menu: &mut MenuState, action| {
            let s = engine.calibration_status();
            assert!(menu.panel(engine, &s, "en", now).offers(action));
            assert!(menu.advance(engine, &s, Some(action), now));
        };
        click(&mut menu, Action::Calibrate);
        click(&mut menu, Action::Profiles);
        click(&mut menu, Action::Next);
        click(&mut menu, Action::SelectProfile);
        assert_eq!(&*engine.overview_snapshot().active_user_profile, "default");
        click(&mut menu, Action::Confirm);
        until(|| &*engine.overview_snapshot().active_user_profile == "sam");
        click(&mut menu, Action::Profiles);
        click(&mut menu, Action::Previous);
        click(&mut menu, Action::SelectProfile);
        let before = engine.overview_snapshot().profile_epoch;
        assert!(apply(engine, Command::SwitchUserProfile("default".into())));
        until(|| engine.overview_snapshot().profile_epoch != before);
        assert!(apply(engine, Command::SwitchUserProfile("sam".into())));
        until(|| &*engine.overview_snapshot().active_user_profile == "sam");
        let s = engine.calibration_status();
        assert!(!menu.panel(engine, &s, "en", now).offers(Action::Confirm));
        menu.advance(engine, &s, Some(Action::Confirm), now);
        assert_eq!(
            engine.persistent_snapshot().global().selected_user_profile,
            "sam"
        );
    });
}

#[test]
fn tracker_pages_resets_and_cancellable_glove_captures_use_live_inputs() {
    with_server("hands", |server, engine| {
        let port = server.mint_ingress(TransportOrigin::HidV3);
        let session = port.open_session().unwrap();
        let channels = [0, 1].map(|i| LiveChannel {
            session,
            channel: ChannelIndex(i),
        });
        for (i, (name, bone)) in [
            ("Wrist", Bone::LeftHand),
            ("Index", Bone::LeftIndexIntermediate),
        ]
        .into_iter()
        .enumerate()
        {
            let identity = TrackerIdentity::Persistent(HardwareTrackerId::HidRadioV3 {
                hardware_id: [i as u8 + 11; 8],
            });
            let channel = channels[i];
            port.push_lifecycle(IngressEvent::TrackerRegistered {
                channel,
                identity: identity.clone(),
                meta: TrackerHardwareMeta {
                    model: Some(name.into()),
                    ..Default::default()
                },
            })
            .unwrap();
            until(|| {
                engine
                    .overview_snapshot()
                    .trackers
                    .iter()
                    .any(|row| row.identity == identity)
            });
            let overview = engine.overview_snapshot();
            let tracker = overview
                .trackers
                .iter()
                .find(|row| row.identity == identity)
                .unwrap()
                .key;
            assert!(apply(
                engine,
                Command::AssignTracker {
                    tracker,
                    bone: Some(bone),
                    epoch: overview.profile_epoch
                }
            ));
            port.push_lifecycle(IngressEvent::Telemetry {
                channel,
                captured_at: port.now(),
                battery_pct: Some(if i == 0 { 0.83 } else { 0.42 }),
                volts: None,
                temp_c: None,
                rssi_dbm: Some(-56),
            })
            .unwrap();
        }
        let feed = |bend| {
            for (channel, angle) in channels.into_iter().zip([0.0, bend]) {
                let captured_at = port.now();
                let rotation = Rotation::<WorldSpace, WorldSpace>::from_euler_yxz(0.0, angle, 0.0);
                port.try_push_sample(
                    channel,
                    RawSample {
                        captured_at,
                        pose_time: PoseTime(captured_at.0),
                        rotation: Some(RawRotation::from_wire_xyzw(rotation.xyzw())),
                        position: None,
                        accel_mps2: None,
                        mag_ut: None,
                    },
                )
                .unwrap();
            }
        };
        let mut menu = MenuState::default();
        let now = Instant::now();
        let panel = |menu: &MenuState| menu.panel(engine, &engine.calibration_status(), "en", now);
        let click = |menu: &mut MenuState, action| {
            assert!(panel(menu).offers(action), "missing {action:?}");
            assert!(menu.advance(engine, &engine.calibration_status(), Some(action), now));
        };
        let finish = |menu: &mut MenuState| {
            let later = now + Duration::from_secs(30);
            assert!(menu.due(later));
            assert!(menu.advance(engine, &engine.calibration_status(), None, later));
        };
        until(|| {
            feed(0.0);
            let overview = engine.overview_snapshot();
            has_glove(&overview)
                && overview
                    .trackers
                    .iter()
                    .all(|row| row.battery_pct.is_some())
        });
        assert_eq!(panel(&menu).menu.unwrap().metrics[2].value, "42%");
        click(&mut menu, Action::Devices);
        let first = panel(&menu);
        assert!(first.prompt.title.contains("Wrist"));
        assert!(first.prompt.detail.contains("83%"));
        click(&mut menu, Action::Next);
        assert!(panel(&menu).prompt.title.contains("Index"));
        assert!(!panel(&menu).offers(Action::Next));
        click(&mut menu, Action::Previous);
        assert_eq!(panel(&menu).prompt, first.prompt);
        click(&mut menu, Action::Back);
        click(&mut menu, Action::Calibrate);
        click(&mut menu, Action::Glove);
        click(&mut menu, Action::GloveOpen);
        let later = now + Duration::from_secs(30);
        assert!(menu.due(later));
        menu.set_guide_enabled(false);
        assert!(!menu.due(later));
        for stale in [
            Action::Calibrate,
            Action::Glove,
            Action::GloveOpen,
            Action::GloveFist,
            Action::Guided,
            Action::Height,
            Action::AutoBone,
            Action::Start,
        ] {
            menu.advance(engine, &engine.calibration_status(), Some(stale), now);
            assert!(menu.is_home());
        }
        menu.advance(engine, &engine.calibration_status(), None, later);
        assert!(!menu.due(later));
        for (action, kind) in [
            (Action::FullReset, ResetFeedbackKind::Full),
            (Action::YawReset, ResetFeedbackKind::Yaw),
        ] {
            click(&mut menu, Action::Resets);
            click(&mut menu, action);
            click(&mut menu, Action::Cancel);
            assert!(!menu.due(now + Duration::from_secs(30)));
            click(&mut menu, action);
            feed(0.0);
            finish(&mut menu);
            until(|| {
                feed(0.0);
                engine
                    .overview_snapshot()
                    .last_reset
                    .is_some_and(|event| event.kind == kind)
            });
            click(&mut menu, Action::Home);
        }
        menu.set_guide_enabled(true);
        click(&mut menu, Action::Calibrate);
        click(&mut menu, Action::Glove);
        assert!(!panel(&menu).offers(Action::GloveFist));
        click(&mut menu, Action::GloveOpen);
        assert_eq!(panel(&menu).cancel_on_blur, Some(Action::Cancel));
        click(&mut menu, Action::Cancel);
        click(&mut menu, Action::GloveOpen);
        feed(0.0);
        finish(&mut menu);
        click(&mut menu, Action::GloveFist);
        let selector = engine.config_dir().join("global.json");
        until(|| {
            engine.overview_snapshot().durable_revision >= engine.persistent_snapshot().revision()
        });
        std::fs::remove_file(&selector).unwrap();
        std::fs::create_dir(&selector).unwrap();
        feed(1.2);
        finish(&mut menu);
        until(|| panel(&menu).offers(Action::RetrySave));
        assert!(!menu.confirmed(engine, now + Duration::from_secs(60)));
        click(&mut menu, Action::Home);
        click(&mut menu, Action::Calibrate);
        assert!(panel(&menu).offers(Action::RetrySave));
        assert!(!menu.advance(
            engine,
            &engine.calibration_status(),
            Some(Action::Exit),
            now
        ));
        menu.home();
        click(&mut menu, Action::Calibrate);
        assert!(!panel(&menu).offers(Action::Profiles));
        std::fs::remove_dir(&selector).unwrap();
        click(&mut menu, Action::RetrySave);
        until(|| panel(&menu).prompt.title == "Saved");
        assert!(menu.confirmed(engine, now + Duration::from_secs(1)));
        assert!(
            engine
                .persistent_snapshot()
                .user()
                .glove
                .contains_key(&Bone::LeftIndexIntermediate)
        );
        menu.home();
        click(&mut menu, Action::Calibrate);
        assert!(!panel(&menu).offers(Action::RetrySave));
        click(&mut menu, Action::Back);
        click(&mut menu, Action::Devices);
        click(&mut menu, Action::Assign);
        click(&mut menu, Action::SelectBone);
        assert_eq!(
            engine.overview_snapshot().trackers[0].assigned_bone,
            Some(Bone::LeftHand)
        );
        click(&mut menu, Action::Confirm);
        until(|| engine.overview_snapshot().trackers[0].assigned_bone == Some(Bone::LeftLowerArm));
        click(&mut menu, Action::Assign);
        click(&mut menu, Action::Unassign);
        click(&mut menu, Action::Back);
        assert_eq!(
            engine.overview_snapshot().trackers[0].assigned_bone,
            Some(Bone::LeftLowerArm)
        );
        click(&mut menu, Action::Unassign);
        click(&mut menu, Action::Confirm);
        until(|| {
            engine.overview_snapshot().trackers[0]
                .assigned_bone
                .is_none()
        });
        assert_eq!(
            engine.overview_snapshot().trackers[1].assigned_bone,
            Some(Bone::LeftIndexIntermediate)
        );
        click(&mut menu, Action::Assign);
        click(&mut menu, Action::SelectBone2);
        let before = engine.overview_snapshot();
        assert!(apply(
            engine,
            Command::AssignTracker {
                tracker: before.trackers[1].key,
                epoch: before.profile_epoch,
                bone: Some(Bone::Neck),
            }
        ));
        until(|| engine.overview_snapshot().trackers[1].assigned_bone == Some(Bone::Neck));
        assert!(!panel(&menu).offers(Action::Confirm));
        menu.advance(
            engine,
            &engine.calibration_status(),
            Some(Action::Confirm),
            now,
        );
        let after = engine.overview_snapshot();
        assert_eq!(after.trackers[0].assigned_bone, None);
        assert_eq!(after.trackers[1].assigned_bone, Some(Bone::Neck));
    });
}
