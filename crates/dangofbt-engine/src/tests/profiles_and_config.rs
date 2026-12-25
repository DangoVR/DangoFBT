use super::*;

#[test]
fn device_preferences_apply_to_live_hardware_without_an_existing_config() {
    let mut core = engine();
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(16, 4);
    let channel = channel(1, 0);
    let id = HardwareTrackerId::HidRadio {
        wireless_addr: [1; 6],
    };
    let dongle = DongleId("serial-1".into());
    admit(&mut ring, 0, open(channel, TransportOrigin::HidLegacy));
    admit(
        &mut ring,
        0,
        WorldInput::Ingress(IngressEvent::DongleAttached {
            session: channel.session,
            dongle: dongle.clone(),
            meta: Default::default(),
        }),
    );
    admit(&mut ring, 0, registered(channel, id.clone(), None));
    let rename = Command::RenameDongle {
        id: dongle.0.clone(),
        name: Some("waist".into()),
    };
    let mag = Command::SetTrackerMagnetometer {
        id: id.to_string().into(),
        enabled: false,
    };
    for (i, cmd) in [rename.clone(), mag.clone(), rename, mag]
        .into_iter()
        .enumerate()
    {
        admit(&mut ring, 0, command(i as u64 + 1, cmd));
    }
    core.advance(ring.seal(ms(0)), &mut out);
    let saves: Vec<_> = out
        .effects
        .iter()
        .filter_map(|effect| match effect {
            EngineEffect::ScheduleSave { snapshot, .. } => Some(snapshot),
            _ => None,
        })
        .collect();
    assert_eq!(saves.len(), 2);
    assert_eq!(
        saves[1]
            .devices()
            .dongle(&dongle)
            .unwrap()
            .custom_name
            .as_deref(),
        Some("waist")
    );
    assert_eq!(
        saves[1].devices().tracker(&id).unwrap().mag_enabled,
        Some(false)
    );
}

#[test]
fn host_checklist_facts_and_hand_driver_routing_drive_checklist_snapshot() {
    use crate::{
        AsyncOutcome, CHECKLIST_STANDABLE_INSTALLED_BIT, CHECKLIST_STEAMVR_DISCONNECTED_BIT,
        HostChecklistFacts,
    };
    use dangofbt_domain::RoutingOutput;
    use dangofbt_state::ChecklistStep;

    let mut core = engine();
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(32, 8);

    // Enable VRChat OSC so VRCHAT_OSC_TRACKING_DISABLED becomes eligible.
    admit(
        &mut ring,
        1,
        command(
            1,
            Command::SetEngineSetting {
                key: "vrcEnabled".into(),
                json: "true".into(),
            },
        ),
    );
    admit(
        &mut ring,
        2,
        command(
            2,
            Command::SetEngineSetting {
                key: "automaticRouting".into(),
                json: "false".into(),
            },
        ),
    );
    core.advance(ring.seal(ms(2)), &mut out);
    let epoch = core.project_overview().profile_epoch;

    let facts = HostChecklistFacts {
        public_networks: Some(Box::new([Some("Airport Wi-Fi".into()), None])),
        vrchat_settings_valid: Some(false),
        osc_tracking_disabled_in_vrchat: true,
        desktop_steamvr_supported: true,
        steamvr_driver_installed: true,
        steamvr_driver_blocked: true,
        steamvr_driver_enabled_in_steamvr: false,
        standable_installed: true,
    };
    admit(
        &mut ring,
        3,
        WorldInput::AsyncCompleted(AsyncOutcome::HostChecklistUpdated(facts.clone())),
    );
    core.advance(ring.seal(ms(3)), &mut out);

    let (overview, checklist) = core.project_overview_and_checklist();
    assert_eq!(overview.checklist_bits, checklist.pending_bits);
    assert_ne!(
        checklist.pending_bits & ChecklistStep::NetworkProfilePublic.bit(),
        0
    );
    assert_ne!(
        checklist.pending_bits & ChecklistStep::VrChatSettings.bit(),
        0
    );
    assert_ne!(
        checklist.pending_bits & ChecklistStep::VrChatOscTrackingDisabled.bit(),
        0
    );
    assert_ne!(
        checklist.pending_bits & CHECKLIST_STEAMVR_DISCONNECTED_BIT,
        0
    );
    assert_ne!(
        checklist.pending_bits & CHECKLIST_STANDABLE_INSTALLED_BIT,
        0
    );
    assert!(checklist.steamvr_driver_blocked);
    assert!(checklist.standable_installed);
    assert_eq!(
        checklist.public_adapters.as_ref(),
        &[Box::<str>::from("Airport Wi-Fi"), "[no name]".into()]
    );

    // Duplicate HostChecklistUpdated must be a no-op on overview_revision.
    let rev_before = core.overview_revision();
    admit(
        &mut ring,
        4,
        WorldInput::AsyncCompleted(AsyncOutcome::HostChecklistUpdated(facts)),
    );
    core.advance(ring.seal(ms(4)), &mut out);
    assert_eq!(core.overview_revision(), rev_before);

    // Connect SteamVR driver + controller on RightHand + route LeftHand to Driver -> STEAMVR_HANDS_ENABLED pending.
    let drv = channel(2, 0);
    admit(&mut ring, 5, open(drv, TransportOrigin::Driver));
    admit(
        &mut ring,
        5,
        registered(
            drv,
            HardwareTrackerId::Driver {
                hardware_id: "controller-r".into(),
            },
            None,
        ),
    );
    core.advance(ring.seal(ms(5)), &mut out);
    let drv_key = core.project_overview().trackers[0].key;
    admit(
        &mut ring,
        6,
        command(
            3,
            Command::AssignTracker {
                tracker: drv_key,
                epoch,
                bone: Some(Bone::RightHand),
            },
        ),
    );
    admit(
        &mut ring,
        6,
        command(
            4,
            Command::SetBoneRouting {
                bones: Box::new([Bone::LeftHand]),
                output: RoutingOutput::Driver,
                enabled: true,
                epoch,
            },
        ),
    );
    core.advance(ring.seal(ms(6)), &mut out);
    let (_, after_driver) = core.project_overview_and_checklist();
    assert_eq!(
        after_driver.pending_bits & CHECKLIST_STEAMVR_DISCONNECTED_BIT,
        0
    );
    assert_ne!(
        after_driver.pending_bits & ChecklistStep::SteamVrHandsEnabled.bit(),
        0
    );
}

#[test]
fn network_profile_checklist_hides_when_using_receiver_and_shows_with_udp() {
    use crate::{AsyncOutcome, HostChecklistFacts};
    use dangofbt_state::ChecklistStep;

    let mut core = engine();
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(32, 8);
    let facts = HostChecklistFacts {
        public_networks: Some(Box::new([Some("Public Wi-Fi".into())])),
        ..Default::default()
    };
    admit(
        &mut ring,
        1,
        WorldInput::AsyncCompleted(AsyncOutcome::HostChecklistUpdated(facts.clone())),
    );
    core.advance(ring.seal(ms(1)), &mut out);
    let (_, initial) = core.project_overview_and_checklist();
    assert_ne!(
        initial.enabled_bits & ChecklistStep::NetworkProfilePublic.bit(),
        0
    );
    assert_ne!(
        initial.pending_bits & ChecklistStep::NetworkProfilePublic.bit(),
        0
    );

    let hid = channel(1, 0);
    let dongle = DongleId("dongle-1".into());
    admit(&mut ring, 2, open(hid, TransportOrigin::HidV3));
    admit(
        &mut ring,
        2,
        WorldInput::Ingress(IngressEvent::DongleAttached {
            session: hid.session,
            dongle,
            meta: Default::default(),
        }),
    );
    core.advance(ring.seal(ms(2)), &mut out);
    let (_, with_dongle) = core.project_overview_and_checklist();
    assert_eq!(
        with_dongle.enabled_bits & ChecklistStep::NetworkProfilePublic.bit(),
        0
    );
    assert_eq!(
        with_dongle.pending_bits & ChecklistStep::NetworkProfilePublic.bit(),
        0
    );

    let udp = channel(2, 0);
    admit(&mut ring, 3, open(udp, TransportOrigin::Udp));
    admit(
        &mut ring,
        3,
        registered(
            udp,
            HardwareTrackerId::Udp {
                device_mac_or_host: "AA:BB:CC:DD:EE:01".into(),
                sensor_index: 0,
            },
            None,
        ),
    );
    core.advance(ring.seal(ms(3)), &mut out);
    let (_, with_udp) = core.project_overview_and_checklist();
    assert_ne!(
        with_udp.enabled_bits & ChecklistStep::NetworkProfilePublic.bit(),
        0
    );
    assert_ne!(
        with_udp.pending_bits & ChecklistStep::NetworkProfilePublic.bit(),
        0
    );

    let mut devices = dangofbt_state::DevicesConfig::default();
    devices
        .trackers
        .insert("hid:123456ABCDEF".to_owned(), Default::default());
    let saved_snapshot = dangofbt_state::PersistentSnapshot::from_profiles(
        dangofbt_domain::Revision(0),
        Default::default(),
        SettingsProfile::default(),
        dangofbt_state::UserProfile::default(),
        devices,
    );
    let mut saved_core = TrackingCore::with_snapshot(
        SkeletonSolver::new([BoneState::DEFAULT; BONE_COUNT]),
        &saved_snapshot,
    );
    let mut saved_ring = AdmissionRing::new(16, 4);
    admit(
        &mut saved_ring,
        1,
        WorldInput::AsyncCompleted(AsyncOutcome::HostChecklistUpdated(facts.clone())),
    );
    saved_core.advance(saved_ring.seal(ms(1)), &mut out);
    let (_, saved_report) = saved_core.project_overview_and_checklist();
    assert_eq!(
        saved_report.enabled_bits & ChecklistStep::NetworkProfilePublic.bit(),
        0
    );
    assert_eq!(
        saved_report.pending_bits & ChecklistStep::NetworkProfilePublic.bit(),
        0
    );

    let mut hybrid_devices = dangofbt_state::DevicesConfig::default();
    hybrid_devices
        .trackers
        .insert("hid:123456ABCDEF".to_owned(), Default::default());
    hybrid_devices
        .trackers
        .insert("udp:AA:BB:CC:DD:EE:01:0".to_owned(), Default::default());
    let hybrid_snapshot = dangofbt_state::PersistentSnapshot::from_profiles(
        dangofbt_domain::Revision(0),
        Default::default(),
        SettingsProfile::default(),
        dangofbt_state::UserProfile::default(),
        hybrid_devices,
    );
    let mut hybrid_core = TrackingCore::with_snapshot(
        SkeletonSolver::new([BoneState::DEFAULT; BONE_COUNT]),
        &hybrid_snapshot,
    );
    let mut hybrid_ring = AdmissionRing::new(16, 4);
    let hybrid_hid = channel(20, 0);
    admit(
        &mut hybrid_ring,
        1,
        WorldInput::AsyncCompleted(AsyncOutcome::HostChecklistUpdated(facts)),
    );
    admit(
        &mut hybrid_ring,
        2,
        open(hybrid_hid, TransportOrigin::HidV3),
    );
    admit(
        &mut hybrid_ring,
        2,
        WorldInput::Ingress(IngressEvent::DongleAttached {
            session: hybrid_hid.session,
            dongle: DongleId("hybrid-rx".into()),
            meta: Default::default(),
        }),
    );
    hybrid_core.advance(hybrid_ring.seal(ms(2)), &mut out);
    let (_, hybrid_report) = hybrid_core.project_overview_and_checklist();
    assert_ne!(
        hybrid_report.enabled_bits & ChecklistStep::NetworkProfilePublic.bit(),
        0
    );
    assert_ne!(
        hybrid_report.pending_bits & ChecklistStep::NetworkProfilePublic.bit(),
        0
    );
}

#[test]
fn concurrent_tracker_warning_requires_live_desktop_driver_and_both_outputs() {
    use crate::{AsyncOutcome, CHECKLIST_STEAMVR_OSC_TRACKERS_BIT as BIT, HostChecklistFacts};

    let mut core = engine();
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(16, 4);
    let driver = channel(2, 0);
    let host = |desktop_steamvr_supported| {
        WorldInput::AsyncCompleted(AsyncOutcome::HostChecklistUpdated(HostChecklistFacts {
            desktop_steamvr_supported,
            ..Default::default()
        }))
    };
    let setting = |ticket, key: &str, value: &str| {
        command(
            ticket,
            Command::SetEngineSetting {
                key: key.into(),
                json: value.into(),
            },
        )
    };
    for (at, input, expected) in [
        (1, host(true), false),
        (2, open(driver, TransportOrigin::Driver), false),
        (3, setting(1, "vrcEnabled", "true"), true),
        (4, setting(2, "vrcAvatarInfo", "false"), true),
        (5, setting(3, "driverTrackerOutput", "false"), false),
        (6, setting(4, "driverTrackerOutput", "true"), true),
        (7, setting(5, "driverEnabled", "false"), false),
        (8, setting(6, "driverEnabled", "true"), true),
        (9, host(false), false),
        (10, host(true), true),
        (11, close(driver), false),
    ] {
        admit(&mut ring, at, input);
        core.advance(ring.seal(ms(at)), &mut out);
        let (overview, checklist) = core.project_overview_and_checklist();
        assert_eq!(overview.checklist_bits & BIT != 0, expected, "tick {at}");
        assert_eq!(checklist.enabled_bits & BIT != 0, expected, "tick {at}");
    }
}

#[test]
fn reset_settings_restores_default_profiles_and_values() {
    let mut core = engine();
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(16, 4);
    let mut custom = SettingsProfile::default();
    custom.set_continuous_calibration_enabled(false);
    custom
        .set_ui_value_json("stepMountingAlgorithm", r#""quick""#)
        .unwrap();
    core.register_settings_profile("custom".into(), custom);
    admit(
        &mut ring,
        0,
        command(1, Command::SwitchSettingsProfile("custom".into())),
    );
    admit(
        &mut ring,
        0,
        command(
            2,
            Command::SetEngineSetting {
                key: "magnetometer".into(),
                json: "true".into(),
            },
        ),
    );
    admit(&mut ring, 1, command(3, Command::ResetSettings));
    core.advance(ring.seal(ms(1)), &mut out);

    let overview = core.project_overview();
    assert_eq!(overview.active_settings_profile.as_ref(), "default");
    assert_eq!(overview.active_user_profile.as_ref(), "default");
    let latest_save = out
        .effects
        .iter()
        .rev()
        .find_map(|effect| match effect {
            EngineEffect::ScheduleSave { snapshot, .. } => Some(snapshot),
            _ => None,
        })
        .unwrap();
    assert!(!latest_save.settings().global_mag_enabled());
    assert!(latest_save.settings().continuous_calibration_enabled());
    assert_eq!(latest_save.settings().step_mounting_algorithm(), "ENHANCED");
}

#[test]
fn set_error_reporting_consent_updates_global_snapshot_and_receipts() {
    let mut core = engine();
    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(16, 4);

    let reply_for = |effects: &[EngineEffect], ticket: u64| {
        effects
            .iter()
            .rev()
            .find_map(|effect| match effect {
                EngineEffect::CommandReply { ticket_id, result } if ticket_id.get() == ticket => {
                    Some(*result)
                }
                _ => None,
            })
            .expect("missing command reply")
    };
    let save_count = |effects: &[EngineEffect]| {
        effects
            .iter()
            .filter(|effect| matches!(effect, EngineEffect::ScheduleSave { .. }))
            .count()
    };
    let latest_save = |effects: &[EngineEffect]| {
        effects
            .iter()
            .rev()
            .find_map(|effect| match effect {
                EngineEffect::ScheduleSave { snapshot, .. } => Some(snapshot.clone()),
                _ => None,
            })
            .expect("missing scheduled save")
    };

    admit(
        &mut ring,
        0,
        command(1, Command::SetErrorReportingConsent { allowed: true }),
    );
    core.advance(ring.seal(ms(0)), &mut out);
    let rev1 = match reply_for(&out.effects, 1).unwrap() {
        CommandReceipt::Applied { accepted_rev } => accepted_rev,
        other => panic!("expected Applied receipt, got {other:?}"),
    };
    assert_eq!(save_count(&out.effects), 1);
    let snap1 = latest_save(&out.effects);
    assert_eq!(snap1.global().error_reporting.consent, "ALLOWED");
    assert!(snap1.global().error_reporting.consent_version >= 1);

    admit(
        &mut ring,
        1,
        command(2, Command::SetErrorReportingConsent { allowed: true }),
    );
    core.advance(ring.seal(ms(1)), &mut out);
    assert_eq!(
        reply_for(&out.effects, 2).unwrap(),
        CommandReceipt::Unchanged { current_rev: rev1 }
    );
    assert_eq!(save_count(&out.effects), 1);

    admit(
        &mut ring,
        2,
        command(3, Command::SetErrorReportingConsent { allowed: false }),
    );
    core.advance(ring.seal(ms(2)), &mut out);
    let rev2 = match reply_for(&out.effects, 3).unwrap() {
        CommandReceipt::Applied { accepted_rev } => accepted_rev,
        other => panic!("expected Applied receipt, got {other:?}"),
    };
    assert!(rev2 > rev1);
    assert_eq!(save_count(&out.effects), 2);
    let snap2 = latest_save(&out.effects);
    assert_eq!(snap2.global().error_reporting.consent, "DENIED");
    assert!(snap2.global().error_reporting.consent_version >= 1);

    admit(
        &mut ring,
        3,
        command(4, Command::SetErrorReportingConsent { allowed: false }),
    );
    core.advance(ring.seal(ms(3)), &mut out);
    assert_eq!(
        reply_for(&out.effects, 4).unwrap(),
        CommandReceipt::Unchanged { current_rev: rev2 }
    );
    assert_eq!(save_count(&out.effects), 2);
}

#[test]
fn profile_catalog_returns_sorted_deduplicated_active_and_inactive_profiles() {
    use crate::ProfileCatalog;
    use dangofbt_state::UserProfile;

    let mut core = engine();
    assert_eq!(
        core.profile_catalog(),
        ProfileCatalog {
            settings: vec!["default".to_owned()],
            user: vec!["default".to_owned()],
        }
    );

    core.register_settings_profile("zebra".to_owned(), SettingsProfile::default());
    core.register_settings_profile("alpha".to_owned(), SettingsProfile::default());
    core.register_settings_profile("default".to_owned(), SettingsProfile::default());
    core.register_user_profile("tall".to_owned(), UserProfile::default());
    core.register_user_profile("short".to_owned(), UserProfile::default());

    assert_eq!(
        core.profile_catalog(),
        ProfileCatalog {
            settings: vec!["alpha".to_owned(), "default".to_owned(), "zebra".to_owned()],
            user: vec!["default".to_owned(), "short".to_owned(), "tall".to_owned()],
        }
    );

    let mut out = Collect::default();
    let mut ring = AdmissionRing::new(16, 4);
    admit(
        &mut ring,
        0,
        command(1, Command::SwitchSettingsProfile("zebra".into())),
    );
    core.advance(ring.seal(ms(0)), &mut out);
    assert_eq!(
        core.profile_catalog().settings,
        vec!["alpha".to_owned(), "default".to_owned(), "zebra".to_owned()]
    );
}
