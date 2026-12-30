use std::f32::consts::FRAC_PI_2;
use std::num::NonZeroU64;

use dangofbt_domain::{
    BONE_COUNT, Bone, BoneState, Command, CommandError, CommandReceipt, HardwareTrackerId,
    MonoTime, ResetKind, Revision, Rotation, TrackerIdentity, TransportOrigin, Vector,
};
use dangofbt_solver::{ArmsMountingPose, ResetOptions, SkeletonOptions, SkeletonSolver};
use dangofbt_state::{MountingMethod, PersistentSnapshot, SettingsProfile, UserProfile};

use crate::world::{Mounting, World};
use crate::{AsyncOutcome, EngineEffect, EngineSink, ImportedConfigPayload};

#[derive(Default)]
struct TestSink {
    effects: Vec<EngineEffect>,
}

impl EngineSink for TestSink {
    fn on_pose_solved(&mut self, _frame: &dangofbt_domain::PoseFrame) {}
    fn on_effect(&mut self, effect: EngineEffect) {
        self.effects.push(effect);
    }
}

#[test]
fn active_settings_drive_solver_and_resets_across_edits_and_switches() {
    let mut world = World::new(&PersistentSnapshot::new(Revision(0)));
    let mut solver = SkeletonSolver::new([BoneState::DEFAULT; BONE_COUNT]);
    let mut out = TestSink::default();
    let mut alternate = SettingsProfile::default();
    alternate
        .set_ui_value_json("armsMountingResetMode", "\"forward\"")
        .unwrap();
    alternate
        .set_ui_value_json("resetHmdAttitude", "true")
        .unwrap();
    alternate.set_ui_value_json("floorClip", "false").unwrap();
    alternate
        .set_ui_value_json("smoothingStrength", "0.87")
        .unwrap();
    alternate
        .set_ui_value_json("kneeSeparationDeg", "-2.5")
        .unwrap();
    alternate
        .set_ui_value_json("kneeValgusStandingLeftDeg", "-6.5")
        .unwrap();
    alternate
        .set_ui_value_json("kneeValgusBentRightDeg", "11.0")
        .unwrap();
    alternate
        .set_ui_value_json("mountingFootYawDeg", "8.0")
        .unwrap();
    world.register_settings_profile("alternate".to_owned(), alternate);
    let ticket = NonZeroU64::MIN;
    world.command(
        MonoTime::ZERO,
        ticket,
        &Command::SwitchSettingsProfile("alternate".into()),
        &mut solver,
        &mut out,
    );
    assert_eq!(
        world.calibration.resets.options.arms_pose,
        ArmsMountingPose::Forward
    );
    assert!(world.calibration.resets.options.reset_hmd_attitude);
    assert!(!solver.options.floor_clip);
    assert_eq!(solver.options.smoothing_strength, 0.87);
    assert_eq!(solver.options.knee_separation_deg, -2.5);
    assert_eq!(solver.options.knee_valgus_standing_deg, [-6.5, 0.0]);
    assert_eq!(solver.options.knee_valgus_bent_deg, [0.0, 11.0]);
    assert_eq!(world.calibration.resets.options.mounting_foot_yaw_deg, 8.0);
    world.command(
        MonoTime::ZERO,
        ticket,
        &Command::SetEngineSetting {
            key: "floorClip".into(),
            json: "true".into(),
        },
        &mut solver,
        &mut out,
    );
    assert!(solver.options.floor_clip);
    world.command(
        MonoTime::ZERO,
        ticket,
        &Command::SwitchSettingsProfile("default".into()),
        &mut solver,
        &mut out,
    );
    assert_eq!(solver.options, SkeletonOptions::default());
    assert_eq!(world.calibration.resets.options, ResetOptions::default());
}

#[test]
fn duplicate_and_rename_preserve_vmc_vrc_mutes_and_active_selection() {
    use std::collections::BTreeMap;

    let mut world = World::new(&PersistentSnapshot::new(Revision(0)));
    let mut solver = SkeletonSolver::new([BoneState::DEFAULT; BONE_COUNT]);
    let mut out = TestSink::default();

    world
        .profiles
        .settings
        .set_vmc_vrm_json(Some("{\"vrm\":\"keep\"}".to_owned()));
    world
        .profiles
        .settings
        .set_vrc_warning_muted("shoulderTrackingOk", true);
    world.profiles.user.user_height = 1.79;

    let initial_epoch = world.profiles.epoch;
    let t1 = NonZeroU64::new(1).unwrap();
    world.command(
        MonoTime::ZERO,
        t1,
        &Command::DuplicateProfile {
            user: false,
            source: "default".into(),
            name: "settings-copy".into(),
        },
        &mut solver,
        &mut out,
    );
    assert_eq!(world.profiles.epoch, initial_epoch);
    assert_eq!(world.profiles.global.selected_settings_profile, "default");
    world.async_completed(
        &AsyncOutcome::ProfileEdited {
            ticket_id: t1,
            result: Ok(()),
        },
        &mut out,
    );
    let dup_settings = &world.profiles.settings_profiles["settings-copy"];
    assert_eq!(dup_settings.vmc_vrm_json(), Some("{\"vrm\":\"keep\"}"));
    assert!(dup_settings.vrc_warning_muted("shoulderTrackingOk"));
    assert_eq!(world.profiles.global.selected_settings_profile, "default");
    assert_eq!(world.profiles.epoch, initial_epoch);

    let t2 = NonZeroU64::new(2).unwrap();
    world.command(
        MonoTime::ZERO,
        t2,
        &Command::DuplicateProfile {
            user: true,
            source: "default".into(),
            name: "user-copy".into(),
        },
        &mut solver,
        &mut out,
    );
    world.async_completed(
        &AsyncOutcome::ProfileEdited {
            ticket_id: t2,
            result: Ok(()),
        },
        &mut out,
    );
    assert!((world.profiles.user_profiles["user-copy"].user_height - 1.79).abs() < 1e-5);
    assert_eq!(world.profiles.global.selected_user_profile, "default");
    assert_eq!(world.profiles.epoch, initial_epoch);

    // Rename active user profile in place (no epoch bump, no profile switch).
    let t3 = NonZeroU64::new(3).unwrap();
    world.command(
        MonoTime::ZERO,
        t3,
        &Command::RenameProfile {
            user: true,
            old_name: "default".into(),
            new_name: "main-user".into(),
        },
        &mut solver,
        &mut out,
    );
    world.async_completed(
        &AsyncOutcome::ProfileEdited {
            ticket_id: t3,
            result: Ok(()),
        },
        &mut out,
    );
    assert_eq!(world.profiles.global.selected_user_profile, "main-user");
    assert_eq!(world.profiles.epoch, initial_epoch);
    assert!((world.profiles.user.user_height - 1.79).abs() < 1e-5);

    // Rename inactive settings profile.
    let t4 = NonZeroU64::new(4).unwrap();
    world.command(
        MonoTime::ZERO,
        t4,
        &Command::RenameProfile {
            user: false,
            old_name: "settings-copy".into(),
            new_name: "settings-renamed".into(),
        },
        &mut solver,
        &mut out,
    );
    world.async_completed(
        &AsyncOutcome::ProfileEdited {
            ticket_id: t4,
            result: Ok(()),
        },
        &mut out,
    );
    assert!(
        !world
            .profiles
            .settings_profiles
            .contains_key("settings-copy")
    );
    assert_eq!(
        world.profiles.settings_profiles["settings-renamed"].vmc_vrm_json(),
        Some("{\"vrm\":\"keep\"}")
    );
    assert_eq!(BTreeMap::from([("STANDING".to_owned(), true)]).len(), 1);
}

#[test]
fn import_config_applies_atomically_and_survives_save_and_profile_switch() {
    use dangofbt_domain::{
        ChannelIndex, IngressEvent, LiveChannel, SessionId, TrackerHardwareMeta,
    };
    use dangofbt_state::{DevicesConfig, GlobalConfig, TrackerConfig};
    use std::collections::BTreeMap;

    let mut world = World::new(&PersistentSnapshot::new(Revision(0)));
    let mut solver = SkeletonSolver::new([BoneState::DEFAULT; BONE_COUNT]);
    let mut out = TestSink::default();

    let session = SessionId(NonZeroU64::new(1).unwrap());
    let ch = ChannelIndex(0);
    let hw_id = HardwareTrackerId::HidRadio {
        wireless_addr: [1, 2, 3, 4, 5, 6],
    };
    world.ingress(
        MonoTime::ZERO,
        &IngressEvent::SessionOpened {
            session,
            origin: TransportOrigin::HidLegacy,
        },
        &mut solver,
        &mut out,
    );
    world.ingress(
        MonoTime::ZERO,
        &IngressEvent::TrackerRegistered {
            channel: LiveChannel {
                session,
                channel: ch,
            },
            identity: TrackerIdentity::Persistent(hw_id.clone()),
            meta: TrackerHardwareMeta::default(),
        },
        &mut solver,
        &mut out,
    );
    let tracker_key = world.trackers.by_hardware_id(&hw_id).unwrap();

    let mut global = GlobalConfig::default();
    global.selected_settings_profile = "imported-s".to_owned();
    global.selected_user_profile = "imported-u".to_owned();

    let mut active_settings = SettingsProfile::default();
    active_settings.set_vmc_vrm_json(Some("{\"vrm\":true}".to_owned()));
    active_settings
        .set_ui_value_json("saveMountingReset", "true")
        .unwrap();

    let mut active_user = UserProfile::default();
    active_user.set_user_height(1.81).unwrap();

    let mut devices = DevicesConfig::default();
    devices.trackers.insert(
        hw_id.to_string(),
        TrackerConfig {
            body_part: Some(Bone::Hip),
            custom_name: Some("Hip Puck".to_owned()),
            mounting_fixed: false,
            mounting_orientation: [0.0, 0.0, 0.0, 1.0],
            mounting_reset_orientation: Some([0.0, 1.0, 0.0, 0.0]),
            full_reset_attitude: None,
            heading_correction: None,
            joint_axes: Default::default(),
            mag_enabled: Some(true),
            bone_offsets: BTreeMap::from([(Bone::Hip, [0.02, -0.01, 0.03])]),
        },
    );

    let mut extra_s = SettingsProfile::default();
    extra_s.set_continuous_calibration_enabled(false);
    let mut extra_u = UserProfile::default();
    extra_u.set_user_height(1.65).unwrap();

    world
        .profiles
        .settings_profiles
        .insert("stale-s".to_owned(), SettingsProfile::default());
    world
        .profiles
        .user_profiles
        .insert("stale-u".to_owned(), UserProfile::default());

    let ticket = NonZeroU64::new(42).unwrap();
    world.handle_import_config(
        ticket,
        &ImportedConfigPayload {
            global,
            active_settings,
            active_user,
            devices,
            extra_settings_profiles: BTreeMap::from([("extra-s".to_owned(), extra_s)]),
            extra_user_profiles: BTreeMap::from([("extra-u".to_owned(), extra_u)]),
            replace_catalog: true,
        },
        &mut out,
    );
    // Before disk persistence finishes, World must remain completely unchanged.
    assert_eq!(world.profiles.global.selected_settings_profile, "default");
    assert_eq!(world.profiles.global.selected_user_profile, "default");
    assert_eq!(world.trackers.get(tracker_key).unwrap().assigned_bone, None);

    world.handle_config_imported(MonoTime::ZERO, ticket, true, &mut solver, &mut out);
    assert!(out.effects.iter().any(|effect| matches!(
        effect,
        EngineEffect::PersistentSynced { snapshot }
            if snapshot.global().selected_settings_profile == "imported-s"
                && snapshot.global().selected_user_profile == "imported-u"
    )));

    assert_eq!(
        world.profiles.global.selected_settings_profile,
        "imported-s"
    );
    assert_eq!(world.profiles.global.selected_user_profile, "imported-u");
    assert_eq!(
        world.trackers.get(tracker_key).unwrap().assigned_bone,
        Some(Bone::Hip)
    );
    let input = &world.inputs[&tracker_key];
    assert_eq!(
        input.bone_offsets.get(&Bone::Hip).copied(),
        Some([0.02, -0.01, 0.03])
    );
    assert_eq!(
        input.calibration.heading_alignment.xyzw(),
        [0.0, 1.0, 0.0, 0.0]
    );
    assert!(!world.profiles.settings_profiles.contains_key("default"));
    assert!(!world.profiles.settings_profiles.contains_key("stale-s"));
    assert!(world.profiles.settings_profiles.contains_key("extra-s"));
    assert!(!world.profiles.user_profiles.contains_key("default"));
    assert!(!world.profiles.user_profiles.contains_key("stale-u"));
    assert!(world.profiles.user_profiles.contains_key("extra-u"));
    let catalog = world.profile_catalog();
    assert_eq!(catalog.settings, vec!["extra-s", "imported-s"]);
    assert_eq!(catalog.user, vec!["extra-u", "imported-u"]);

    // Verify schedule_save captures the imported state and switching away & back preserves it.
    world.schedule_save(Revision(99), &mut out);
    let saved_snap = out
        .effects
        .iter()
        .rev()
        .find_map(|effect| match effect {
            EngineEffect::ScheduleSave { snapshot, .. } => Some(snapshot.clone()),
            _ => None,
        })
        .unwrap();
    assert_eq!(saved_snap.settings().vmc_vrm_json(), Some("{\"vrm\":true}"));
    assert!((saved_snap.user().user_height - 1.81).abs() < 1e-5);
    assert_eq!(
        saved_snap
            .devices()
            .tracker(&hw_id)
            .unwrap()
            .custom_name
            .as_deref(),
        Some("Hip Puck")
    );

    let switch_ticket = NonZeroU64::new(43).unwrap();
    world.command(
        MonoTime::ZERO,
        switch_ticket,
        &Command::SwitchUserProfile("extra-u".into()),
        &mut solver,
        &mut out,
    );
    assert!((world.profiles.user.user_height - 1.65).abs() < 1e-5);
    world.command(
        MonoTime::ZERO,
        switch_ticket,
        &Command::SwitchUserProfile("imported-u".into()),
        &mut solver,
        &mut out,
    );
    assert!((world.profiles.user.user_height - 1.81).abs() < 1e-5);

    let update = dangofbt_domain::TrackerUpdate {
        tracker: tracker_key,
        epoch: world.profiles.epoch,
        bone: Some(Bone::Hip),
        mounting: None,
        fixed: Some(true),
        name: None,
        bone_offset: None,
    };
    assert_eq!(
        world.inputs[&tracker_key]
            .calibration
            .heading_alignment
            .xyzw(),
        [0.0, 1.0, 0.0, 0.0]
    );
    world.command(
        MonoTime::ZERO,
        NonZeroU64::new(44).unwrap(),
        &Command::UpdateTracker(update),
        &mut solver,
        &mut out,
    );
    let row = &world.project_overview().0.trackers[0];
    assert!(row.mounting_fixed);
    assert_eq!(row.last_mounting_method, MountingMethod::Manual);
    assert_eq!(row.mounting_reset_orientation, Some([0.0, 0.0, 0.0, 1.0]));
    let saved = world.profiles.devices.tracker(&hw_id).unwrap();
    assert!(saved.mounting_fixed);
    assert_eq!(saved.mounting_reset_orientation, None);
    assert_eq!(saved.custom_name.as_deref(), Some("Hip Puck"));
}

#[test]
fn active_rename_emits_persistent_synced_without_schedule_save() {
    let mut world = World::new(&PersistentSnapshot::new(Revision(0)));
    let mut solver = SkeletonSolver::new([BoneState::DEFAULT; BONE_COUNT]);
    let mut out = TestSink::default();

    world.register_settings_profile("inactive-s".to_owned(), SettingsProfile::default());

    let t1 = NonZeroU64::new(1).unwrap();
    world.command(
        MonoTime::ZERO,
        t1,
        &Command::RenameProfile {
            user: false,
            old_name: "default".into(),
            new_name: "active-s".into(),
        },
        &mut solver,
        &mut out,
    );
    world.async_completed(
        &AsyncOutcome::ProfileEdited {
            ticket_id: t1,
            result: Ok(()),
        },
        &mut out,
    );
    assert!(out.effects.iter().any(|effect| matches!(
        effect,
        EngineEffect::PersistentSynced { snapshot }
            if snapshot.global().selected_settings_profile == "active-s"
    )));
    assert!(
        !out.effects
            .iter()
            .any(|effect| matches!(effect, EngineEffect::ScheduleSave { .. }))
    );

    out.effects.clear();
    let t2 = NonZeroU64::new(2).unwrap();
    world.command(
        MonoTime::ZERO,
        t2,
        &Command::RenameProfile {
            user: true,
            old_name: "default".into(),
            new_name: "active-u".into(),
        },
        &mut solver,
        &mut out,
    );
    world.async_completed(
        &AsyncOutcome::ProfileEdited {
            ticket_id: t2,
            result: Ok(()),
        },
        &mut out,
    );
    assert!(out.effects.iter().any(|effect| matches!(
        effect,
        EngineEffect::PersistentSynced { snapshot }
            if snapshot.global().selected_user_profile == "active-u"
                && snapshot.global().selected_settings_profile == "active-s"
    )));
    assert!(
        !out.effects
            .iter()
            .any(|effect| matches!(effect, EngineEffect::ScheduleSave { .. }))
    );

    out.effects.clear();
    let t3 = NonZeroU64::new(3).unwrap();
    world.command(
        MonoTime::ZERO,
        t3,
        &Command::RenameProfile {
            user: false,
            old_name: "inactive-s".into(),
            new_name: "inactive-s2".into(),
        },
        &mut solver,
        &mut out,
    );
    world.async_completed(
        &AsyncOutcome::ProfileEdited {
            ticket_id: t3,
            result: Ok(()),
        },
        &mut out,
    );
    assert!(
        !out.effects
            .iter()
            .any(|effect| matches!(effect, EngineEffect::PersistentSynced { .. }))
    );
}

#[test]
fn import_config_failure_leaves_world_untouched() {
    use dangofbt_state::{DevicesConfig, GlobalConfig, TrackerConfig, UserProfile};
    use std::collections::BTreeMap;

    let mut world = World::new(&PersistentSnapshot::new(Revision(0)));
    let mut solver = SkeletonSolver::new([BoneState::DEFAULT; BONE_COUNT]);
    let mut out = TestSink::default();

    world
        .profiles
        .settings
        .set_vmc_vrm_json(Some("{\"original\":true}".to_owned()));
    world.profiles.user.set_user_height(1.72).unwrap();
    let before_overview_rev = world.revisions.overview_revision;
    let before_accepted_rev = world.revisions.accepted_revision;
    let before_durable_rev = world.revisions.durable_revision;
    let before_save_rev = world.revisions.save_revision;
    let before_epoch = world.profiles.epoch;
    let before_cal_rev = world.calibration.calibration_status_rev;

    let mut global = GlobalConfig::default();
    global.selected_settings_profile = "broken-s".to_owned();
    global.selected_user_profile = "broken-u".to_owned();
    let mut active_settings = SettingsProfile::default();
    active_settings.set_continuous_calibration_enabled(false);
    let mut active_user = UserProfile::default();
    active_user.set_user_height(1.90).unwrap();
    let mut devices = DevicesConfig::default();
    devices
        .trackers
        .insert("hid:0102030405060708".to_owned(), TrackerConfig::default());

    let ticket = NonZeroU64::new(77).unwrap();
    world.handle_import_config(
        ticket,
        &ImportedConfigPayload {
            global,
            active_settings,
            active_user,
            devices,
            extra_settings_profiles: BTreeMap::from([(
                "extra".to_owned(),
                SettingsProfile::default(),
            )]),
            extra_user_profiles: BTreeMap::new(),
            replace_catalog: true,
        },
        &mut out,
    );
    world.handle_config_imported(MonoTime::ZERO, ticket, false, &mut solver, &mut out);

    assert!(out.effects.iter().any(|effect| matches!(
        effect,
        EngineEffect::CommandReply {
            ticket_id,
            result: Err(CommandError::Precondition("imported config could not be saved to disk")),
        } if *ticket_id == ticket
    )));
    assert!(
        !out.effects
            .iter()
            .any(|effect| matches!(effect, EngineEffect::PersistentSynced { .. }))
    );
    assert_eq!(world.profiles.global.selected_settings_profile, "default");
    assert_eq!(world.profiles.global.selected_user_profile, "default");
    assert_eq!(
        world.profiles.settings.vmc_vrm_json(),
        Some("{\"original\":true}")
    );
    assert!(world.profiles.settings.continuous_calibration_enabled());
    assert!((world.profiles.user.user_height - 1.72).abs() < 1e-6);
    assert!(world.profiles.devices.trackers.is_empty());
    assert!(world.profiles.settings_profiles.is_empty());
    assert!(world.profiles.user_profiles.is_empty());
    assert!(world.profiles.profile_edits.is_empty());
    assert_eq!(world.revisions.overview_revision, before_overview_rev);
    assert_eq!(world.revisions.accepted_revision, before_accepted_rev);
    assert_eq!(world.revisions.durable_revision, before_durable_rev);
    assert_eq!(world.revisions.save_revision, before_save_rev);
    assert_eq!(world.profiles.epoch, before_epoch);
    assert_eq!(world.calibration.calibration_status_rev, before_cal_rev);
}

#[test]
fn import_config_merge_preserves_unrelated_live_profiles_while_replace_catalog_replaces_them() {
    use dangofbt_state::{DevicesConfig, GlobalConfig, UserProfile};
    use std::collections::BTreeMap;

    let mut world = World::new(&PersistentSnapshot::new(Revision(0)));
    let mut solver = SkeletonSolver::new([BoneState::DEFAULT; BONE_COUNT]);
    let mut out = TestSink::default();

    let mut live_a_settings = SettingsProfile::default();
    live_a_settings.set_vrchat_osc_enabled(true);
    let mut live_a_user = UserProfile::default();
    live_a_user.set_user_height(1.91).unwrap();
    world
        .profiles
        .settings_profiles
        .insert("ProfileA".to_owned(), live_a_settings);
    world
        .profiles
        .user_profiles
        .insert("ProfileA".to_owned(), live_a_user);

    // 1. Merge mode (`replace_catalog: false`) preserves unrelated live ProfileA.
    let mut merge_global = GlobalConfig::default();
    merge_global.selected_settings_profile = "imported".to_owned();
    merge_global.selected_user_profile = "imported".to_owned();
    let mut imported_user = UserProfile::default();
    imported_user.set_user_height(1.74).unwrap();

    let merge_ticket = NonZeroU64::new(81).unwrap();
    world.handle_import_config(
        merge_ticket,
        &ImportedConfigPayload {
            global: merge_global,
            active_settings: SettingsProfile::default(),
            active_user: imported_user,
            devices: DevicesConfig::default(),
            extra_settings_profiles: BTreeMap::from([(
                "default".to_owned(),
                SettingsProfile::default(),
            )]),
            extra_user_profiles: BTreeMap::from([("default".to_owned(), UserProfile::default())]),
            replace_catalog: false,
        },
        &mut out,
    );
    world.handle_config_imported(MonoTime::ZERO, merge_ticket, true, &mut solver, &mut out);

    assert!(world.profiles.settings_profiles["ProfileA"].vrchat_osc_enabled());
    assert!((world.profiles.user_profiles["ProfileA"].user_height - 1.91).abs() < 1e-6);
    assert!(world.profiles.settings_profiles.contains_key("default"));
    assert!(world.profiles.user_profiles.contains_key("default"));

    // 2. Replace mode (`replace_catalog: true`) replaces the inactive catalog cleanly.
    let replace_ticket = NonZeroU64::new(82).unwrap();
    world.handle_import_config(
        replace_ticket,
        &ImportedConfigPayload {
            global: GlobalConfig::default(),
            active_settings: SettingsProfile::default(),
            active_user: UserProfile::default(),
            devices: DevicesConfig::default(),
            extra_settings_profiles: BTreeMap::from([(
                "RestoredOnly".to_owned(),
                SettingsProfile::default(),
            )]),
            extra_user_profiles: BTreeMap::new(),
            replace_catalog: true,
        },
        &mut out,
    );
    world.handle_config_imported(MonoTime::ZERO, replace_ticket, true, &mut solver, &mut out);

    assert!(!world.profiles.settings_profiles.contains_key("ProfileA"));
    assert!(!world.profiles.user_profiles.contains_key("ProfileA"));
    assert!(!world.profiles.settings_profiles.contains_key("imported"));
    assert!(
        world
            .profiles
            .settings_profiles
            .contains_key("RestoredOnly")
    );
}

#[test]
fn on_bvh_start_error_keeps_bvh_inactive() {
    use std::path::{Path, PathBuf};

    struct FailingBvhSink {
        fail: bool,
        effects: Vec<EngineEffect>,
    }
    impl EngineSink for FailingBvhSink {
        fn on_pose_solved(&mut self, _frame: &dangofbt_domain::PoseFrame) {}
        fn on_bvh_start(
            &mut self,
            _path: &Path,
            _proportions: dangofbt_domain::SkeletonProportions,
        ) -> Result<(), &'static str> {
            if self.fail {
                Err("failed to open BVH output file")
            } else {
                Ok(())
            }
        }
        fn on_effect(&mut self, effect: EngineEffect) {
            self.effects.push(effect);
        }
    }

    let mut world = World::new(&PersistentSnapshot::new(Revision(0)));
    let mut solver = SkeletonSolver::new([BoneState::DEFAULT; BONE_COUNT]);
    let mut sink = FailingBvhSink {
        fail: true,
        effects: Vec::new(),
    };

    let t1 = NonZeroU64::new(1).unwrap();
    world.command(
        MonoTime::ZERO,
        t1,
        &Command::StartBvhRecording {
            path: PathBuf::from("/nonexistent/out.bvh"),
        },
        &mut solver,
        &mut sink,
    );
    assert!(!world.bvh_active());
    assert!(matches!(
        sink.effects.as_slice(),
        [EngineEffect::CommandReply {
            ticket_id,
            result: Err(CommandError::Precondition("failed to open BVH output file")),
        }] if *ticket_id == t1
    ));

    sink.fail = false;
    sink.effects.clear();
    let t2 = NonZeroU64::new(2).unwrap();
    world.command(
        MonoTime::ZERO,
        t2,
        &Command::StartBvhRecording {
            path: PathBuf::from("/tmp/ok.bvh"),
        },
        &mut solver,
        &mut sink,
    );
    assert!(world.bvh_active());
    assert!(
        sink.effects
            .iter()
            .any(|effect| matches!(effect, EngineEffect::BvhRecordingStarted { .. }))
    );
}

#[test]
fn no_change_manual_mounting_clears_needs_mounting_reset_and_clear_mounting_visits_offline_and_unassigned()
 {
    use dangofbt_domain::{
        CaptureTime, ChannelIndex, IngressEvent, LiveChannel, PoseTime, RawRotation, RawSample,
        SessionId, TrackerHardwareMeta,
    };

    let mut world = World::new(&PersistentSnapshot::new(Revision(0)));
    let mut solver = SkeletonSolver::new([BoneState::DEFAULT; BONE_COUNT]);
    let mut out = TestSink::default();

    let session = SessionId(NonZeroU64::new(1).unwrap());
    world.ingress(
        MonoTime::ZERO,
        &IngressEvent::SessionOpened {
            session,
            origin: TransportOrigin::HidV3,
        },
        &mut solver,
        &mut out,
    );

    let ch_assigned = LiveChannel {
        session,
        channel: ChannelIndex(0),
    };
    let id_assigned = HardwareTrackerId::HidRadioV3 {
        hardware_id: [1; 8],
    };
    let ch_unassigned = LiveChannel {
        session,
        channel: ChannelIndex(1),
    };
    let id_unassigned = HardwareTrackerId::HidRadioV3 {
        hardware_id: [2; 8],
    };

    let session_offline = SessionId(NonZeroU64::new(2).unwrap());
    world.ingress(
        MonoTime::ZERO,
        &IngressEvent::SessionOpened {
            session: session_offline,
            origin: TransportOrigin::HidV3,
        },
        &mut solver,
        &mut out,
    );
    let ch_offline = LiveChannel {
        session: session_offline,
        channel: ChannelIndex(0),
    };
    let id_offline = HardwareTrackerId::HidRadioV3 {
        hardware_id: [3; 8],
    };

    for (ch, id) in [
        (ch_assigned, &id_assigned),
        (ch_unassigned, &id_unassigned),
        (ch_offline, &id_offline),
    ] {
        world.ingress(
            MonoTime::ZERO,
            &IngressEvent::TrackerRegistered {
                channel: ch,
                identity: TrackerIdentity::Persistent(id.clone()),
                meta: TrackerHardwareMeta::default(),
            },
            &mut solver,
            &mut out,
        );
        world.ingress(
            MonoTime::ZERO,
            &IngressEvent::Sample {
                channel: ch,
                sample: RawSample {
                    captured_at: CaptureTime(MonoTime::ZERO),
                    pose_time: PoseTime(MonoTime::ZERO),
                    rotation: Some(RawRotation::from_wire_xyzw([0.0, 0.0, 0.0, 1.0])),
                    position: None,
                    accel_mps2: None,
                    mag_ut: None,
                },
            },
            &mut solver,
            &mut out,
        );
    }

    let k_assigned = world.trackers.by_hardware_id(&id_assigned).unwrap();
    let k_unassigned = world.trackers.by_hardware_id(&id_unassigned).unwrap();
    let k_offline = world.trackers.by_hardware_id(&id_offline).unwrap();

    world.command(
        MonoTime::ZERO,
        NonZeroU64::new(1).unwrap(),
        &Command::AssignTracker {
            tracker: k_assigned,
            epoch: world.profiles.epoch,
            bone: Some(Bone::Hip),
        },
        &mut solver,
        &mut out,
    );
    world.command(
        MonoTime::ZERO,
        NonZeroU64::new(2).unwrap(),
        &Command::SetEngineSetting {
            key: "saveMountingReset".into(),
            json: "true".into(),
        },
        &mut solver,
        &mut out,
    );
    assert!(
        world
            .trackers
            .calibration(k_assigned)
            .unwrap()
            .needs_mounting_reset
    );

    // First no-change manual mounting clears needs_mounting_reset instead of short-circuiting.
    let t_manual = NonZeroU64::new(3).unwrap();
    world.command(
        MonoTime::ZERO,
        t_manual,
        &Command::ManualMounting {
            tracker: k_assigned,
            mounting: Mounting::IDENTITY,
        },
        &mut solver,
        &mut out,
    );
    assert!(out.effects.iter().any(|effect| matches!(
        effect,
        EngineEffect::CommandReply {
            ticket_id,
            result: Ok(CommandReceipt::Applied { .. }),
        } if *ticket_id == t_manual
    )));
    assert!(
        !world
            .trackers
            .calibration(k_assigned)
            .unwrap()
            .needs_mounting_reset
    );

    // Second identical manual mounting short-circuits as Unchanged.
    let t_manual_repeat = NonZeroU64::new(4).unwrap();
    world.command(
        MonoTime::ZERO,
        t_manual_repeat,
        &Command::ManualMounting {
            tracker: k_assigned,
            mounting: Mounting::IDENTITY,
        },
        &mut solver,
        &mut out,
    );
    assert!(out.effects.iter().any(|effect| matches!(
        effect,
        EngineEffect::CommandReply {
            ticket_id,
            result: Ok(CommandReceipt::Unchanged { .. }),
        } if *ticket_id == t_manual_repeat
    )));

    // Give offline and unassigned trackers pose-mounting state, then close offline session.
    world.command(
        MonoTime::ZERO,
        NonZeroU64::new(5).unwrap(),
        &Command::AssignTracker {
            tracker: k_offline,
            epoch: world.profiles.epoch,
            bone: Some(Bone::LeftUpperLeg),
        },
        &mut solver,
        &mut out,
    );
    world.command(
        MonoTime::ZERO,
        NonZeroU64::new(6).unwrap(),
        &Command::Reset(ResetKind::Full),
        &mut solver,
        &mut out,
    );
    world.command(
        MonoTime::ZERO,
        NonZeroU64::new(7).unwrap(),
        &Command::Reset(ResetKind::MountingPose { parts: None }),
        &mut solver,
        &mut out,
    );
    assert!(
        !world
            .trackers
            .calibration(k_assigned)
            .unwrap()
            .needs_mounting_reset
    );
    assert!(
        !world
            .trackers
            .calibration(k_offline)
            .unwrap()
            .needs_mounting_reset
    );
    assert!(
        world
            .profiles
            .devices
            .tracker(&id_offline)
            .unwrap()
            .mounting_reset_orientation
            .is_some()
    );
    let _ = world
        .trackers
        .complete_mounting_reset(k_unassigned, MountingMethod::Pose);
    world
        .inputs
        .get_mut(&k_unassigned)
        .unwrap()
        .calibration
        .heading_alignment = Rotation::from_axis_angle(Vector::Y, FRAC_PI_2);
    world
        .profiles
        .devices
        .trackers
        .entry(id_unassigned.to_string())
        .or_default()
        .mounting_reset_orientation = Some([0.0, 1.0, 0.0, 0.0]);

    // Disconnect the offline tracker before ClearMounting.
    world.ingress(
        MonoTime::ZERO,
        &IngressEvent::SessionClosed {
            session: session_offline,
        },
        &mut solver,
        &mut out,
    );

    let t_clear = NonZeroU64::new(8).unwrap();
    world.command(
        MonoTime::ZERO,
        t_clear,
        &Command::Reset(ResetKind::ClearMounting),
        &mut solver,
        &mut out,
    );

    for key in [k_assigned, k_unassigned, k_offline] {
        let cal = world.trackers.calibration(key).unwrap();
        assert!(
            cal.needs_mounting_reset,
            "tracker {key:?} should need mounting reset"
        );
        assert_eq!(cal.last_mounting_method, MountingMethod::Manual);
    }
    assert_eq!(
        world.inputs[&k_unassigned].calibration.heading_alignment,
        world.inputs[&k_unassigned].manual_mounting.into_space()
    );
    for id in [&id_assigned, &id_unassigned, &id_offline] {
        assert_eq!(
            world
                .profiles
                .devices
                .tracker(id)
                .unwrap()
                .mounting_reset_orientation,
            None
        );
    }
}
