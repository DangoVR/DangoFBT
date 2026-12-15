use super::*;
use slimevr_domain::{
    Bone, ChannelIndex, HardwareTrackerId, IngressEvent, LiveChannel, Point, PoseTime, RawRotation,
    RawSample, TrackerHardwareMeta, TrackerIdentity, TransportOrigin,
};
use slimevr_host::{HostOptions, RunningServer};

#[test]
fn guided_controls_stop_measurement_and_require_a_fresh_uncanceled_countdown() {
    let dir = std::env::temp_dir().join(format!("dangofbt-overlay-{}", std::process::id()));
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
    assert!(apply(
        &engine,
        Command::SetEngineSetting {
            key: "stepMountingAlgorithm".into(),
            json: "\"enhanced\"".into()
        }
    ));
    let overview = engine.overview_snapshot();
    let identity = TrackerIdentity::Persistent(id);
    let tracker = overview
        .trackers
        .iter()
        .find(|row| row.identity == identity)
        .unwrap()
        .key;
    assert!(apply(
        &engine,
        Command::AssignTracker {
            tracker,
            bone: Some(Bone::UpperChest),
            epoch: overview.profile_epoch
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
    assert!(apply(&engine, Command::Reset(ResetKind::MountingStep)));
    let start = Instant::now();
    while engine.latest_pose_age().is_none() {
        assert!(start.elapsed() < Duration::from_secs(1));
        feed();
        std::thread::sleep(Duration::from_millis(5));
    }
    let live = engine.calibration_status();
    assert!(guidance::active(&live));
    let attempt = live.step_attempt_id;
    let mut session = Session::new(&engine, attempt);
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
    assert_eq!(stopped.step_mounting_lifecycle, ResetLifecycle::Canceled);
    let after = |seconds| start + Duration::from_secs(seconds);
    assert_eq!(
        session.screen(&stopped, start),
        Some(Screen::Countdown(Action::Retry, 3))
    );
    assert!(!session.due(after(2)));
    let pending = update(&stopped, 5, session.screen(&stopped, after(2)).unwrap());
    let cancel = click(3, Action::Cancel);
    assert!(session.accepts(&pending, cancel));
    assert!(!session.accepts(&pending, click(2, Action::Cancel)));
    assert!(!session.accepts(&pending, click(5, Action::FullReset)));
    assert!(session.advance(&engine, &stopped, Some(cancel), after(3)));
    assert!(!session.due(after(4)));
    assert_eq!(session.screen(&stopped, after(4)), Some(Screen::Canceled));
    assert_eq!(engine.step_attempt_id(), attempt);
    assert!(session.advance(
        &engine,
        &stopped,
        Some(click(6, Action::FullReset)),
        after(4)
    ));
    let pending = update(&stopped, 7, session.screen(&stopped, after(4)).unwrap());
    assert!(!session.accepts(&pending, cancel));
    let mut lost = stopped.clone();
    lost.step_has_positional_head = false;
    assert_eq!(session.screen(&lost, after(5)), Some(Screen::Canceled));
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
    assert!(session.current(&engine, &reset));
    assert_eq!(reset.step_attempt_id, attempt);
    assert_eq!(session.screen(&reset, after(11)), Some(Screen::ResetDone));
    assert!(!session.due(after(12)));
    assert!(session.advance(&engine, &reset, Some(click(10, Action::Retry)), after(12)));
    assert!(!session.advance(&engine, &reset, None, after(15)));
    let retried = engine.calibration_status();
    assert_eq!(retried.step_attempt_id, attempt + 1);
    assert!(guidance::active(&retried));
    assert!(!session.current(&engine, &retried));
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
            .screen(&engine.calibration_status(), after(17))
            .is_none()
    );
    server.shutdown().unwrap();
    std::fs::remove_dir_all(dir).unwrap();
}
