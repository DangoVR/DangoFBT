mod checklist_observer_tests {
    use std::path::PathBuf;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
    use std::thread;
    use std::time::{Duration, Instant};

    use dangofbt_domain::{
        ChannelIndex, HardwareTrackerId, IngressEvent, LiveChannel, PoseTime, RawRotation,
        RawSample, TrackerHardwareMeta, TrackerIdentity, TransportOrigin,
    };

    use dangofbt_host_core::HostOptions;

    use super::super::RunningServer;

    fn unique_dir(prefix: &str) -> PathBuf {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let dir = std::env::temp_dir().join(format!(
            "{prefix}-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = std::fs::create_dir_all(&dir);
        dir
    }

    #[test]
    fn calibration_observer_reads_the_new_snapshot_on_wake() {
        let dir = unique_dir("dangofbt-calibration-wake");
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
        .expect("start server");

        let engine = server.handle();
        let observer = engine.clone();
        let worker = thread::spawn(move || {
            let deadline = Instant::now() + Duration::from_secs(2);
            loop {
                thread::park_timeout(deadline.saturating_duration_since(Instant::now()));
                assert!(Instant::now() < deadline, "no calibration wake");
                if observer.calibration_status().driver_connected {
                    break;
                }
            }
        });
        assert!(engine.wake_on_calibration_change(worker.thread().clone()));
        let ingress = server.mint_ingress(TransportOrigin::Driver);
        ingress.open_session().expect("open driver session");
        worker.join().expect("observe driver connection");
        server.shutdown().expect("shutdown server");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn host_checklist_observer_tracks_initial_checking_transition() {
        let disabled_dir = unique_dir("dangofbt-checklist-no-observer");
        let disabled_server = RunningServer::start(HostOptions {
            config_dir: disabled_dir.clone(),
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
        .expect("start server without host checklist observer");
        assert!(
            !disabled_server
                .handle()
                .latest_overview()
                .checklist_checking
        );
        disabled_server
            .shutdown()
            .expect("shutdown disabled server");
        let _ = std::fs::remove_dir_all(disabled_dir);

        if std::env::var_os("DANGOFBT_DISABLE_HOST_CHECKLIST").is_some()
            || std::env::var_os("SLIMEVR_DISABLE_HOST_CHECKLIST").is_some()
        {
            return;
        }
        let live_dir = unique_dir("dangofbt-checklist-observer-ready");
        let live_server = RunningServer::start(HostOptions {
            config_dir: live_dir.clone(),
            udp_tracker_port: 0,
            solarxr_ws_port: None,
            solarxr_ws_compat_port: None,
            enable_desktop_ipc: true,
            enable_hid: false,
            auto_allow_unknown_udp: false,
            enable_oscquery: false,
            bindings_provider_auto_start: false,
            bind_loopback_only: true,
        })
        .expect("start server with host checklist observer");
        let engine = live_server.handle();
        let deadline = Instant::now() + Duration::from_secs(5);
        while engine.latest_overview().checklist_checking {
            assert!(
                Instant::now() < deadline,
                "initial host checklist probe did not clear checklist_checking"
            );
            thread::sleep(Duration::from_millis(10));
        }
        if cfg!(all(feature = "steamvr", any(target_os = "linux", windows))) {
            assert_ne!(
                engine.latest_overview().checklist_bits
                    & dangofbt_engine::CHECKLIST_STEAMVR_DISCONNECTED_BIT,
                0,
                "desktop host probe should populate STEAMVR_DISCONNECTED before clearing checking"
            );
        }
        live_server.shutdown().expect("shutdown live server");
        let _ = std::fs::remove_dir_all(live_dir);
    }

    #[test]
    fn checklist_observer_wait_ignores_high_rate_solver_batches_and_wakes_on_stop() {
        let dir = unique_dir("dangofbt-env-wait");
        let server = RunningServer::start(HostOptions {
            config_dir: dir.clone(),
            udp_tracker_port: 0,
            solarxr_ws_port: None,
            solarxr_ws_compat_port: None,
            enable_desktop_ipc: false,
            enable_hid: false,
            auto_allow_unknown_udp: false,
            enable_oscquery: false,
            bindings_provider_auto_start: true,
            bind_loopback_only: true,
        })
        .expect("start server");

        let control = Arc::clone(server.handle().core.control());
        let polls = Arc::new(AtomicUsize::new(0));
        let polls_worker = Arc::clone(&polls);
        let observer = thread::spawn(move || {
            loop {
                if control.is_stopping() {
                    break;
                }
                polls_worker.fetch_add(1, Ordering::Relaxed);
                if control.wait_stopping(Duration::from_millis(800)) {
                    break;
                }
            }
        });

        let ingress = server.mint_ingress(TransportOrigin::Driver);
        let channel = LiveChannel {
            session: ingress.open_session().expect("open session"),
            channel: ChannelIndex(0),
        };
        ingress
            .push_lifecycle(IngressEvent::TrackerRegistered {
                channel,
                identity: TrackerIdentity::Persistent(HardwareTrackerId::Driver {
                    hardware_id: "env-wait-tracker".into(),
                }),
                meta: TrackerHardwareMeta::default(),
            })
            .expect("register tracker");
        for step in 0..400_u32 {
            let half = (step as f32) * 0.005;
            let at = ingress.now();
            let _ = ingress.try_push_sample(
                channel,
                RawSample {
                    captured_at: at,
                    pose_time: PoseTime(at.0),
                    rotation: Some(RawRotation::from_wire_xyzw([
                        0.0,
                        half.sin(),
                        0.0,
                        half.cos(),
                    ])),
                    position: None,
                    accel_mps2: None,
                    mag_ut: None,
                },
            );
            if step % 20 == 0 {
                thread::sleep(Duration::from_millis(5));
            }
        }
        assert_eq!(
            polls.load(Ordering::Relaxed),
            1,
            "high-rate tracker batches must not wake checklist observer before interval expires"
        );

        let shutdown_started = Instant::now();
        server.shutdown().expect("shutdown server");
        observer.join().expect("join observer");
        assert!(
            shutdown_started.elapsed() < Duration::from_millis(500),
            "checklist observer should wake immediately on shutdown"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn solver_coalesces_high_rate_sample_projections_and_publishes_urgent_changes_immediately() {
        let dir = unique_dir("dangofbt-overview-coalesce");
        let server = RunningServer::start(HostOptions {
            config_dir: dir.clone(),
            udp_tracker_port: 0,
            solarxr_ws_port: None,
            solarxr_ws_compat_port: None,
            enable_desktop_ipc: false,
            enable_hid: false,
            auto_allow_unknown_udp: false,
            enable_oscquery: false,
            bindings_provider_auto_start: true,
            bind_loopback_only: true,
        })
        .expect("start server");

        let engine = server.handle();
        let ingress = server.mint_ingress(TransportOrigin::Driver);
        let session = ingress.open_session().expect("open session");
        let channel = LiveChannel {
            session,
            channel: ChannelIndex(0),
        };
        ingress
            .push_lifecycle(IngressEvent::TrackerRegistered {
                channel,
                identity: TrackerIdentity::Persistent(HardwareTrackerId::Driver {
                    hardware_id: "coalesce-tracker-0".into(),
                }),
                meta: TrackerHardwareMeta::default(),
            })
            .expect("register tracker 0");

        // Wait briefly for the urgent registration snapshot to publish and start a 100 ms window.
        let mut baseline_rev = engine.overview_with_revision().0;
        let deadline = Instant::now() + Duration::from_millis(200);
        while Instant::now() < deadline {
            let (rev, snap) = engine.overview_with_revision();
            if snap.trackers.len() == 1 {
                baseline_rev = rev;
                break;
            }
            thread::sleep(Duration::from_millis(2));
        }

        // Push 120 distinct rotation samples within ~35 ms (< 100 ms Normal cadence).
        // Published overview revisions must stay coalesced (<= 2 projections across boundary)
        // rather than re-projecting on every sample batch.
        let mut distinct_published = std::collections::BTreeSet::new();
        for step in 1..=120_u32 {
            let half = (step as f32) * 0.01;
            let at = ingress.now();
            let _ = ingress.try_push_sample(
                channel,
                RawSample {
                    captured_at: at,
                    pose_time: PoseTime(at.0),
                    rotation: Some(RawRotation::from_wire_xyzw([
                        0.0,
                        half.sin(),
                        0.0,
                        half.cos(),
                    ])),
                    position: None,
                    accel_mps2: None,
                    mag_ut: None,
                },
            );
            distinct_published.insert(engine.overview_with_revision().0);
            if step % 30 == 0 {
                thread::sleep(Duration::from_millis(5));
            }
        }
        assert!(
            distinct_published.len() <= 2,
            "expected high-rate samples to coalesce within 100 ms window, saw {} distinct snapshots (from {baseline_rev:?})",
            distinct_published.len()
        );

        // Registering a second tracker mid-window is an urgent roster change and must publish immediately.
        let channel_two = LiveChannel {
            session,
            channel: ChannelIndex(1),
        };
        let urgent_start = Instant::now();
        ingress
            .push_lifecycle(IngressEvent::TrackerRegistered {
                channel: channel_two,
                identity: TrackerIdentity::Persistent(HardwareTrackerId::Driver {
                    hardware_id: "coalesce-tracker-1".into(),
                }),
                meta: TrackerHardwareMeta::default(),
            })
            .expect("register tracker 1");
        while engine.overview_snapshot().trackers.len() < 2
            && urgent_start.elapsed() < Duration::from_millis(80)
        {
            thread::sleep(Duration::from_millis(2));
        }
        assert_eq!(engine.overview_snapshot().trackers.len(), 2);
        assert!(
            urgent_start.elapsed() < Duration::from_millis(50),
            "urgent roster change should bypass 100 ms telemetry coalescing"
        );

        server.shutdown().expect("shutdown server");
        let _ = std::fs::remove_dir_all(&dir);
    }
}

mod osc_status_tests {
    use std::collections::BTreeMap;
    #[cfg(any(feature = "bridge-vmc", feature = "transport-udp"))]
    use std::net::Ipv4Addr;
    use std::net::SocketAddr;
    use std::num::NonZeroU64;
    use std::path::PathBuf;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
    use std::thread;
    use std::time::Duration;
    #[cfg(any(feature = "bridge-osc", feature = "bridge-vmc"))]
    use std::time::Instant;

    use dangofbt_domain::{Command, JobId, ProfileEpoch, SkeletonProportions};
    use dangofbt_engine::ImportedConfigPayload;
    use dangofbt_host_core::{AutoBoneWorkerMsg, HostOptions};
    #[cfg(feature = "transport-udp")]
    use dangofbt_host_core::{StartupError, StartupStage};
    use dangofbt_solver::{AutoBoneFailure, AutoBoneOptions, AutoBoneRecording};

    use super::super::RunningServer;
    use super::super::solver_worker::run_autobone_job_safely;

    fn test_server() -> (PathBuf, RunningServer) {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let dir = std::env::temp_dir().join(format!(
            "dangofbt-osc-status-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = std::fs::create_dir_all(&dir);
        let server = RunningServer::start(HostOptions {
            config_dir: dir.clone(),
            udp_tracker_port: 0,
            solarxr_ws_port: None,
            solarxr_ws_compat_port: None,
            enable_desktop_ipc: false,
            enable_hid: false,
            auto_allow_unknown_udp: false,
            enable_oscquery: false,
            bindings_provider_auto_start: true,
            bind_loopback_only: true,
        })
        .expect("start server");
        (dir, server)
    }

    #[test]
    fn capture_keeps_commands_at_both_edges_and_drains_on_shutdown() {
        let (dir, server) = test_server();
        let engine = server.handle();
        let path = dir.join("commands.dangofbt_rec");
        engine
            .start_capture(path.clone(), "live-host".into())
            .unwrap();
        let start = engine.capture_status().recorded_at_ms;
        assert_ne!(start, 0);
        let first = engine.submit(Command::SetPauseTracking(true)).unwrap();
        let last = engine.submit(Command::SetPauseTracking(false)).unwrap();
        engine.stop_capture().unwrap();
        first.wait_blocking().unwrap();
        last.wait_blocking().unwrap();
        server.shutdown().unwrap();
        let status = engine.capture_status();
        assert_eq!(status.phase, "saved", "{status:?}");
        assert_eq!(status.recorded_at_ms, start);

        thread::Builder::new()
            .stack_size(32 * 1024 * 1024)
            .spawn(move || {
                let player = crate::recording::TakePlayer::open(&path).unwrap();
                assert_eq!(player.recording_time_ms(0), start);
                assert!(!player.incomplete());
                assert_eq!(
                    player
                        .events()
                        .iter()
                        .filter(|marker| marker.label.starts_with("Command #"))
                        .count(),
                    2
                );
            })
            .unwrap()
            .join()
            .unwrap();
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn capture_refuses_existing_file_and_reports_failure_after_shutdown() {
        let (dir, server) = test_server();
        let engine = server.handle();
        let path = dir.join("existing.dangofbt_rec");
        std::fs::write(&path, b"previous take").unwrap();
        engine
            .start_capture(path.clone(), "live-host".into())
            .unwrap();
        server.shutdown().unwrap();
        let status = engine.capture_status();
        assert_eq!(status.phase, "error", "{status:?}");
        assert!(status.error.is_some());
        assert_eq!(std::fs::read(path).unwrap(), b"previous take");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[cfg(feature = "bridge-vmc")]
    fn unused_udp_port() -> u16 {
        std::net::UdpSocket::bind((Ipv4Addr::LOCALHOST, 0))
            .expect("bind ephemeral udp port")
            .local_addr()
            .expect("local addr")
            .port()
    }

    #[cfg(feature = "bridge-vmc")]
    #[test]
    fn vmc_status_tracks_enable_vrm_and_output_errors() {
        let (dir, server) = test_server();
        let engine = server.handle();

        let idle = engine.vmc_status();
        assert!(!idle.enabled);
        assert_eq!(idle.input_state, "idle");
        assert_eq!(idle.output_state, "idle");
        assert_eq!(idle.vrm_state, "none");

        let vmc_in = unused_udp_port();
        let vmc_out = unused_udp_port();
        engine
            .submit(Command::SetEngineSetting {
                key: "vmcPortIn".into(),
                json: vmc_in.to_string().into(),
            })
            .unwrap()
            .wait_blocking()
            .unwrap();
        engine
            .submit(Command::SetEngineSetting {
                key: "vmcPortOut".into(),
                json: vmc_out.to_string().into(),
            })
            .unwrap()
            .wait_blocking()
            .unwrap();
        engine
            .submit(Command::SetVmcVrmJson {
                vrm_json: Some("{invalid json".into()),
                epoch: engine.latest_overview().profile_epoch,
            })
            .unwrap()
            .wait_blocking()
            .unwrap();
        engine
            .submit(Command::SetEngineSetting {
                key: "vmcEnabled".into(),
                json: "true".into(),
            })
            .unwrap()
            .wait_blocking()
            .unwrap();

        // Wait briefly for supervisor to apply the VMC bridge.
        let deadline = Instant::now() + Duration::from_secs(2);
        let mut snap = engine.vmc_status();
        while Instant::now() < deadline && snap.input_state == "idle" {
            thread::sleep(Duration::from_millis(10));
            snap = engine.vmc_status();
        }

        assert!(snap.enabled);
        assert_eq!(snap.input_state, "ready");
        assert_eq!(snap.input_port, Some(vmc_in));
        assert_eq!(snap.vrm_state, "error");
        assert!(snap.vrm_error.is_some());
        assert_eq!(snap.output_state, "ready");
        assert_eq!(snap.output_port, Some(vmc_out));

        engine.record_vmc_output_error("connection refused".into());
        let err_snap = engine.vmc_status();
        assert_eq!(err_snap.output_state, "error");
        assert_eq!(err_snap.output_error.as_deref(), Some("connection refused"));

        engine.clear_vmc_output_error();
        assert_eq!(engine.vmc_status().output_state, "ready");

        server.shutdown().expect("shutdown server");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[cfg(feature = "bridge-osc")]
    #[test]
    fn vrchat_osc_status_reflects_discovered_targets_and_live_selection() {
        let (dir, server) = test_server();
        let engine = server.handle();

        engine
            .submit(Command::SetEngineSetting {
                key: "vrcAvatarInfo".into(),
                json: "false".into(),
            })
            .unwrap()
            .wait_blocking()
            .unwrap();
        let deadline = Instant::now() + Duration::from_secs(2);
        while engine.vrchat_osc_status().input_port.is_some() {
            assert!(Instant::now() < deadline, "avatar listener still running");
            thread::sleep(Duration::from_millis(10));
        }
        engine
            .submit(Command::SetEngineSetting {
                key: "vrcEnabled".into(),
                json: "true".into(),
            })
            .unwrap()
            .wait_blocking()
            .unwrap();

        let deadline = Instant::now() + Duration::from_secs(2);
        let mut snap = engine.vrchat_osc_status();
        while Instant::now() < deadline && snap.oscquery_port.is_none() {
            thread::sleep(Duration::from_millis(10));
            snap = engine.vrchat_osc_status();
        }
        assert!(snap.enabled);
        assert_eq!(snap.oscquery_state, "searching");
        assert!(snap.discovered_targets.is_empty());
        engine.record_vrc_osc_input(dangofbt_domain::CaptureTime(engine.core.now()));
        let receiving = engine.vrchat_osc_status();
        assert!(receiving.last_input_elapsed_ms.is_some());
        assert_eq!(receiving.oscquery_state, "searching");
        assert!(receiving.output_address.is_none());

        engine.vrc_osc().upsert_discovered_target(
            "VRChat-Client-A._osc._udp.local".into(),
            "VRChat-Client-A".into(),
            "127.0.0.1:9011".parse().unwrap(),
            None,
            100,
        );
        engine.vrc_osc().upsert_discovered_target(
            "VRChat-Client-B._osc._udp.local".into(),
            "VRChat-Client-B".into(),
            "127.0.0.1:9012".parse().unwrap(),
            None,
            100,
        );

        let found = engine.vrchat_osc_status();
        assert_eq!(found.oscquery_state, "found");
        assert_eq!(found.discovered_targets.len(), 2);
        assert_eq!(found.output_port, Some(9011));

        engine
            .select_vrchat_osc_target("VRChat-Client-B._osc._udp.local")
            .unwrap();
        let switched = engine.vrchat_osc_status();
        assert_eq!(switched.output_port, Some(9012));
        assert!(switched.discovered_targets[1].selected);

        server.shutdown().expect("shutdown server");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn dismiss_wifi_device_ignores_for_session_and_pending_expires() {
        let (dir, server) = test_server();
        let engine = server.handle();
        let control = engine.core.control();
        let remote: SocketAddr = "127.0.0.1:12345".parse().unwrap();

        control.record_pending_wifi("AA:BB:CC:DD:EE:01", None, remote);
        assert_eq!(engine.pending_wifi_devices().len(), 1);

        engine.dismiss_wifi_device("aa:bb:cc:dd:ee:01");
        assert!(engine.pending_wifi_devices().is_empty());
        assert!(control.is_wifi_device_ignored("AA:BB:CC:DD:EE:01"));

        control.record_pending_wifi("AA:BB:CC:DD:EE:01", None, remote);
        assert!(engine.pending_wifi_devices().is_empty());

        engine
            .allow_wifi_device(Some("aa:bb:cc:dd:ee:01"), Duration::from_secs(5))
            .unwrap();
        assert!(!control.is_wifi_device_ignored("AA:BB:CC:DD:EE:01"));

        server.shutdown().expect("shutdown server");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn renaming_active_profile_updates_engine_persistent_snapshot_and_catalog() {
        let (dir, server) = test_server();
        let engine = server.handle();

        engine
            .submit(Command::DuplicateProfile {
                user: false,
                source: "default".into(),
                name: "custom".into(),
            })
            .unwrap()
            .wait_blocking()
            .unwrap();
        engine
            .submit(Command::SwitchSettingsProfile("custom".into()))
            .unwrap()
            .wait_blocking()
            .unwrap();
        engine
            .submit(Command::RenameProfile {
                user: false,
                old_name: "custom".into(),
                new_name: "renamed".into(),
            })
            .unwrap()
            .wait_blocking()
            .unwrap();

        assert_eq!(
            engine
                .persistent_snapshot()
                .global()
                .selected_settings_profile,
            "renamed"
        );
        let catalog = engine.profile_catalog();
        assert!(catalog.settings.iter().any(|name| name == "renamed"));
        assert!(!catalog.settings.iter().any(|name| name == "custom"));

        server.shutdown().expect("shutdown server");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn failed_import_config_leaves_live_server_persistent_snapshot_unchanged() {
        let (dir, server) = test_server();
        let engine = server.handle();
        let before = engine.persistent_snapshot();

        let mut next_global = before.global().clone();
        next_global.selected_settings_profile = "other".into();
        let bad_payload = ImportedConfigPayload {
            global: next_global,
            active_settings: before.settings().clone(),
            active_user: before.user().clone(),
            devices: before.devices().clone(),
            extra_settings_profiles: [("invalid/name".to_owned(), before.settings().clone())]
                .into_iter()
                .collect(),
            extra_user_profiles: BTreeMap::new(),
            replace_catalog: true,
        };
        assert!(engine.import_config(bad_payload).is_err());
        let after = engine.persistent_snapshot();
        assert_eq!(
            before.global().selected_settings_profile,
            after.global().selected_settings_profile
        );
        assert_eq!(before.revision(), after.revision());

        assert!(server.shutdown().is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[cfg(feature = "transport-udp")]
    #[test]
    fn startup_error_distinguishes_udp_addr_in_use() {
        let occupied = std::net::UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).expect("bind test udp");
        let port = occupied.local_addr().expect("udp local addr").port();
        let dir = std::env::temp_dir().join(format!(
            "dangofbt-host-udp-addr-in-use-{}-{}",
            std::process::id(),
            port
        ));
        let err = RunningServer::start(HostOptions {
            config_dir: dir.clone(),
            udp_tracker_port: port,
            solarxr_ws_port: None,
            solarxr_ws_compat_port: None,
            enable_desktop_ipc: false,
            enable_hid: false,
            auto_allow_unknown_udp: true,
            enable_oscquery: false,
            bindings_provider_auto_start: true,
            bind_loopback_only: true,
        })
        .expect_err("expected UDP bind failure");
        let startup = err
            .downcast_ref::<StartupError>()
            .expect("expected structured StartupError");
        assert_eq!(startup.stage, StartupStage::UdpTrackerBind);
        assert_eq!(startup.endpoint, format!("127.0.0.1:{port}"));
        assert!(startup.is_addr_in_use());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn autobone_worker_handles_availability_panic_and_nonblocking_full_ring() {
        let (dir, server) = test_server();
        let engine = server.handle();
        assert_eq!(
            engine.calibration_status().autobone.availability,
            dangofbt_solver::AutoBoneAvailability::Available
        );

        let panicked = run_autobone_job_safely(|| panic!("simulated solver panic"));
        assert_eq!(panicked, Err(AutoBoneFailure::WorkerFailed));

        // Send a real worker job into autobone_tx (insufficient empty recording -> Worker/Solver fails
        // cleanly back into world / or shuts down cleanly mid-flight without deadlock).
        let cancel = Arc::new(AtomicBool::new(false));
        if let Some(tx) = server
            .handle
            .core
            .shared()
            .autobone_tx
            .lock()
            .expect("autobone tx lock poisoned")
            .as_ref()
            .cloned()
        {
            tx.send(AutoBoneWorkerMsg::Run {
                job: JobId(NonZeroU64::MIN),
                epoch: ProfileEpoch(0),
                recording: Box::new(AutoBoneRecording {
                    frames: Vec::new(),
                    initial_proportions: SkeletonProportions::DEFAULT,
                    head_offset_z: 0.0,
                    stutter_count: 0,
                    dropped_unsynced_slots: 0,
                }),
                options: AutoBoneOptions::default(),
                cancel,
            })
            .expect("send autobone job");
        }

        server
            .shutdown()
            .expect("shutdown cleanly with active autobone worker");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[cfg(all(feature = "steamvr", any(target_os = "linux", windows)))]
    #[test]
    fn bindings_provider_toggles_current_engine_state_without_ipc() {
        use crate::bindings_provider::{BindingAction, dispatch_action};

        let (dir, server) = test_server();
        let engine = server.handle();
        engine
            .submit_command(Command::SetPauseTracking(true))
            .unwrap()
            .wait_timeout(Duration::from_secs(2))
            .unwrap()
            .unwrap();
        dispatch_action(engine.core(), BindingAction::ToggleTracking).unwrap();
        assert!(!engine.overview_snapshot().tracking_paused);
        dispatch_action(engine.core(), BindingAction::ToggleTracking).unwrap();
        assert!(engine.overview_snapshot().tracking_paused);
        server.shutdown().unwrap();
        assert!(dispatch_action(engine.core(), BindingAction::ToggleTracking).is_err());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[cfg(feature = "steamvr")]
    #[test]
    fn bindings_provider_failure_keeps_commands_available_and_reports_startup_errors() {
        use crate::BindingsProviderCommand;

        let (dir, server) = test_server();
        let engine = server.handle();
        engine.report_steamvr_autolaunch(Some("OpenVR timed out"));
        assert_eq!(
            engine
                .bindings_provider_health()
                .autolaunch_error
                .as_deref(),
            Some("OpenVR timed out")
        );
        assert!(engine.logs().iter().any(
            |log| log.source.as_ref() == "steamvr" && log.message.contains("OpenVR timed out")
        ));
        engine.report_steamvr_autolaunch(None);
        assert!(engine.bindings_provider_health().autolaunch_error.is_none());

        engine.core.set_observer_running(true);
        let error = engine
            .control_bindings_provider_and_wait(BindingsProviderCommand::Disable, Duration::ZERO)
            .unwrap_err();
        assert!(error.contains("timed out"));
        assert!(
            engine
                .services
                .bindings_provider
                .pending_command_lock()
                .lock()
                .unwrap()
                .as_ref()
                .unwrap()
                .expired()
        );
        assert!(engine.bindings_provider_auto_start());
        engine
            .submit_command(Command::SetPauseTracking(true))
            .unwrap()
            .wait_timeout(Duration::from_secs(2))
            .unwrap()
            .unwrap();
        assert!(engine.overview_snapshot().tracking_paused);
        server.shutdown().unwrap();
        let _ = std::fs::remove_dir_all(dir);
    }

    #[cfg(feature = "steamvr")]
    #[test]
    fn host_options_bindings_provider_auto_start_seeds_runtime_handle() {
        let dir = std::env::temp_dir().join(format!(
            "dangofbt-bindings-autostart-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        let server = RunningServer::start(HostOptions {
            bindings_provider_auto_start: false,
            config_dir: dir.clone(),
            udp_tracker_port: 0,
            solarxr_ws_port: None,
            solarxr_ws_compat_port: None,
            enable_desktop_ipc: false,
            enable_hid: false,
            auto_allow_unknown_udp: false,
            enable_oscquery: false,
            bind_loopback_only: true,
        })
        .expect("start server with auto-start disabled");
        assert!(!server.handle().bindings_provider_auto_start());
        server.shutdown().expect("shutdown server");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[cfg(all(feature = "bridge-osc", feature = "bridge-vmc"))]
    #[test]
    fn output_availability_tracks_vmc_and_vrchat_osc_transitions() {
        let (dir, server) = test_server();
        let engine = server.handle();

        assert!(!engine.core.output_availability().vmc_output_active());
        assert!(!engine.core.output_availability().vrchat_osc_output_active());

        let vmc_in = unused_udp_port();
        let vmc_out = unused_udp_port();
        for (key, json) in [
            ("vmcPortIn", vmc_in.to_string()),
            ("vmcPortOut", vmc_out.to_string()),
            ("vmcEnabled", "true".to_owned()),
        ] {
            engine
                .submit(Command::SetEngineSetting {
                    key: key.into(),
                    json: json.into(),
                })
                .unwrap()
                .wait_blocking()
                .unwrap();
        }
        let deadline = Instant::now() + Duration::from_secs(2);
        while !engine.core.output_availability().vmc_output_active() {
            assert!(
                Instant::now() < deadline,
                "VMC output did not become active"
            );
            thread::sleep(Duration::from_millis(10));
        }

        engine.record_vmc_output_error("connection refused".into());
        assert!(!engine.core.output_availability().vmc_output_active());
        engine.clear_vmc_output_error();
        assert!(engine.core.output_availability().vmc_output_active());

        engine
            .submit(Command::SetEngineSetting {
                key: "vmcEnabled".into(),
                json: "false".into(),
            })
            .unwrap()
            .wait_blocking()
            .unwrap();
        let deadline = Instant::now() + Duration::from_secs(2);
        while engine.core.output_availability().vmc_output_active() {
            assert!(Instant::now() < deadline, "VMC output did not deactivate");
            thread::sleep(Duration::from_millis(10));
        }

        engine
            .submit(Command::SetEngineSetting {
                key: "vrcAvatarInfo".into(),
                json: "false".into(),
            })
            .unwrap()
            .wait_blocking()
            .unwrap();
        let deadline = Instant::now() + Duration::from_secs(2);
        while engine.vrchat_osc_status().input_port.is_some() {
            assert!(Instant::now() < deadline, "avatar listener still running");
            thread::sleep(Duration::from_millis(10));
        }

        engine
            .submit(Command::SetEngineSetting {
                key: "vrcEnabled".into(),
                json: "true".into(),
            })
            .unwrap()
            .wait_blocking()
            .unwrap();
        let deadline = Instant::now() + Duration::from_secs(2);
        while engine.vrchat_osc_status().oscquery_port.is_none() {
            assert!(Instant::now() < deadline, "OSCQuery did not start");
            thread::sleep(Duration::from_millis(10));
        }
        assert!(!engine.core.output_availability().vrchat_osc_output_active());

        engine.vrc_osc().upsert_discovered_target(
            "VRChat-Client-A._osc._udp.local".into(),
            "VRChat-Client-A".into(),
            "127.0.0.1:9011".parse().unwrap(),
            None,
            100,
        );
        assert!(engine.core.output_availability().vrchat_osc_output_active());

        engine.vrc_osc().prune_discovered_targets(50_000, 30_000);
        assert!(!engine.core.output_availability().vrchat_osc_output_active());

        engine.vrc_osc().upsert_discovered_target(
            "VRChat-Client-A._osc._udp.local".into(),
            "VRChat-Client-A".into(),
            "127.0.0.1:9011".parse().unwrap(),
            None,
            50_100,
        );
        assert!(engine.core.output_availability().vrchat_osc_output_active());
        engine
            .vrc_osc()
            .remove_discovered_target("VRChat-Client-A._osc._udp.local");
        assert!(!engine.core.output_availability().vrchat_osc_output_active());

        server.shutdown().expect("shutdown server");
        let _ = std::fs::remove_dir_all(&dir);
    }
}

mod server_builder_tests {
    use std::io;
    use std::path::PathBuf;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
    use std::sync::mpsc;
    use std::thread::{self, JoinHandle};
    use std::time::{Duration, Instant};

    use dangofbt_domain::{
        ActiveStatus, ChannelIndex, HardwareTrackerId, IngressEvent, LiveChannel, PoseTime,
        RawRotation, RawSample, TrackerHardwareMeta, TrackerIdentity, TrackerStatus,
        TransportOrigin, TransportPolicy,
    };

    use dangofbt_host_core::{
        EgressBridge, EgressContext, HostOptions, HostResult, IngressContext, IngressTransport,
    };

    use super::super::RunningServer;

    fn unique_dir(prefix: &str) -> PathBuf {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let dir = std::env::temp_dir().join(format!(
            "{prefix}-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = std::fs::create_dir_all(&dir);
        dir
    }

    fn loopback_options(config_dir: PathBuf) -> HostOptions {
        HostOptions {
            config_dir,
            udp_tracker_port: 0,
            solarxr_ws_port: None,
            solarxr_ws_compat_port: None,
            enable_desktop_ipc: false,
            enable_hid: false,
            auto_allow_unknown_udp: false,
            enable_oscquery: false,
            bindings_provider_auto_start: false,
            bind_loopback_only: true,
        }
    }

    struct ExternalImuIngress {
        exited: Arc<AtomicBool>,
    }

    impl IngressTransport for ExternalImuIngress {
        fn name(&self) -> &'static str {
            "test-external-imu"
        }

        fn spawn(
            self: Box<Self>,
            ctx: IngressContext,
        ) -> HostResult<Option<JoinHandle<HostResult<()>>>> {
            let exited = self.exited;
            let ingress =
                ctx.mint_ingress(TransportOrigin::External(TransportPolicy::physical_imu()));
            let worker = thread::Builder::new()
                .name("test-external-imu".into())
                .spawn(move || {
                    let session = ingress.open_session()?;
                    let channel = LiveChannel {
                        session,
                        channel: ChannelIndex(0),
                    };
                    let id = HardwareTrackerId::external("test", "01")?;
                    ingress.push_lifecycle(IngressEvent::TrackerRegistered {
                        channel,
                        identity: TrackerIdentity::Persistent(id),
                        meta: TrackerHardwareMeta::default(),
                    })?;
                    let mut step = 0_u32;
                    loop {
                        let half = (step as f32) * 0.02;
                        let at = ingress.now();
                        let _ = ingress.try_push_sample(
                            channel,
                            RawSample {
                                captured_at: at,
                                pose_time: PoseTime(at.0),
                                rotation: Some(RawRotation::from_wire_xyzw([
                                    0.0,
                                    half.sin(),
                                    0.0,
                                    half.cos(),
                                ])),
                                position: None,
                                accel_mps2: None,
                                mag_ut: None,
                            },
                        );
                        step = step.wrapping_add(1);
                        if ctx.wait_stopping(Duration::from_millis(10)) {
                            break;
                        }
                    }
                    let _ = ingress.push_lifecycle(IngressEvent::SessionClosed { session });
                    exited.store(true, Ordering::Release);
                    Ok(())
                })?;
            Ok(Some(worker))
        }
    }

    struct PoseObserverEgress {
        observed_seq: Arc<AtomicU64>,
        exited: Arc<AtomicBool>,
    }

    impl EgressBridge for PoseObserverEgress {
        fn name(&self) -> &'static str {
            "test-pose-egress"
        }

        fn spawn(
            self: Box<Self>,
            ctx: EgressContext,
        ) -> HostResult<Option<JoinHandle<HostResult<()>>>> {
            let observed_seq = self.observed_seq;
            let exited = self.exited;
            let engine = ctx.core();
            let worker = thread::Builder::new()
                .name("test-pose-egress".into())
                .spawn(move || {
                    loop {
                        if let Some(seq) = engine.with_latest_pose(|pose| pose.map(|f| f.sequence))
                        {
                            observed_seq.fetch_max(seq, Ordering::Release);
                        }
                        if ctx.wait_stopping(Duration::from_millis(5)) {
                            break;
                        }
                    }
                    exited.store(true, Ordering::Release);
                    Ok(())
                })?;
            Ok(Some(worker))
        }
    }

    #[test]
    fn server_builder_runs_custom_external_imu_ingress_and_pose_egress() {
        let dir = unique_dir("dangofbt-builder-custom");
        let ingress_exited = Arc::new(AtomicBool::new(false));
        let egress_exited = Arc::new(AtomicBool::new(false));
        let observed_seq = Arc::new(AtomicU64::new(0));

        let server = RunningServer::builder(loopback_options(dir.clone()))
            .with_ingress(ExternalImuIngress {
                exited: Arc::clone(&ingress_exited),
            })
            .with_egress(PoseObserverEgress {
                observed_seq: Arc::clone(&observed_seq),
                exited: Arc::clone(&egress_exited),
            })
            .start()
            .expect("start server with custom ingress and egress");

        let expected_id = HardwareTrackerId::external("test", "01").expect("valid external id");
        assert_eq!(expected_id.to_string(), "ext:test:01");

        let engine = server.handle();
        let deadline = Instant::now() + Duration::from_secs(3);
        let mut saw_tracker = false;
        while Instant::now() < deadline {
            let overview = engine.latest_overview();
            if overview.trackers.iter().any(|row| {
                row.identity == TrackerIdentity::Persistent(expected_id.clone())
                    && row.status == TrackerStatus::Active(ActiveStatus::Ok)
            }) {
                saw_tracker = true;
                if observed_seq.load(Ordering::Acquire) > 1 {
                    break;
                }
            }
            thread::sleep(Duration::from_millis(10));
        }

        assert!(
            saw_tracker,
            "custom External IMU tracker did not register as Active(Ok)"
        );
        assert!(
            observed_seq.load(Ordering::Acquire) > 1,
            "custom egress bridge did not observe advancing solved poses"
        );

        server.shutdown().expect("shutdown server");
        assert!(ingress_exited.load(Ordering::Acquire));
        assert!(egress_exited.load(Ordering::Acquire));
        let _ = std::fs::remove_dir_all(&dir);
    }

    struct WaitStopIngress {
        started: mpsc::SyncSender<()>,
        drained: Arc<AtomicBool>,
    }

    impl IngressTransport for WaitStopIngress {
        fn name(&self) -> &'static str {
            "test-wait-stop-ingress"
        }

        fn spawn(
            self: Box<Self>,
            ctx: IngressContext,
        ) -> HostResult<Option<JoinHandle<HostResult<()>>>> {
            let started = self.started;
            let drained = self.drained;
            let worker = thread::Builder::new()
                .name("test-wait-stop-ingress".into())
                .spawn(move || {
                    let _ = started.send(());
                    let stopped = ctx.wait_stopping(Duration::from_secs(5));
                    assert!(
                        stopped,
                        "already-spawned worker must be signaled on partial startup failure"
                    );
                    drained.store(true, Ordering::Release);
                    Ok(())
                })?;
            Ok(Some(worker))
        }
    }

    struct FailingIngress {
        wait_started: mpsc::Receiver<()>,
    }

    impl IngressTransport for FailingIngress {
        fn name(&self) -> &'static str {
            "test-failing-ingress"
        }

        fn spawn(
            self: Box<Self>,
            _ctx: IngressContext,
        ) -> HostResult<Option<JoinHandle<HostResult<()>>>> {
            self.wait_started
                .recv_timeout(Duration::from_secs(2))
                .expect("first custom worker should start before second fails");
            Err(io::Error::other("simulated transport spawn failure").into())
        }
    }

    struct NeverSpawnedEgress {
        spawned: Arc<AtomicBool>,
    }

    impl EgressBridge for NeverSpawnedEgress {
        fn name(&self) -> &'static str {
            "test-never-spawned-egress"
        }

        fn spawn(
            self: Box<Self>,
            _ctx: EgressContext,
        ) -> HostResult<Option<JoinHandle<HostResult<()>>>> {
            self.spawned.store(true, Ordering::Release);
            Ok(None)
        }
    }

    #[test]
    fn server_builder_partial_startup_failure_drains_spawned_workers() {
        let dir = unique_dir("dangofbt-builder-partial-fail");
        let (tx, rx) = mpsc::sync_channel(1);
        let drained = Arc::new(AtomicBool::new(false));
        let egress_spawned = Arc::new(AtomicBool::new(false));

        let err = RunningServer::builder(loopback_options(dir.clone()))
            .with_ingress(WaitStopIngress {
                started: tx,
                drained: Arc::clone(&drained),
            })
            .with_ingress(FailingIngress { wait_started: rx })
            .with_egress(NeverSpawnedEgress {
                spawned: Arc::clone(&egress_spawned),
            })
            .start()
            .expect_err("failing transport should abort startup");

        assert!(
            err.to_string()
                .contains("simulated transport spawn failure"),
            "unexpected error: {err}"
        );
        assert!(
            drained.load(Ordering::Acquire),
            "already-spawned worker must be joined before start() returns Err"
        );
        assert!(
            !egress_spawned.load(Ordering::Acquire),
            "bridges registered after a failing transport must not be spawned"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }
}
