use std::fs;
use std::num::NonZeroU64;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use dangofbt_domain::{
    ActiveStatus, Bone, Command, CommandReceipt, DongleHardwareMeta, DongleId, EphemeralOrigin,
    GlovePhase, HardwareTrackerId, JobId, ProfileEpoch, ResetKind, Revision, SkeletonProportions,
    TrackerHardwareMeta, TrackerIdentity, TrackerKey, TrackerStatus,
};
use dangofbt_host::{AutoBonePhase, AutoBoneStatusSnapshot, LogLevel, TelemetrySample};
use dangofbt_solver::{
    AutoBoneAvailability, AutoBoneFailure, AutoBoneRecordingSubPhase, BoneSupport,
};
use dangofbt_state::{
    ConfigStore, DongleSummary, ResetFeedbackEvent, ResetFeedbackKind, TrackerSummary,
};
use nsh_core::JsonValue;
use serde_json::json;

use crate::engine_bridge::{EngineBridge, OverviewDelta, OverviewRate, OverviewRevisions};
use crate::runtime_singleton::StartupFailure;

use super::DangoFbtEngineSession;
use dangofbt_native_core::i18n::{I18N_STORE, default_locale, supported_locale};
use dangofbt_native_core::ui_prefs::{default_update_channel, load_preferences};

use super::formatters::{autobone_status_json, step_mounting_json, tracker_metadata};
use super::media_storage::{MAX_VRM_LIBRARY_ENTRIES, is_valid_slot_sound_filename};
use super::ui_state::{UiState, decimate_imu_samples};
use super::wire::{WireIdentity, WireStatus, overview_json, parse_command, receipt_json};

#[test]
fn device_inventory_and_actions_preserve_routes_and_per_target_errors() {
    use dangofbt_host::{
        ChannelSupport, DeviceAction, DeviceActionError, DeviceActionOutcome,
        DeviceManagementSnapshot, ReceiverCapabilities, ReceiverManagementSnapshot,
        TrackerCapabilities, UntrackedDeviceSnapshot,
    };
    let snapshot = DeviceManagementSnapshot {
        receivers: vec![ReceiverManagementSnapshot {
            serial: "rx1".into(),
            dongle_id: None,
            paired_slot_count: None,
            last_paired: Vec::new(),
            online: true,
            firmware_version: None,
            capabilities: ReceiverCapabilities::slime_nrf_custom(
                ChannelSupport {
                    main_hid_out: true,
                    hid_console: true,
                    ..Default::default()
                },
                16,
            ),
            pairing: Default::default(),
            channel: Default::default(),
            rssi_scan: Default::default(),
        }],
        trackers: vec![],
        untracked_devices: vec![UntrackedDeviceSnapshot::WiredUsbTracker {
            identity: "imu".into(),
            port_id: "COM3".into(),
            port_gen: 4,
            capabilities: Box::new(TrackerCapabilities::slime_nrf_usb_direct("COM3", true)),
        }],
    };
    let value = super::device_json(&snapshot).unwrap();
    let receiver = &value["receivers"][0];
    assert_eq!(receiver["capabilities"]["family"], "slimeNrfCustom");
    assert_eq!(receiver["capabilities"]["channels"]["hidConsole"], true);
    assert_eq!(
        receiver["capabilities"]["pairing"],
        json!({"fullBinary":{"maxSlots":16}})
    );
    assert_eq!(
        receiver["channel"],
        json!({"currentChannel":null, "autoChannel":null, "onlineTrackers":0})
    );
    let usb = &value["untrackedDevices"][0]["wiredUsbTracker"];
    assert_eq!(usb["portGen"], 4);
    assert_eq!(
        usb["capabilities"]["calibrations"]["accel18pose"],
        "available"
    );
    assert_eq!(
        usb["capabilities"]["link"],
        json!({"directUsb":{"portId":"COM3"}})
    );
    assert_eq!(
        super::device_input::<DeviceManagementSnapshot>(value).unwrap(),
        snapshot
    );

    for input in [
        json!({"receiver":{"receiverSerial":"rx1","action":{"startPairing":{"targetCount":null}}}}),
        json!({"tracker":{
            "target":{"wireless":{"receiverSerial":"rx1","slot":2,"rfAddr":[1,2,3,4,5,6],"persistentId":"hid:010203040506"}},
            "action":{"setGyroSensitivity":{"xCdeg":-1,"yCdeg":2,"zCdeg":0}}
        }}),
    ] {
        let action: DeviceAction = super::device_input(input.clone()).unwrap();
        assert_eq!(super::device_json(action).unwrap(), input);
    }
    let results = json!([
        {"Ok":"dispatched"}, {"Err":{"busy":{"operation":"wirelessOta"}}},
        {"Ok":{"womTimeout":{"minutes":17}}}, {"Err":"targetChanged"}
    ]);
    let decoded: Vec<Result<DeviceActionOutcome, DeviceActionError>> =
        super::device_input(results.clone()).unwrap();
    assert_eq!(decoded[3], Err(DeviceActionError::TargetChanged));
    assert_eq!(super::device_json(decoded).unwrap(), results);
}

#[test]
fn calibration_wire_keeps_the_original_target_and_tracker_evidence() {
    use dangofbt_host::CalibrationSessionSnapshot;

    let mut value = json!({
        "sessionId": 4,
        "target": {"directSerial":{"portId":"COM3","portGen":2,"identity":"imu"}},
        "kind": {"gyroSensitivity":{"axis":"z","revolutions":3}},
        "stage": {"running":{"phase":9,"detail":0}},
        "observing": true,
        "evidence": {"writeReceipt":true,"trackerAccepted":true,"applied":false,
                     "storageWarning":false,"details":[]}
    });
    for kind in [value["kind"].clone(), json!("accel18Pose")] {
        value["kind"] = kind;
        let session: CalibrationSessionSnapshot = super::device_input(value.clone()).unwrap();
        assert!(session.evidence.tracker_accepted && !session.evidence.applied);
        assert_eq!(super::device_json(session).unwrap(), value);
    }
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
#[test]
fn usb_inventory_freezes_the_port_generation_until_disconnect() {
    use super::session_device_mgmt::usb::Inventory;
    use dangofbt_host::{
        DeviceManagementSnapshot,
        serial_console::{SerialDeviceKind, SerialPortInfo},
    };

    let mut inventory = Inventory::default();
    let mut inspect = |serial: Option<&str>| {
        let mut snapshot = DeviceManagementSnapshot::default();
        let ports = serial
            .into_iter()
            .map(|id| SerialPortInfo {
                id: "COM7".into(),
                label: "Tracker".into(),
                vid: Some(0x1209),
                pid: Some(0x7692),
                serial_number: Some(id.to_owned()),
                product: None,
                kind: SerialDeviceKind::SlimeNrfTracker,
                commands: vec![],
            })
            .collect();
        inventory.refresh(&mut snapshot, ports);
        let wire = super::device_json(snapshot).unwrap();
        wire["untrackedDevices"][0]["wiredUsbTracker"]["portGen"].as_u64()
    };
    let first = inspect(Some("imu1")).unwrap();
    assert_eq!(inspect(Some("imu1")), Some(first));
    assert_eq!(inspect(None), None);
    let next = inspect(Some("imu1")).unwrap();
    assert_ne!(next, first);
    assert_ne!(inspect(Some("imu2")), Some(next));
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
#[test]
fn usb_inventory_excludes_receiver_cdc_without_hiding_direct_trackers() {
    use super::session_device_mgmt::usb::Inventory;
    use dangofbt_host::{
        DeviceManagementSnapshot, ReceiverCapabilities, ReceiverManagementSnapshot,
        UntrackedDeviceSnapshot,
        serial_console::{SerialDeviceKind, SerialPortInfo},
    };

    let mut inventory = Inventory::default();
    let mut snapshot = DeviceManagementSnapshot::default();
    snapshot.receivers.push(ReceiverManagementSnapshot {
        serial: "Rx1".into(),
        dongle_id: None,
        paired_slot_count: None,
        last_paired: Vec::new(),
        online: true,
        firmware_version: None,
        capabilities: ReceiverCapabilities::slime_nrf_custom(Default::default(), 16),
        pairing: Default::default(),
        channel: Default::default(),
        rssi_scan: Default::default(),
    });
    let port = |id: &str, serial: &str, product: Option<&str>| SerialPortInfo {
        id: id.into(),
        label: id.into(),
        vid: Some(0x1209),
        pid: Some(0x7692),
        serial_number: Some(serial.into()),
        product: product.map(str::to_owned),
        kind: SerialDeviceKind::SlimeNrfTracker,
        commands: vec![],
    };
    inventory.refresh(
        &mut snapshot,
        vec![
            port("COM1", "rx1", None),
            port("COM2", "rx2", Some("Dawn Tracker nRF Receiver 2")),
            port("COM3", "imu", Some("SlimeNRF Tracker nRF52840 Dongle")),
            port("COM4", "imu2", None),
        ],
    );
    let wired: Vec<_> = snapshot
        .untracked_devices
        .iter()
        .map(|device| {
            let UntrackedDeviceSnapshot::WiredUsbTracker { port_id, .. } = device else {
                panic!("unexpected USB device")
            };
            port_id.as_ref()
        })
        .collect();
    assert_eq!(wired, ["COM3", "COM4"]);

    snapshot.untracked_devices.clear();
    snapshot.receivers[0].online = false;
    inventory.refresh(&mut snapshot, vec![port("COM1", "rx1", None)]);
    assert!(
        matches!(snapshot.untracked_devices.as_slice(), [UntrackedDeviceSnapshot::WiredUsbTracker { port_id, .. }] if &**port_id == "COM1")
    );
}

#[test]
fn discard_firmware_image_reports_a_detached_engine() {
    use std::task::{Context, Poll, Waker};
    let config = TestConfigDir::new();
    let session = nsh_core::element::Instance::new(config.session());
    let discard =
        DangoFbtEngineSession::device_mgmt_discard_firmware_image(session, "firmware-1".into());
    assert_eq!(
        std::pin::pin!(discard).poll(&mut Context::from_waker(Waker::noop())),
        Poll::Ready(Err("engine not attached".into()))
    );
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
#[test]
fn direct_tcal_busy_port_is_a_pre_dispatch_error() {
    use super::session_device_mgmt::usb::open_error;
    use dangofbt_host::{DeviceActionError, DeviceOperation};

    for reason in [
        "cannot open COM2: Access is denied. (os error 5)",
        "cannot open COM2: Sharing violation (os error 32)",
        "cannot open /dev/ttyACM0: Device or resource busy",
        "cannot open /dev/ttyACM0: Resource temporarily unavailable",
    ] {
        assert_eq!(
            open_error(reason.into()),
            DeviceActionError::Busy {
                operation: DeviceOperation::DeviceAction,
            }
        );
    }
    assert_eq!(
        open_error("serial port COM2 is not available".into()),
        DeviceActionError::NotConnected
    );
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
#[test]
fn thermal_dump_wire_contains_signed_samples_fit_bands_and_statistics() {
    use dangofbt_host::ThermalDumpAnalysisSnapshot;
    let text = include_str!(
        "../../../../crates/dangofbt-slimenrf-recording/src/thermal_dump/fixtures/signed_sparse.txt"
    );
    let value = super::device_json(ThermalDumpAnalysisSnapshot::parse_text(text).unwrap()).unwrap();
    assert_eq!(value["temperatureRangeC"], json!([-12.5, 9.5]));
    assert_eq!(value["slotIndices"], json!([3, 7, 14, 28, 51, 69]));
    assert_eq!(value["axes"].as_array().unwrap().len(), 3);
    let z = &value["axes"][2];
    assert_eq!(z["raw"][0], json!([-12.5, -0.02]));
    assert_eq!(z["mlsBand"][0].as_array().unwrap().len(), 3);
    assert!((z["statistics"]["linearSlope"].as_f64().unwrap() - 0.002).abs() < 1e-12);
    assert!(z["statistics"]["adjacentSlopeRange"].is_array());
    assert_eq!(
        serde_json::from_str::<JsonValue>(&value.to_string()).unwrap()["slotIndices"],
        value["slotIndices"]
    );
}

#[test]
fn app_update_blocker_tracks_a_unified_firmware_job_until_shutdown() {
    use dangofbt_domain::{ChannelIndex, IngressEvent, LiveChannel, TransportOrigin};
    use dangofbt_host::{FirmwareMethod, HostOptions, RunningServer, esp_ota::OTA_PORT};
    use std::net::{Ipv4Addr, UdpSocket};

    let directory = TestConfigDir::new();
    let server = RunningServer::start(HostOptions {
        config_dir: directory.0.clone(),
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
    let session = DangoFbtEngineSession::with_bridge(
        EngineBridge::new(engine.clone()),
        None,
        ConfigStore::new(&directory.0),
    );
    let peer = UdpSocket::bind((Ipv4Addr::LOCALHOST, OTA_PORT)).unwrap();
    peer.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
    let mac = "AA:BB:CC:DD:EE:FF";
    let ingress = server.mint_ingress(TransportOrigin::Udp);
    let key = ingress.open_session().unwrap();
    ingress
        .push_lifecycle(IngressEvent::TrackerRegistered {
            channel: LiveChannel {
                session: key,
                channel: ChannelIndex(0),
            },
            identity: TrackerIdentity::Persistent(HardwareTrackerId::Udp {
                device_mac_or_host: mac.into(),
                sensor_index: 0,
            }),
            meta: TrackerHardwareMeta {
                board_type: 1,
                ..Default::default()
            },
        })
        .unwrap();
    engine
        .core()
        .control()
        .record_udp_peer_handshake(mac, Ipv4Addr::LOCALHOST.into());
    let deadline = Instant::now() + Duration::from_secs(2);
    while engine.overview_snapshot().trackers.is_empty() {
        assert!(
            Instant::now() < deadline,
            "loopback tracker did not register"
        );
        std::thread::sleep(Duration::from_millis(5));
    }

    let hub = engine.unified_firmware();
    let candidate = hub
        .discover()
        .unwrap()
        .into_iter()
        .find(|c| c.method == FirmwareMethod::EspArduinoOta)
        .unwrap();
    let image = hub
        .stage_image(&candidate, "app.bin", vec![0xe9, 1, 0, 0, 0, 0, 0, 0])
        .unwrap();
    assert_eq!(
        session.app_update_activity_blockers()["firmwareFlashing"],
        false
    );
    let ids = hub
        .enqueue(
            engine.device_management().coordinator(),
            &[(&candidate, &image)],
        )
        .unwrap();
    let (_, sender) = peer.recv_from(&mut [0; 128]).unwrap();
    assert_eq!(hub.jobs()[0].id, ids[0]);
    assert!(session.device_mgmt_has_active_firmware_jobs());
    assert_eq!(
        session.app_update_activity_blockers()["firmwareFlashing"],
        true
    );
    peer.send_to(b"REJECT", sender).unwrap();
    server.shutdown().unwrap();
    assert!(!session.device_mgmt_has_active_firmware_jobs());
    assert_eq!(
        session.app_update_activity_blockers()["firmwareFlashing"],
        false
    );
}

#[test]
fn step_mounting_wire_preserves_pending_and_applied_body_parts() {
    use dangofbt_solver::{
        ResetLifecycle, StepIssue, StepMotion, StepMountingStatus, StepProgress,
    };

    let mut progress = StepProgress {
        motion: StepMotion::Bend,
        ..StepProgress::default()
    };
    progress.retry = 1;
    progress.prepare_seconds = 2;
    let preparing = step_mounting_json(
        ResetLifecycle::Running,
        StepMountingStatus::NeedMoreMovement,
        4,
        progress,
        &[None; dangofbt_domain::BONE_COUNT],
        false,
    );
    assert_eq!(preparing["algorithm"], "Enhanced");
    assert_eq!(preparing["retry"], 1);
    assert_eq!(preparing["prepareSeconds"], 2);
    progress.prepare_seconds = 0;
    progress.bones[Bone::UpperChest.index()] = Some(StepIssue::Applied);
    progress.bones[Bone::Hip.index()] = Some(StepIssue::Applied);
    progress.bones[Bone::LeftUpperLeg.index()] = Some(StepIssue::Applied);
    progress.bones[Bone::LeftLowerLeg.index()] = Some(StepIssue::Applied);
    progress.bones[Bone::LeftFoot.index()] = Some(StepIssue::Applied);
    progress.bones[Bone::RightUpperLeg.index()] = Some(StepIssue::Weak);
    progress.bones[Bone::RightLowerLeg.index()] = Some(StepIssue::Applied);
    progress.bones[Bone::RightFoot.index()] = Some(StepIssue::AppliedEstimate);
    let mut angles = [None; dangofbt_domain::BONE_COUNT];
    angles[Bone::LeftUpperLeg.index()] = Some(-71.25);
    angles[Bone::RightFoot.index()] = Some(175.0);
    let value = step_mounting_json(
        ResetLifecycle::Done,
        StepMountingStatus::Partial,
        4,
        progress,
        &angles,
        true,
    );
    assert_eq!(value["status"], "Partial");
    assert_eq!(value["attemptId"], 4);
    assert_eq!(value["needsFullReset"], true);
    assert_eq!(value["motion"], "Bend");
    assert_eq!(
        value["bones"],
        json!([
            {"bone": "UpperChest", "issue": "Applied", "mountingYawDeg": null},
            {"bone": "Hip", "issue": "Applied", "mountingYawDeg": null},
            {"bone": "LeftUpperLeg", "issue": "Applied", "mountingYawDeg": -71.25},
            {"bone": "RightUpperLeg", "issue": "Weak", "mountingYawDeg": null},
            {"bone": "LeftLowerLeg", "issue": "Applied", "mountingYawDeg": null},
            {"bone": "RightLowerLeg", "issue": "Applied", "mountingYawDeg": null},
            {"bone": "LeftFoot", "issue": "Applied", "mountingYawDeg": null},
            {"bone": "RightFoot", "issue": "AppliedEstimate", "mountingYawDeg": 175.0},
        ])
    );
    assert_eq!(
        step_mounting_json(
            ResetLifecycle::Failed,
            StepMountingStatus::ErrorHeadTracking,
            5,
            StepProgress::default(),
            &[None; dangofbt_domain::BONE_COUNT],
            false,
        )["status"],
        "ErrorHeadTracking"
    );
}

#[test]
fn device_metadata_distinguishes_imu_models_and_adc_resistance() {
    for (imu_type, name) in [
        (13, "LSM6DSV"),
        (18, "ADC_RESISTANCE"),
        (19, "ICM-56686"),
        (20, "ISM330BX"),
    ] {
        let hardware = TrackerHardwareMeta {
            imu_type,
            ..Default::default()
        };
        let metadata = tracker_metadata(None, Some(&hardware), None, None);
        assert_eq!(metadata["imu"], name);
    }
}

#[test]
fn device_metadata_keeps_bootloader_and_application_versions_separate() {
    let hardware = TrackerHardwareMeta {
        firmware: "1.2.3".into(),
        bootloader_version: Some([0, 11, 0]),
        ..Default::default()
    };
    let metadata = tracker_metadata(None, Some(&hardware), None, None);
    assert_eq!(metadata["firmwareVersion"], "1.2.3");
    assert_eq!(metadata["bootloaderVersion"], "0.11.0");
}

#[test]
fn device_metadata_distinguishes_unknown_codes_from_unreported_fields() {
    let hardware = TrackerHardwareMeta {
        board_type: 80,
        imu_type: 81,
        ..Default::default()
    };
    let metadata = tracker_metadata(None, Some(&hardware), None, None);
    assert_eq!(metadata["board"], "Board #80");
    assert_eq!(metadata["imu"], "IMU #81");
    assert_eq!(metadata["hasMag"], false);
    for missing in [
        "mcu",
        "firmwareVersion",
        "bootloaderVersion",
        "protocolVersion",
        "pairingId",
        "customName",
        "allowMag",
        "manufacturer",
        "model",
        "ipAddress",
        "macAddress",
    ] {
        assert!(metadata[missing].is_null(), "expected {missing} to be null");
    }
    assert!(
        tracker_metadata(None, Some(&TrackerHardwareMeta::default()), None, None)["board"]
            .is_null()
    );
}

#[test]
fn overview_json_round_trip() {
    let row = TrackerSummary {
        key: TrackerKey {
            slot: 3,
            generation: NonZeroU64::MIN,
        },
        row_revision: Revision(6),
        identity: TrackerIdentity::Persistent(HardwareTrackerId::HidRadioV3 {
            hardware_id: [0, 1, 2, 3, 4, 5, 6, 255],
        }),
        dongle_id: Some(DongleId("rx-1".into())),
        hardware: None,
        assigned_bone: Some(Bone::LeftUpperLeg),
        status: TrackerStatus::Active(ActiveStatus::TimedOut),
        tps: 61,
        battery_pct: Some(0.75),
        battery_volts: Some(3.75),
        battery_runtime_us: Some(91_560_000_000),
        temp_c: None,
        rssi_dbm: Some(-44),
        ping_ms: Some(8),
        rotation_deg: Some([1.0, -2.5, 3.25]),
        raw_rotation_deg: Some([1.5, -2.0, 3.0]),
        rotation_xyzw: Some([0.0, 0.0, 0.0, 1.0]),
        accel_mps2: Some([0.25, 1.0, -4.0]),
        position_m: Some([0.5, 1.25, -0.75]),
        mag_ut: Some([12.0, -4.5, 30.0]),
        packet_loss_pct: Some(0.125),
        packets_received: Some(60),
        packets_lost: Some(1),
        total_packets_received: Some(600),
        total_packets_lost: Some(4),
        continuous_calibration_yaw_deg: Some(6.25),
        continuous_calibration_sigma_deg: Some(1.75),
        mounting: Some(dangofbt_state::MountingProjection {
            position: None,
            yaw_deg: Some(-73.5),
            yaw_offset_deg: 176.5,
            sensor_to_bone: None,
        }),
        mounting_orientation: None,
        mounting_reset_orientation: None,
        last_mounting_method: Default::default(),
        bone_offset: None,
        mounting_fixed: true,
        mounting_mismatch_deg: Some(11.5),
        accel_calibration_anomaly_mps2: Some(1.75),
        continuous_calibration_locked: true,
        warmup_state: dangofbt_state::TrackerWarmupState::Unknown,
        firmware_state: dangofbt_state::TrackerFirmwareState::default(),
        drift_rate_deg_per_min: Some(-1.25),
        drift_stability_deg_per_min: Some(0.25),
        fallback_active: true,
    };
    let dongles = [DongleSummary {
        id: DongleId("rx-1".into()),
        hardware: Default::default(),
        connected: true,
        paired_count: 4,
    }];
    let delta = OverviewDelta {
        initial: false,
        revisions: Some(OverviewRevisions {
            accepted: Revision(6),
            applied: Revision(5),
            durable: Revision(4),
        }),
        profile_epoch: Some(ProfileEpoch(2)),
        active_settings_profile: Some("tracking"),
        active_user_profile: Some("sam"),
        tracking_paused: Some(true),
        continuous_calibration_bypassed: Some(false),
        updated_trackers: vec![&row],
        removed_trackers: vec![TrackerKey {
            slot: 8,
            generation: NonZeroU64::new(2).unwrap(),
        }],
        dongles: Some(&dongles),
        checklist_bits: Some(32),
        checklist_checking: None,
        last_reset: Some(ResetFeedbackEvent {
            seq: 4,
            kind: ResetFeedbackKind::Yaw,
        }),
    };
    let json = overview_json(&delta);
    let round_trip: JsonValue = serde_json::from_str(&json.to_string()).unwrap();
    let expected_tracker = json!({
        "key": { "slot": 3, "generation": 1 },
        "rowRevision": 6,
        "identity": { "kind": "Persistent", "hardwareId": {
            "kind": "HidRadioV3", "hardwareId": [0, 1, 2, 3, 4, 5, 6, 255],
        } },
        "dongleId": "rx-1",
        "assignedBone": "LeftUpperLeg",
        "status": { "kind": "Active", "status": "TimedOut" },
        "tps": 61, "batteryPct": 0.75, "batteryVolts": 3.75, "batteryRuntimeUs": 91_560_000_000_i64, "tempC": null,
        "rssiDbm": -44, "pingMs": 8, "continuousCalibrationYawDeg": 6.25, "continuousCalibrationSigmaDeg": 1.75, "mountingMismatchDeg": 11.5, "accelCalibrationAnomalyMps2": 1.75,
        "mountingYawDeg": -73.5,
        "mountingYawOffsetDeg": 176.5,
        "mountingFixed": true,
        "rotationDeg": [1.0, -2.5, 3.25], "rawRotationDeg": [1.5, -2.0, 3.0],
        "rotationXyzw": [0.0, 0.0, 0.0, 1.0],
        "accelMps2": [0.25, 1.0, -4.0], "positionM": [0.5, 1.25, -0.75],
        "magUt": [12.0, -4.5, 30.0],
        "packetLossPct": 0.125, "packetsReceived": 60, "packetsLost": 1,
        "totalPacketsReceived": 600, "totalPacketsLost": 4,
        "continuousCalibrationLocked": true,
        "warmupState": { "kind": "Unknown" },
        "driftRateDegPerMin": -1.25,
        "driftStabilityDegPerMin": 0.25,
        "fallbackActive": true,
    });
    assert_eq!(
        round_trip,
        json!({
            "initial": false,
            "revisions": { "accepted": 6, "applied": 5, "durable": 4 },
            "profileEpoch": 2,
            "activeSettingsProfile": "tracking",
            "activeUserProfile": "sam",
            "trackingPaused": true,
            "continuousCalibrationBypassed": false,
            "updatedTrackers": [expected_tracker],
            "removedTrackers": [{ "slot": 8, "generation": 2 }],
            "dongles": [{ "id": "rx-1", "connected": true, "pairedCount": 4 }],
            "checklistBits": 32,
            "lastReset": { "seq": 4, "kind": "yaw" },
        })
    );
}

#[test]
fn tracker_identity_json_round_trip() {
    for (id, expected) in [
        (
            HardwareTrackerId::Udp {
                device_mac_or_host: "room.local".into(),
                sensor_index: 9,
            },
            json!({ "kind": "Udp", "deviceMacOrHost": "room.local", "sensorIndex": 9 }),
        ),
        (
            HardwareTrackerId::HidRadio {
                wireless_addr: [1, 2, 3, 4, 5, 6],
            },
            json!({ "kind": "HidRadio", "wirelessAddr": [1, 2, 3, 4, 5, 6] }),
        ),
        (
            HardwareTrackerId::HidRadioV3 {
                hardware_id: [1, 2, 3, 4, 5, 6, 7, 8],
            },
            json!({ "kind": "HidRadioV3", "hardwareId": [1, 2, 3, 4, 5, 6, 7, 8] }),
        ),
        (
            HardwareTrackerId::Driver {
                hardware_id: "driver/name".into(),
            },
            json!({ "kind": "Driver", "hardwareId": "driver/name" }),
        ),
    ] {
        let identity = TrackerIdentity::Persistent(id);
        let encoded = serde_json::to_string(&WireIdentity::from(&identity)).unwrap();
        assert_eq!(
            serde_json::from_str::<JsonValue>(&encoded).unwrap(),
            json!({ "kind": "Persistent", "hardwareId": expected }),
        );
    }
    for (origin, expected) in [
        (EphemeralOrigin::VrChatOsc, "VrChatOsc"),
        (EphemeralOrigin::Vmc, "Vmc"),
        (EphemeralOrigin::SessionOnlyHardware, "SessionOnlyHardware"),
    ] {
        let identity = TrackerIdentity::Ephemeral {
            origin,
            name: "head".into(),
        };
        let encoded = serde_json::to_string(&WireIdentity::from(&identity)).unwrap();
        assert_eq!(
            serde_json::from_str::<JsonValue>(&encoded).unwrap(),
            json!({ "kind": "Ephemeral", "origin": expected, "name": "head" }),
        );
    }
}

#[test]
fn parses_all_engine_commands() {
    let parse = |command| parse_command(command).unwrap();
    for (action, expected) in [
        ("open", GlovePhase::Open),
        ("fist", GlovePhase::Fist),
        ("clear", GlovePhase::Clear),
    ] {
        let command = parse(json!({"kind":"CalibrateGlove", "phase":action, "epoch":7}));
        assert!(
            matches!(command, Command::CalibrateGlove { phase, epoch: ProfileEpoch(7) } if phase == expected)
        );
    }
    for (wire, expected) in [
        (json!({ "kind": "Full" }), ResetKind::Full),
        (json!({ "kind": "Yaw" }), ResetKind::Yaw),
        (json!({ "kind": "MountingStep" }), ResetKind::MountingStep),
        (json!({ "kind": "ClearMounting" }), ResetKind::ClearMounting),
        (
            json!({ "kind": "MountingPose" }),
            ResetKind::MountingPose { parts: None },
        ),
        (
            json!({ "kind": "MountingPose", "parts": null }),
            ResetKind::MountingPose { parts: None },
        ),
        (
            json!({ "kind": "MountingPose", "parts": ["LeftFoot", "RightThumbDistal"] }),
            ResetKind::MountingPose {
                parts: Some(Box::new([Bone::LeftFoot, Bone::RightThumbDistal])),
            },
        ),
    ] {
        assert!(
            matches!(parse(json!({ "kind": "Reset", "reset": wire })), Command::Reset(reset) if reset == expected)
        );
    }
    for (wire, expected) in [
        (json!("LeftHand"), Some(Bone::LeftHand)),
        (JsonValue::Null, None),
    ] {
        let assign = parse(json!({
            "kind": "AssignTracker", "tracker": { "slot": 3, "generation": 8 }, "epoch": 10, "bone": wire,
        }));
        assert!(
            matches!(assign, Command::AssignTracker { tracker, epoch: ProfileEpoch(10), bone }
            if tracker.slot == 3 && tracker.generation.get() == 8 && bone == expected)
        );
    }
    assert!(matches!(
        parse(json!({"kind":"SetStepSwap", "attemptId":7, "enabled":false})),
        Command::SetStepSwap {
            attempt_id: 7,
            enabled: false
        }
    ));
    assert!(matches!(
        parse(json!({"kind":"UndoStepSwap", "attemptId":8})),
        Command::UndoStepSwap { attempt_id: 8 }
    ));
    let swap = parse(json!({
        "kind": "SwapTrackerAssignments", "epoch": 10,
        "tracker": { "slot": 3, "generation": 8 }, "bone": "Hip",
        "other": { "slot": 5, "generation": 2 }, "otherBone": "LeftHand",
    }));
    assert!(matches!(
        swap,
        Command::SwapTrackerAssignments {
            tracker, bone: Bone::Hip, other, other_bone: Bone::LeftHand, epoch: ProfileEpoch(10),
        } if tracker.slot == 3 && tracker.generation.get() == 8
            && other.slot == 5 && other.generation.get() == 2
    ));
    let mounting = parse(json!({
        "kind":"SetManualMounting", "tracker":{"slot":4,"generation":2},
        "epoch":9, "fixed":true, "rotationXyzw":[0.0,1.0,0.0,0.0],
    }));
    assert!(
        matches!(mounting, Command::ManualMountingAtEpoch { tracker, epoch: ProfileEpoch(9), fixed: true, mounting }
        if tracker.slot == 4 && tracker.generation.get() == 2 && mounting.xyzw() == [0.0, 1.0, 0.0, 0.0])
    );
    assert!(matches!(
        parse(json!({ "kind": "SetPauseTracking", "paused": true })),
        Command::SetPauseTracking(true)
    ));
    assert!(
        matches!(parse(json!({ "kind": "SwitchSettingsProfile", "profile": "tracking" })), Command::SwitchSettingsProfile(profile) if &*profile == "tracking")
    );
    assert!(
        matches!(parse(json!({ "kind": "SwitchUserProfile", "profile": "sam" })), Command::SwitchUserProfile(profile) if &*profile == "sam")
    );
    assert!(
        matches!(parse(json!({ "kind": "StartBvhRecording", "path": "capture.bvh" })), Command::StartBvhRecording { path } if path == std::path::Path::new("capture.bvh"))
    );
    assert!(matches!(
        parse(json!({ "kind": "StopBvhRecording" })),
        Command::StopBvhRecording
    ));
    assert!(matches!(
        parse(json!({ "kind": "StartHeightCalibration" })),
        Command::StartEyeMeasurement
    ));
    assert!(matches!(
        parse(json!({ "kind": "RecenterMocap" })),
        Command::RecenterMocap
    ));
}

#[test]
fn serializes_tracker_statuses_and_initial_ui_state() {
    for (status, expected) in [
        (
            TrackerStatus::Active(ActiveStatus::Ok),
            json!({ "kind": "Active", "status": "Ok" }),
        ),
        (
            TrackerStatus::Active(ActiveStatus::Sleeping),
            json!({ "kind": "Active", "status": "Sleeping" }),
        ),
        (
            TrackerStatus::Active(ActiveStatus::TimedOut),
            json!({ "kind": "Active", "status": "TimedOut" }),
        ),
        (TrackerStatus::Occluded, json!({ "kind": "Occluded" })),
        (
            TrackerStatus::Disconnected,
            json!({ "kind": "Disconnected" }),
        ),
        (TrackerStatus::Busy, json!({ "kind": "Busy" })),
        (TrackerStatus::Error, json!({ "kind": "Error" })),
    ] {
        assert_eq!(
            serde_json::to_value(WireStatus::from(status)).unwrap(),
            expected
        );
    }
    let state = UiState::from_preferences(&load_preferences(&ConfigStore::new(
        TestConfigDir::new().0.as_path(),
    )));
    assert!(I18N_STORE.0.contains(&state.locale));
    assert_eq!(
        state.json(),
        json!({
            "bvhRecording": false,
            "steamvrRunning": false,
            "steamvrExitSeq": 0,
            "nativeHandMissing": 0,
            "stepAttemptId": 0,
            "linuxUdevRulesMissing": state.linux_udev_rules_missing,
            "themeId": "dango-dark",
            "locale": state.locale,
            "fastMode": true,
        })
    );
}

pub(super) struct TestConfigDir(pub(super) PathBuf);

impl TestConfigDir {
    pub(super) fn new() -> Self {
        use std::sync::atomic::{AtomicU64, Ordering};
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let unique = NEXT.fetch_add(1, Ordering::Relaxed);
        let path =
            std::env::temp_dir().join(format!("dangofbt-native-{}-{unique}", std::process::id()));
        fs::create_dir(&path).unwrap();
        Self(path)
    }

    fn session(&self) -> DangoFbtEngineSession {
        DangoFbtEngineSession::with_bridge(
            EngineBridge::detached(),
            Some(StartupFailure {
                stage: "test".to_owned(),
                endpoint: String::new(),
                addr_in_use: false,
                message: "no host".to_owned(),
            }),
            ConfigStore::new(self.0.as_path()),
        )
    }
}

impl Drop for TestConfigDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn proportions_export_writes_the_selected_path_without_touching_the_config_copy() {
    let config = TestConfigDir::new();
    let destination = TestConfigDir::new();
    let session = config.session();
    let selected = destination.0.join("chosen-proportions.json");
    let config_copy = config.0.join("body-proportions.json");
    fs::write(&config_copy, "keep this config copy").unwrap();
    let raw =
        r#"{"eyeHeightMetres":1.7,"bones":{"NECK":0.12,"LOWER_LEG":0.4,"FOOT_DISTANCE":0.08}}"#;

    let saved = session
        .export_proportions(
            raw.to_owned(),
            selected.display().to_string(),
            "current".to_owned(),
        )
        .unwrap();
    assert_eq!(saved, selected.display().to_string());
    let exported: JsonValue =
        serde_json::from_str(&fs::read_to_string(&selected).unwrap()).unwrap();
    assert_eq!(exported["version"], 2);
    assert_eq!(exported["bones"]["NECK"], json!(0.12));
    assert_eq!(exported["bones"]["LOWER_LEG"], json!(0.4));
    assert_eq!(exported["bones"]["FOOT_DISTANCE"], json!(0.08));
    assert_eq!(
        fs::read_to_string(config_copy).unwrap(),
        "keep this config copy"
    );

    session
        .export_proportions(raw.to_owned(), saved, "v21".to_owned())
        .unwrap();
    let converted =
        dangofbt_state::parse_body_proportions(&fs::read_to_string(selected).unwrap(), 1.7)
            .unwrap();
    assert!((converted.bones["NECK"] - 0.12).abs() < 1e-6);
    assert!((converted.bones["LOWER_LEG"] + converted.bones["FOOT_DISTANCE"] - 0.48).abs() < 1e-6);
}

#[test]
fn proportions_export_reports_validation_and_write_errors_without_overwriting() {
    let directory = TestConfigDir::new();
    let session = directory.session();
    let selected = directory.0.join("chosen-proportions.json");
    let path = selected.display().to_string();
    fs::write(&selected, "keep these proportions").unwrap();
    for (raw, format) in [
        ("not json", "current"),
        (r#"{"bones":{"NECK":-1}}"#, "current"),
        (r#"{"bones":{"NECK":0.12}}"#, "unknown"),
    ] {
        assert!(
            session
                .export_proportions(raw.to_owned(), path.clone(), format.to_owned())
                .is_err()
        );
        assert_eq!(
            fs::read_to_string(&selected).unwrap(),
            "keep these proportions"
        );
    }
    let error = session
        .export_proportions(
            r#"{"bones":{"NECK":0.12}}"#.to_owned(),
            directory.0.display().to_string(),
            "current".to_owned(),
        )
        .unwrap_err();
    assert!(error.contains("could not write"), "{error}");
    assert!(
        error.contains(&directory.0.display().to_string()),
        "{error}"
    );
    assert_eq!(
        fs::read_to_string(selected).unwrap(),
        "keep these proportions"
    );
}

#[test]
fn active_engine_settings_profiles_and_devices_round_trip() {
    use dangofbt_host::{HostOptions, RunningServer};
    let directory = TestConfigDir::new();
    let server = RunningServer::start(HostOptions {
        config_dir: directory.0.clone(),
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
    .unwrap();
    let ingress = server.mint_ingress(dangofbt_domain::TransportOrigin::HidV3);
    let session_id = ingress.open_session().unwrap();
    ingress
        .push_lifecycle(dangofbt_domain::IngressEvent::DongleAttached {
            session: session_id,
            dongle: dangofbt_domain::DongleId("rx1".into()),
            meta: DongleHardwareMeta {
                firmware: "1.0.0".into(),
                firmware_date_unix: Some(951_782_400),
                protocol_version: Some(3),
                board_type: Some(24),
                hardware_revision: Some("rev-b".into()),
                model: Some("Fox".into()),
                manufacturer: Some("SlimeVR".into()),
            },
        })
        .unwrap();
    let report_magnetometer = |mag_enabled| {
        ingress
            .push_lifecycle(dangofbt_domain::IngressEvent::TrackerRegistered {
                channel: dangofbt_domain::LiveChannel {
                    session: session_id,
                    channel: dangofbt_domain::ChannelIndex(0),
                },
                identity: dangofbt_domain::TrackerIdentity::Persistent(
                    dangofbt_domain::HardwareTrackerId::HidRadioV3 {
                        hardware_id: [0, 1, 2, 3, 4, 5, 6, 7],
                    },
                ),
                meta: dangofbt_domain::TrackerHardwareMeta {
                    imu_type: 16,
                    board_type: 24,
                    mcu_type: 9,
                    firmware: "1.0.0".into(),
                    firmware_date: Some("2026-11-27".into()),
                    bootloader_version: None,
                    protocol_version: Some(3),
                    pairing_id: Some(0),
                    custom_board: None,
                    manufacturer: Some("SlimeNRF".into()),
                    model: Some("SlimeNRF Tracker".into()),
                    intended_role: None,
                    intended_bone_offset: None,
                    reliable_reference: false,
                    has_mag: true,
                    mag_enabled,
                },
            })
            .unwrap();
    };
    report_magnetometer(false);
    let mut session = DangoFbtEngineSession::with_bridge(
        EngineBridge::new(server.handle()),
        None,
        ConfigStore::new(&directory.0),
    );
    let deadline = Instant::now() + Duration::from_secs(1);
    loop {
        let metadata = session.get_device_metadata();
        if metadata["trackers"]["hid:0001020304050607"]["imu"] == "ICM45686" {
            assert_eq!(
                metadata["trackers"]["hid:0001020304050607"]["pairingId"],
                json!(0)
            );
            assert_eq!(metadata["dongles"]["rx1"]["firmwareVersion"], "1.0.0");
            break;
        }
        assert!(
            Instant::now() < deadline,
            "unsaved hardware not published: {metadata}"
        );
        std::thread::sleep(Duration::from_millis(2));
    }
    assert_eq!(
        session.get_engine_settings()["profiles"],
        json!({ "user":["default"], "settings":["default"] })
    );
    let update = session
        .set_engine_setting("smoothingStrength".into(), json!(0.75))
        .unwrap();
    assert_eq!(update["values"]["smoothingStrength"], json!(0.75));
    assert!(
        session
            .set_engine_setting("floorClip".into(), json!("yes"))
            .is_err()
    );
    for kind in ["settings", "user"] {
        let created = session
            .create_profile(kind.into(), "studio".into())
            .unwrap();
        assert_eq!(created["profiles"][kind], json!(["default", "studio"]));
        assert!(
            session
                .create_profile(kind.into(), "studio".into())
                .is_err()
        );
        assert!(
            session
                .delete_profile(kind.into(), "default".into())
                .is_err()
        );
        let deleted = session
            .delete_profile(kind.into(), "studio".into())
            .unwrap();
        assert_eq!(deleted["profiles"][kind], json!(["default"]));
    }
    assert_eq!(
        session.set_checklist_muted(7, true).unwrap()["mutedChecklist"],
        json!([7])
    );
    assert_eq!(
        session.set_checklist_muted(7, false).unwrap()["mutedChecklist"],
        json!([])
    );
    session.set_checklist_muted(15, true).unwrap();
    assert!(session.set_checklist_muted(0, true).is_err());
    session.allow_wifi_discovery(None, 5).unwrap();
    assert!(
        session
            .rename_tracker("missing".into(), Some("Bad".into()))
            .is_err()
    );
    session
        .rename_tracker("hid:0001020304050607".into(), Some("Foot".into()))
        .unwrap();
    session
        .rename_tracker("hid:0001020304050607".into(), None)
        .unwrap();
    assert_eq!(
        session.get_device_metadata()["trackers"]["hid:0001020304050607"]["customName"],
        JsonValue::Null
    );
    session
        .rename_tracker("hid:0001020304050607".into(), Some(" Foot ".into()))
        .unwrap();
    session
        .rename_dongle("rx1".into(), Some("Desk".into()))
        .unwrap();
    session
        .set_tracker_magnetometer("hid:0001020304050607".into(), false)
        .unwrap();

    let drv_ingress = server.mint_ingress(dangofbt_domain::TransportOrigin::Driver);
    let drv_session = drv_ingress.open_session().unwrap();
    drv_ingress
        .push_lifecycle(dangofbt_domain::IngressEvent::TrackerRegistered {
            channel: dangofbt_domain::LiveChannel {
                session: drv_session,
                channel: dangofbt_domain::ChannelIndex(0),
            },
            identity: dangofbt_domain::TrackerIdentity::Persistent(
                dangofbt_domain::HardwareTrackerId::Driver {
                    hardware_id: "hmd-1".into(),
                },
            ),
            meta: dangofbt_domain::TrackerHardwareMeta {
                intended_role: Some(dangofbt_domain::Bone::Head),
                intended_bone_offset: Some([0.0, 0.0, 0.1]),
                reliable_reference: true,
                ..Default::default()
            },
        })
        .unwrap();
    let hmd_row = loop {
        if let Some(row) = server
            .handle()
            .overview_snapshot()
            .trackers
            .iter()
            .find(|r| r.assigned_bone == Some(dangofbt_domain::Bone::Head))
            .cloned()
        {
            break row;
        }
        std::thread::sleep(Duration::from_millis(5));
    };
    let epoch = server.handle().overview_snapshot().profile_epoch.0 as u32;
    assert_eq!(
        session.get_device_metadata()["trackers"]["driver:hmd-1"]["boneOffsets"]["Head"],
        json!({ "x": 0.0_f32, "y": 0.0_f32, "z": 0.1_f32 })
    );
    session
        .set_tracker_bone_offset(
            hmd_row.key.slot,
            hmd_row.key.generation.get() as u32,
            epoch,
            "Head".into(),
            0.01,
            -0.02,
            0.12,
        )
        .unwrap();

    let metadata = session.get_device_metadata();
    assert_eq!(metadata["dongles"]["rx1"]["customName"], "Desk");
    assert_eq!(metadata["dongles"]["rx1"]["firmwareVersion"], "1.0.0");
    assert_eq!(metadata["dongles"]["rx1"]["firmwareDate"], "2000-02-29");
    assert_eq!(metadata["dongles"]["rx1"]["model"], "Fox");
    assert_eq!(metadata["dongles"]["rx1"]["manufacturer"], "SlimeVR");
    let tracker = &metadata["trackers"]["hid:0001020304050607"];
    assert_eq!(tracker["customName"], "Foot");
    assert_eq!(tracker["board"], "GENERIC_NRF");
    assert_eq!(tracker["imu"], "ICM45686");
    assert_eq!(tracker["mcu"], "NRF52");
    assert!(tracker["ipAddress"].is_null());
    assert!(tracker["macAddress"].is_null());
    assert_eq!(tracker["firmwareVersion"], "1.0.0");
    assert_eq!(tracker["firmwareDate"], "2026-11-27");
    assert_eq!(tracker["protocolVersion"], 3);
    assert_eq!(tracker["allowMag"], false);
    assert_eq!(tracker["magEnabled"], false);
    for enabled in [true, false] {
        report_magnetometer(enabled);
        let deadline = Instant::now() + Duration::from_secs(1);
        loop {
            let metadata = session.get_device_metadata();
            let tracker = &metadata["trackers"]["hid:0001020304050607"];
            if tracker["magEnabled"] == enabled {
                assert_eq!(tracker["allowMag"], false);
                assert_eq!(tracker["hasMag"], true);
                break;
            }
            assert!(
                Instant::now() < deadline,
                "magnetometer report not published"
            );
            std::thread::sleep(Duration::from_millis(2));
        }
    }
    assert!(
        (metadata["trackers"]["driver:hmd-1"]["boneOffsets"]["Head"]["z"]
            .as_f64()
            .unwrap()
            - 0.12)
            .abs()
            < 1e-6
    );
    server.shutdown().unwrap();
    let restored = directory.session();
    let saved = restored.get_device_metadata();
    assert_eq!(saved["dongles"]["rx1"]["customName"], "Desk");
    assert_eq!(
        saved["trackers"]["hid:0001020304050607"]["customName"],
        "Foot"
    );
    assert_eq!(saved["trackers"]["hid:0001020304050607"]["allowMag"], false);
    assert!(
        (saved["trackers"]["driver:hmd-1"]["boneOffsets"]["Head"]["z"]
            .as_f64()
            .unwrap()
            - 0.12)
            .abs()
            < 1e-6
    );
    assert!(saved["trackers"]["hid:0001020304050607"]["board"].is_null());
    assert!(restored.allow_wifi_discovery(None, 5).is_err());
    assert_eq!(
        restored.get_engine_settings()["mutedChecklist"],
        json!([15])
    );
    assert_eq!(
        restored.get_engine_settings()["values"]["smoothingStrength"],
        json!(0.75)
    );
}

#[test]
fn exports_round_trip_routing_keybinds_vrm_proportions_logs_and_ota() {
    use dangofbt_host::{HostOptions, RunningServer};
    let directory = TestConfigDir::new();
    let server = RunningServer::start(HostOptions {
        config_dir: directory.0.clone(),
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
    .unwrap();
    let mut session = DangoFbtEngineSession::with_bridge(
        EngineBridge::new(server.handle()),
        None,
        ConfigStore::new(&directory.0),
    );

    let initial = session.get_engine_settings();
    assert!(initial["shortcuts"].is_array());
    assert!(initial["routing"]["Hip"]["vmc"] == "required");
    assert_eq!(initial["vmcAvatar"], JsonValue::Null);

    // Keybind update
    let updated = session
        .set_keybind(
            "YAW_RESET".into(),
            vec!["CTRL".into(), "SHIFT".into(), "Y".into()],
            250,
        )
        .unwrap();
    let yaw = updated["shortcuts"]
        .as_array()
        .unwrap()
        .iter()
        .find(|kb| kb["id"] == "YAW_RESET")
        .unwrap();
    assert_eq!(yaw["keys"], json!(["CTRL", "SHIFT", "Y"]));
    assert_eq!(yaw["delayMs"], json!(250));

    // Manual routing update
    session
        .set_engine_setting("automaticRouting".into(), json!(false))
        .unwrap();
    let routed = session
        .set_bone_routing(vec!["Hip".into()], "vrchat".into(), true, 0)
        .unwrap();
    assert_eq!(routed["routing"]["Hip"]["vrchat"], json!("on"));
    assert_eq!(routed["manualTrackerOverlap"], false);
    let both = session
        .set_bone_routing(vec!["Hip".into()], "driver".into(), true, 0)
        .unwrap();
    assert_eq!(both["manualTrackerOverlap"], true);
    let osc_only = session
        .set_engine_setting("vrcTrackerDestination".into(), json!("vrchat"))
        .unwrap();
    assert_eq!(osc_only["values"]["driverEnabled"], true);
    assert_eq!(osc_only["values"]["driverTrackerOutput"], false);
    assert_eq!(osc_only["values"]["vrcEnabled"], true);
    let driver_only = session
        .set_engine_setting("vrcTrackerDestination".into(), json!("driver"))
        .unwrap();
    assert_eq!(driver_only["values"]["vrcEnabled"], false);
    assert_eq!(driver_only["values"]["driverTrackerOutput"], true);
    assert_eq!(driver_only["values"]["vrcAvatarInfo"], true);
    assert_eq!(driver_only["routing"], both["routing"]);

    assert_eq!(driver_only["gameOffsetLimits"]["cm"], 15.0);
    assert_eq!(driver_only["gameOffsetLimits"]["shiftCm"], 10.0);
    assert_eq!(driver_only["gameOffsetLimits"]["legMin"], 75);
    assert_eq!(driver_only["gameOffsetLimits"]["legMax"], 125);
    assert_eq!(driver_only["gameOffsetLimits"]["torsoMin"], 75);
    assert_eq!(driver_only["gameOffsetLimits"]["torsoMax"], 125);
    let mut edit = driver_only["gameOffsets"].clone();
    assert_eq!(edit["armPercent"], 100);
    assert_eq!(edit["footAnchor"], "ankle");
    // footAnchor persists and round-trips even while enabled is false.
    for (label, expected) in [
        ("instep", dangofbt_domain::FootOutputAnchor::Instep),
        ("classic", dangofbt_domain::FootOutputAnchor::Classic),
        ("ankle", dangofbt_domain::FootOutputAnchor::Ankle),
    ] {
        let mut disabled_edit = edit.clone();
        disabled_edit["enabled"] = json!(false);
        disabled_edit["footAnchor"] = json!(label);
        let updated = session.set_game_offsets(disabled_edit.clone(), 0).unwrap();
        assert_eq!(updated["gameOffsets"]["footAnchor"], label);
        assert_eq!(updated["gameOffsets"]["enabled"], false);
        assert_eq!(
            server
                .handle()
                .persistent_snapshot()
                .user()
                .game_offsets
                .foot_anchor,
            expected
        );
    }
    let mut bad_anchor = edit.clone();
    bad_anchor["footAnchor"] = json!("ball");
    assert!(session.preview_game_offsets(bad_anchor.clone(), 0).is_err());
    assert!(session.set_game_offsets(bad_anchor, 0).is_err());
    edit["enabled"] = json!(true);
    edit["footAnchor"] = json!("ankle");
    edit["armPercent"] = json!(105);
    edit["legPercent"] = json!(108);
    edit["torsoPercent"] = json!(86);
    edit["chestShiftCm"] = json!(10.0);
    edit["shoulderPercent"] = json!(97);
    edit["hipPercent"] = json!(114);
    edit["elbowShiftCm"] = json!(-10.0);
    edit["kneeShiftCm"] = json!(10.0);
    edit["ankleHeightCm"] = json!(4.5);
    edit["ankleShiftCm"] = json!(-2.5);
    edit["pointsEnabled"] = json!(false);
    edit["points"][3] = json!({"up": 4.0, "forward": -2.5});
    edit["points"][4] = json!({"up": -15.0, "forward": 15.0});
    edit["points"][5] = json!({"up": 15.0, "forward": -15.0});
    let applied = session.set_game_offsets(edit.clone(), 0).unwrap();
    assert_eq!(applied["gameOffsets"], edit);
    assert_eq!(applied["routing"], both["routing"]);
    let saved = server.handle().persistent_snapshot();
    assert_eq!(saved.user().game_offsets.points[3].up.0, 0.04);
    assert_eq!(saved.user().game_offsets.points[3].forward.0, -0.025);
    assert_eq!(saved.user().game_offsets.arm_percent, 105);
    assert_eq!(saved.user().game_offsets.leg_percent, 108);
    assert_eq!(saved.user().game_offsets.torso_percent, 86);
    assert_eq!(saved.user().game_offsets.chest_shift.0, 0.1);
    assert_eq!(saved.user().game_offsets.ankle_height.0, 0.045);
    assert_eq!(saved.user().game_offsets.ankle_shift.0, -0.025);
    assert_eq!(saved.user().game_offsets.points[4].up.0, -0.15);
    assert_eq!(saved.user().game_offsets.points[4].forward.0, 0.15);
    assert_eq!(saved.user().game_offsets.shoulder_percent, 97);
    assert_eq!(saved.user().game_offsets.hip_percent, 114);
    let mut stale = edit.clone();
    stale["currentAvatarId"] = json!("avtr_before_switch");
    assert!(session.preview_game_offsets(stale.clone(), 0).is_err());
    stale["avatarId"] = json!("avtr_before_switch");
    assert!(session.set_game_offsets(stale, 0).is_err());
    assert!(
        server
            .handle()
            .persistent_snapshot()
            .user()
            .game_avatars
            .is_empty()
    );
    session
        .run_command(Command::SetAvatarGameOffsets {
            avatar_id: "avtr_saved".into(),
            offsets: dangofbt_domain::GameOffsets {
                leg_percent: 95,
                ..saved.user().game_offsets
            },
            remove: false,
            epoch: ProfileEpoch(0),
        })
        .unwrap();
    assert!(session.list_game_avatars(1).is_err());
    assert!(session.clear_game_avatar(1).is_err());
    let cleared = session.clear_game_avatar(0).unwrap();
    assert_eq!(cleared["gameAvatars"], json!({}));
    let profiles = session.list_game_avatars(0).unwrap();
    assert_eq!(profiles["avtr_saved"]["legPercent"], 95);
    assert_eq!(profiles["avtr_saved"]["chestShiftCm"], 10.0);
    let mut remove = edit.clone();
    remove["avatarId"] = json!("avtr_saved");
    remove["pointsEnabled"] = json!(true);
    assert!(session.set_game_offsets(remove.clone(), 0).is_err());
    remove["removeAvatar"] = json!(true);
    assert!(session.preview_game_offsets(remove.clone(), 0).is_err());
    assert!(session.set_game_offsets(remove.clone(), 1).is_err());
    let deleted = session.set_game_offsets(remove, 0).unwrap();
    assert_eq!(deleted["gameOffsets"], edit);
    assert_eq!(session.list_game_avatars(0).unwrap(), json!({}));
    let named = session
        .set_game_avatar_name("avtr_12345678-90ab".into(), Some("  Cat  ".into()), 0)
        .unwrap();
    assert_eq!(named["gameAvatarNames"]["avtr_12345678-90ab"], "Cat");
    assert!(
        session
            .set_game_avatar_name("avtr_12345678-90ab".into(), Some("Late".into()), 1)
            .is_err()
    );
    let cleared_name = session
        .set_game_avatar_name("avtr_12345678-90ab".into(), None, 0)
        .unwrap();
    assert_eq!(cleared_name["gameAvatarNames"], json!({}));
    assert_eq!(saved.user().game_offsets.elbow_shift.0, -0.1);
    assert_eq!(saved.user().game_offsets.knee_shift.0, 0.1);
    assert!(!saved.user().game_offsets.points_enabled);
    assert!(saved.user().game_offsets.proportions_enabled);
    for (key, value) in [
        ("elbowShiftCm", -10.1),
        ("kneeShiftCm", 10.1),
        ("ankleHeightCm", 10.1),
        ("ankleHeightCm", -10.1),
        ("ankleShiftCm", 10.1),
        ("ankleShiftCm", -10.1),
        ("chestShiftCm", 10.1),
    ] {
        let mut bad = edit.clone();
        bad[key] = json!(value);
        assert!(session.preview_game_offsets(bad.clone(), 0).is_err());
        assert!(session.set_game_offsets(bad, 0).is_err());
    }
    let mut preview = edit.clone();
    preview["armPercent"] = json!(96);
    session.preview_game_offsets(preview.clone(), 0).unwrap();
    assert_eq!(session.get_engine_settings()["gameOffsets"], edit);
    assert!(session.preview_game_offsets(preview, 1).is_err());
    session.preview_game_offsets(JsonValue::Null, 0).unwrap();
    for (key, invalid) in [
        ("armPercent", json!(79)),
        ("armPercent", json!(121)),
        ("armPercent", json!(102.5)),
        ("legPercent", json!(74)),
        ("legPercent", json!(126)),
        ("torsoPercent", json!(74)),
        ("torsoPercent", json!(126)),
        ("shoulderPercent", json!(79)),
        ("hipPercent", json!(121)),
    ] {
        let mut bad = edit.clone();
        bad[key] = invalid;
        assert!(session.preview_game_offsets(bad.clone(), 0).is_err());
        assert!(session.set_game_offsets(bad, 0).is_err());
    }
    edit["enabled"] = json!(false);
    assert!(session.set_game_offsets(edit.clone(), 1).is_err());
    for (axis, value) in [("up", -15.1), ("forward", 15.0_f32.next_up())] {
        let mut bad = edit.clone();
        bad["points"][3][axis] = json!(value);
        assert!(session.preview_game_offsets(bad.clone(), 0).is_err());
        assert!(session.set_game_offsets(bad, 0).is_err());
    }
    edit["points"] = json!([]);
    assert!(session.preview_game_offsets(edit.clone(), 0).is_err());
    assert!(session.set_game_offsets(edit, 0).is_err());
    assert_eq!(
        session.get_engine_settings()["gameOffsets"],
        applied["gameOffsets"]
    );

    // Invalid non-VRM GLB must fail and append a warning entry under the `vmc` log source.
    assert!(
        session
            .add_vmc_avatar_glb("not_vrm.glb".into(), br#"{"nodes":[]}"#.to_vec(), 0)
            .is_err()
    );
    // VMC VRM multi-model library: add, select, stale-epoch rejection, remove
    let vrm1 = br#"{"nodes":[{"translation":[0,0.9,0]}],"extensions":{"VRM":{"meta":{"title":"TestAvatar"},"humanoid":{"humanBones":[{"bone":"hips","node":0}]}}}}"#;
    let vrm2 = br#"{"nodes":[{"translation":[0,1.0,0]}],"extensions":{"VRM":{"meta":{"title":"SecondAvatar"},"humanoid":{"humanBones":[{"bone":"hips","node":0}]}}}}"#;
    let with_vrm = session
        .set_vmc_avatar_glb("test.vrm".into(), vrm1.to_vec(), 0)
        .unwrap();
    let logs = server.handle().log_buffer().snapshot();
    assert!(logs.iter().any(|entry| {
        entry.source.as_ref() == "vmc"
            && entry.level == LogLevel::Warn
            && entry.message.contains("not_vrm.glb")
    }));
    assert!(logs.iter().any(|entry| {
        entry.source.as_ref() == "vmc"
            && entry.level == LogLevel::Info
            && entry.message.contains("test.vrm")
    }));
    assert_eq!(with_vrm["vmcAvatar"], json!("test.vrm"));
    assert_eq!(with_vrm["vmcAvatars"].as_array().unwrap().len(), 1);
    assert_eq!(with_vrm["vmcAvatars"][0]["active"], json!(true));
    let first_id = with_vrm["vmcAvatars"][0]["id"].as_str().unwrap().to_owned();

    let with_two = session
        .add_vmc_avatar_glb("second.vrm".into(), vrm2.to_vec(), 0)
        .unwrap();
    assert_eq!(with_two["vmcAvatar"], json!("second.vrm"));
    assert_eq!(with_two["vmcAvatars"].as_array().unwrap().len(), 2);
    let second_id = with_two["vmcAvatars"][1]["id"].as_str().unwrap().to_owned();

    let switched = session.select_vmc_avatar(first_id.clone(), 0).unwrap();
    assert_eq!(switched["vmcAvatar"], json!("test.vrm"));
    assert_eq!(switched["vmcAvatars"][0]["active"], json!(true));
    assert_eq!(switched["vmcAvatars"][1]["active"], json!(false));

    assert!(session.remove_vmc_avatar(second_id.clone(), 999).is_err());
    let after_rm_inactive = session.remove_vmc_avatar(second_id, 0).unwrap();
    assert_eq!(after_rm_inactive["vmcAvatars"].as_array().unwrap().len(), 1);
    assert_eq!(after_rm_inactive["vmcAvatar"], json!("test.vrm"));

    // Duplicating/renaming a settings profile carries the active library ID along with vrmJson.
    let duped = session
        .duplicate_profile("settings".into(), "default".into(), "copy".into())
        .unwrap();
    assert_eq!(duped["vmcAvatars"][0]["id"], json!(first_id));
    let renamed = session
        .rename_profile("settings".into(), "copy".into(), "renamed".into())
        .unwrap();
    assert_eq!(renamed["vmcAvatars"][0]["id"], json!(first_id));
    session
        .run_command(Command::SwitchSettingsProfile("renamed".into()))
        .unwrap();
    let switched_prof = session.get_engine_settings();
    assert_eq!(switched_prof["vmcAvatars"][0]["active"], json!(true));
    session
        .run_command(Command::SwitchSettingsProfile("default".into()))
        .unwrap();
    let cur_epoch = server.handle().overview_snapshot().profile_epoch.0;
    let _ = session
        .delete_profile("settings".into(), "renamed".into())
        .unwrap();

    // Rejecting an over-capacity VRM add must leave active vmcAvatar & library untouched.
    for idx in 2..=MAX_VRM_LIBRARY_ENTRIES {
        let vrm_n = format!(
            r#"{{"nodes":[{{"translation":[0,{:.2},0]}}],"extensions":{{"VRM":{{"meta":{{"title":"Av{idx}"}},"humanoid":{{"humanBones":[{{"bone":"hips","node":0}}]}}}}}}}}"#,
            1.0 + idx as f32 * 0.01
        );
        session
            .add_vmc_avatar_glb(format!("av{idx}.vrm"), vrm_n.into_bytes(), cur_epoch)
            .unwrap();
    }
    session
        .select_vmc_avatar(first_id.clone(), cur_epoch)
        .unwrap();
    let vrm_overflow = br#"{"nodes":[{"translation":[0,2.5,0]}],"extensions":{"VRM":{"meta":{"title":"Overflow"},"humanoid":{"humanBones":[{"bone":"hips","node":0}]}}}}"#;
    assert!(
        session
            .add_vmc_avatar_glb("overflow.vrm".into(), vrm_overflow.to_vec(), cur_epoch)
            .is_err()
    );
    let after_overflow = session.get_engine_settings();
    assert_eq!(after_overflow["vmcAvatar"], json!("test.vrm"));
    assert_eq!(
        after_overflow["vmcAvatars"].as_array().unwrap().len(),
        MAX_VRM_LIBRARY_ENTRIES
    );
    assert!(
        after_overflow["vmcAvatars"]
            .as_array()
            .unwrap()
            .iter()
            .any(|e| e["id"] == json!(first_id) && e["active"] == json!(true))
    );
    for extra in after_overflow["vmcAvatars"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|e| e["id"].as_str().map(str::to_owned))
        .filter(|id| id != &first_id)
        .collect::<Vec<_>>()
    {
        session.remove_vmc_avatar(extra, cur_epoch).unwrap();
    }

    let after_rm_active = session.remove_vmc_avatar(first_id, cur_epoch).unwrap();
    assert_eq!(after_rm_active["vmcAvatars"].as_array().unwrap().len(), 0);
    assert_eq!(after_rm_active["vmcAvatar"], JsonValue::Null);

    // Custom feedback sound save / read / clear + ADTS AAC & cross-slot filename guard
    let fake_wav = b"RIFF\x24\x00\x00\x00WAVEfmt \x10\x00\x00\x00\x01\x00\x01\x00\x44\xAC\x00\x00\x88\x58\x01\x00\x02\x00\x10\x00data\x00\x00\x00\x00";
    let prefs_with_sound = session
        .set_custom_sound("full-reset".into(), "chime.wav".into(), fake_wav.to_vec())
        .unwrap();
    assert_eq!(
        prefs_with_sound["customSounds"]["full-reset"]["fileName"],
        json!("chime.wav")
    );
    assert_eq!(
        session.read_custom_sound("full-reset".into()).unwrap(),
        Some(fake_wav.to_vec())
    );
    let prefs_cleared = session.clear_custom_sound("full-reset".into()).unwrap();
    assert!(prefs_cleared["customSounds"].get("full-reset").is_none());
    assert_eq!(
        session.read_custom_sound("full-reset".into()).unwrap(),
        None
    );
    assert!(
        session
            .set_custom_sound("../evil".into(), "x.wav".into(), fake_wav.to_vec())
            .is_err()
    );
    assert!(
        session
            .set_custom_sound("full-reset".into(), "bad.txt".into(), b"not-audio".to_vec())
            .is_err()
    );
    // ADTS AAC sync header has layer=0b00 and must be rejected as non-MP3.
    assert!(
        session
            .set_custom_sound(
                "full-reset".into(),
                "fake.mp3".into(),
                vec![0xFF, 0xF1, 0x50, 0x80]
            )
            .is_err()
    );
    // Strict slot filename helper rejects Windows drive-relative / cross-slot paths.
    assert!(!is_valid_slot_sound_filename(
        "full-reset",
        "C:full-reset.wav"
    ));
    assert!(!is_valid_slot_sound_filename("full-reset", "yaw-reset.wav"));
    assert!(is_valid_slot_sound_filename(
        "full-reset",
        "full-reset-12345.wav"
    ));

    // User height & bone proportions
    let props = session.set_user_height(1.80, cur_epoch).unwrap();
    assert!((props["standingHeightMetres"].as_f64().unwrap() - 1.80).abs() < 1e-3);
    assert!((props["skeletonStandingHeightMetres"].as_f64().unwrap() - 1.80).abs() < 1e-5);
    assert_eq!(props["armFromControllersAvailable"], json!(false));
    assert_eq!(props["quickMeasureAvailable"], json!(false));
    let from_ctrl_err = session
        .set_bone_proportions(json!({ "__FROM_CONTROLLERS__": 1 }), false, cur_epoch)
        .unwrap_err();
    assert!(from_ctrl_err.contains("headset"), "{from_ctrl_err}");
    let edited = session
        .set_bone_proportions(
            json!({ "NECK": 0.12, "FOOT_DISTANCE": 0.06 }),
            false,
            cur_epoch,
        )
        .unwrap();
    assert_eq!(edited["customProportions"], json!(true));
    let baseline = edited["skeletonStandingHeightMetres"].as_f64().unwrap();
    for (updates, eye_delta) in [
        (json!({ "NECK": 0.14 }), 0.02),
        (json!({ "NECK": 0.11 }), -0.01),
        (json!({ "FOOT_DISTANCE": 0.08 }), 0.01),
        (
            json!({ "HIPS_WIDTH": 0.31, "FOOT_SHIFT": -0.04, "UPPER_ARM": 0.32 }),
            0.01,
        ),
    ] {
        let next = session
            .set_bone_proportions(updates, false, cur_epoch)
            .unwrap();
        let height = next["skeletonStandingHeightMetres"].as_f64().unwrap();
        assert!((height - baseline - eye_delta / 0.936).abs() < 1e-5);
        assert_eq!(next["hasStandingHeight"], json!(false));
        assert!((next["standingHeightMetres"].as_f64().unwrap() - height).abs() < 1e-5);
        assert_eq!(next["eyeHeightMetres"], props["eyeHeightMetres"]);
    }
    let standing = session
        .save_height("standing".into(), 1.75, cur_epoch)
        .unwrap();
    assert!((standing["skeletonEyeHeightMetres"].as_f64().unwrap() - 1.75 * 0.936).abs() < 1e-4);
    let non_vertical = session
        .set_bone_proportions(json!({ "UPPER_ARM": 0.34 }), false, cur_epoch)
        .unwrap();
    assert_eq!(non_vertical["hasStandingHeight"], json!(true));
    assert_eq!(non_vertical["standingHeightMetres"], json!(1.75));
    let manual = session.save_height("eye".into(), 1.61, cur_epoch).unwrap();
    assert_eq!(manual["eyeHeightSource"], "manual");
    assert!((manual["skeletonEyeHeightMetres"].as_f64().unwrap() - 1.61).abs() < 1e-4);
    assert_eq!(manual["standingHeightMetres"], 1.75);
    let macro_before = manual["macroProportions"]["hipHeightMetres"]
        .as_f64()
        .unwrap();
    let macro_after = session
        .set_macro_proportions(Some(macro_before + 0.02), None, cur_epoch)
        .unwrap();
    assert!((macro_after["skeletonEyeHeightMetres"].as_f64().unwrap() - 1.61).abs() < 1e-4);
    assert!(
        (macro_after["macroProportions"]["hipHeightMetres"]
            .as_f64()
            .unwrap()
            - (macro_before + 0.02))
            .abs()
            < 1e-4
    );
    let quick_ok = session
        .evaluate_quick_leg_measure(
            json!({ "side": "right", "yMetres": 0.06, "gravityLocal": [0.0, 1.0, 0.0] }),
            json!([{ "side": "right", "yMetres": 0.54, "gravityLocal": [0.0, 1.0, 0.0] }]),
            json!([{ "side": "right", "yMetres": 0.94, "gravityLocal": [0.0, 1.0, 0.0] }]),
        )
        .unwrap();
    assert_eq!(quick_ok["ok"], json!(true));
    let preview_hip = quick_ok["hipHeightMetres"].as_f64().unwrap();
    let preview_knee = quick_ok["kneeHeightMetres"].as_f64().unwrap();
    assert!((preview_knee - 0.48).abs() < 1e-4);
    assert!((preview_hip - 0.88).abs() < 1e-4);
    // Applying an approved preview must reproduce the exact previewed heights.
    let applied_quick = session
        .set_macro_proportions(Some(preview_hip), Some(preview_knee), cur_epoch)
        .unwrap();
    assert!(
        (applied_quick["macroProportions"]["hipHeightMetres"]
            .as_f64()
            .unwrap()
            - preview_hip)
            .abs()
            < 1e-4
    );
    assert!(
        (applied_quick["macroProportions"]["kneeHeightMetres"]
            .as_f64()
            .unwrap()
            - preview_knee)
            .abs()
            < 1e-4
    );
    // Measurements that would be clamped by the macro setter must be rejected as implausible.
    let quick_clamped = session
        .evaluate_quick_leg_measure(
            json!({ "side": "right", "yMetres": 0.06, "gravityLocal": [0.0, 1.0, 0.0] }),
            json!([{ "side": "right", "yMetres": 0.61, "gravityLocal": [0.0, 1.0, 0.0] }]),
            json!([{ "side": "right", "yMetres": 1.26, "gravityLocal": [0.0, 1.0, 0.0] }]),
        )
        .unwrap();
    assert_eq!(quick_clamped["ok"], json!(false));
    assert_eq!(quick_clamped["error"], json!("implausible"));
    // Moderate 20.5 deg tilt is accepted with a soft warning rather than blocking the user.
    let quick_warn_tilt = session
        .evaluate_quick_leg_measure(
            json!({ "side": "right", "yMetres": 0.06, "gravityLocal": [0.0, 1.0, 0.0] }),
            json!([{ "side": "right", "yMetres": 0.54, "gravityLocal": [0.35, 0.936, 0.0] }]),
            json!([{ "side": "right", "yMetres": 0.94, "gravityLocal": [0.0, 1.0, 0.0] }]),
        )
        .unwrap();
    assert_eq!(quick_warn_tilt["ok"], json!(true));
    assert_eq!(quick_warn_tilt["tiltWarning"], json!(true));
    // Extreme 45 deg tilt exceeds the 35 deg hard ceiling and is rejected.
    let quick_tilt = session
        .evaluate_quick_leg_measure(
            json!({ "side": "right", "yMetres": 0.06, "gravityLocal": [0.0, 1.0, 0.0] }),
            json!([{ "side": "right", "yMetres": 0.54, "gravityLocal": [0.707, 0.707, 0.0] }]),
            json!([{ "side": "right", "yMetres": 0.94, "gravityLocal": [0.0, 1.0, 0.0] }]),
        )
        .unwrap();
    assert_eq!(quick_tilt["ok"], json!(false));
    assert_eq!(quick_tilt["error"], json!("grip_tilt"));
    let imported = session.import_proportions(
        r#"{"version":2,"eyeHeightMetres":1.61,"standingHeight":1.75,"eyeHeightSource":"measured","bones":{"UPPER_ARM":0.33}}"#.into(),
        cur_epoch,
    ).unwrap();
    assert_eq!(imported["snapshot"]["eyeHeightSource"], "measured");
    assert_eq!(imported["snapshot"]["standingHeightMetres"], 1.75);
    assert_ne!(imported["snapshot"]["measurements"], manual["measurements"]);
    let selected_export = directory.0.join("exported-proportions.json");
    let export_path = session
        .export_proportions(
            r#"{"version":2,"bones":{"NECK":0.12,"FOOT_DISTANCE":0.08}}"#.into(),
            selected_export.display().to_string(),
            "current".into(),
        )
        .unwrap();
    assert_eq!(export_path, selected_export.display().to_string());
    let exported: JsonValue =
        serde_json::from_str(&fs::read_to_string(export_path).unwrap()).unwrap();
    assert_eq!(exported["version"], 2);
    assert_eq!(exported["bones"]["NECK"], json!(0.12));

    // Continuous Calibration toggle + bypass + connection health smoke check
    let cc = session.set_continuous_calibration_enabled(true).unwrap();
    assert_eq!(cc["enabled"], json!(true));
    assert_eq!(cc["bypassed"], json!(false));
    assert!(cc["trackers"].is_array());
    let bypassed = session.set_continuous_calibration_bypass(true).unwrap();
    assert_eq!(bypassed["enabled"], json!(true));
    assert_eq!(bypassed["bypassed"], json!(true));
    let resumed = session.set_continuous_calibration_bypass(false).unwrap();
    assert_eq!(resumed["bypassed"], json!(false));
    let health = session.get_connection_health();
    assert!(health["trackerHealth"].is_array());
    assert!(health["events"].is_array());
    session.clear_connection_events().unwrap();

    // Server + external OpenVR driver logs & clear_logs() watermark
    let ext_logs_dir = directory.0.join("logs");
    fs::create_dir_all(&ext_logs_dir).unwrap();
    let ext_dango_driver = ext_logs_dir.join("dangofbt-openvr-driver.log");
    fs::write(
        &ext_dango_driver,
        b"[2026-11-28 11:59:58.000Z] [INFO] dango driver earliest\n",
    )
    .unwrap();
    let ext_rust_driver = ext_logs_dir.join("slimevr-rust-openvr-driver.log");
    fs::write(
        &ext_rust_driver,
        b"[2026-11-28 11:59:59.000Z] [INFO] rust driver early\n\
          [2099-01-01 00:00:01.000Z] [INFO] rust driver future\n",
    )
    .unwrap();
    let ext_driver = ext_logs_dir.join("slimevr-openvr-driver.log");
    fs::write(
        &ext_driver,
        b"[2026-11-28 12:00:00.123456+0000] [WARN] driver initial line\n",
    )
    .unwrap();
    let rev_before = session.get_logs_revision();
    assert_eq!(rev_before, session.get_logs_revision());
    let logs = session.get_logs();
    let arr = logs.as_array().unwrap();
    let ext_entry = arr
        .iter()
        .find(|e| e["message"] == "driver initial line")
        .expect("external OpenVR driver log line included");
    assert_eq!(ext_entry["origin"], "openvr_driver");
    assert_eq!(ext_entry["timestamp"], "2026-11-28 12:00:00.123456+0000");
    assert_eq!(ext_entry["level"], "warn");
    let dango_idx = arr
        .iter()
        .position(|e| e["message"] == "dango driver earliest")
        .expect("dangofbt-openvr-driver.log line included");
    let early_idx = arr
        .iter()
        .position(|e| e["message"] == "rust driver early")
        .unwrap();
    let initial_idx = arr
        .iter()
        .position(|e| e["message"] == "driver initial line")
        .unwrap();
    let future_idx = arr
        .iter()
        .position(|e| e["message"] == "rust driver future")
        .unwrap();
    assert!(dango_idx < early_idx && early_idx < initial_idx && initial_idx < future_idx);
    let mut seen_ids = std::collections::HashSet::new();
    for item in arr {
        assert!(seen_ids.insert(item["id"].as_str().unwrap().to_owned()));
    }

    session.clear_logs();
    let rev_after_clear = session.get_logs_revision();
    assert_ne!(rev_before, rev_after_clear);
    assert!(session.get_logs().as_array().unwrap().is_empty());

    // Appending a new line after clear_logs() surfaces only the newly appended line.
    {
        use std::io::Write;
        let mut f = fs::OpenOptions::new()
            .append(true)
            .open(&ext_driver)
            .unwrap();
        f.write_all(b"[2026-11-28 12:00:05] [INFO] driver post-clear line\n")
            .unwrap();
    }
    let rev_after_append = session.get_logs_revision();
    assert_ne!(rev_after_clear, rev_after_append);
    let after_append = session.get_logs();
    let after_arr = after_append.as_array().unwrap();
    assert_eq!(after_arr.len(), 1);
    assert_eq!(after_arr[0]["message"], "driver post-clear line");

    let log_file = session.export_logs(Some("info".into())).unwrap();
    assert!(std::path::Path::new(&log_file).is_file());

    // Error reporting consent + VMC / OSCQuery status exposure
    let initial_settings = session.get_engine_settings();
    assert_eq!(initial_settings["errorReportingConfigured"], json!(false));
    assert_eq!(
        initial_settings["values"]["errorReportingConsent"],
        json!(false)
    );
    assert!(initial_settings["vmcStatus"].is_object());
    assert!(initial_settings["vrcOscStatus"]["discoveredTargets"].is_array());
    let consented = session
        .set_engine_setting("errorReportingConsent".into(), json!(true))
        .unwrap();
    assert_eq!(consented["values"]["errorReportingConsent"], json!(true));
    let denied = session
        .set_engine_setting("errorReportingConsent".into(), json!(false))
        .unwrap();
    assert_eq!(denied["values"]["errorReportingConsent"], json!(false));

    // Firmware local image staging
    let staged = session
        .firmware_stage_local_image("tracker.bin".into(), vec![0xE9, 1, 2, 3])
        .unwrap();
    assert_eq!(staged["label"], json!("tracker.bin"));

    server.shutdown().unwrap();
}

#[test]
fn preferences_round_trip_and_restore_ui_and_rate() {
    let directory = TestConfigDir::new();
    let mut session = directory.session();
    session.config.load().unwrap();
    assert!(session.config.load_ui_preferences().unwrap().is_none());
    assert_eq!(
        session.get_preferences()["setupWizardHandled"],
        json!(false)
    );
    session.set_theme_id("hanami".into());
    session
        .set_preference("themeId".into(), json!("hanami"))
        .unwrap();
    session.set_locale("zh-Hans".into());
    session
        .set_preference("locale".into(), json!("zh_CN.UTF-8"))
        .unwrap();
    session.set_fast_mode(true);
    session
        .set_preference("fastMode".into(), json!(true))
        .unwrap();
    for (key, value) in [
        ("font", json!("system")),
        ("uiScalePercent", json!(115)),
        ("setupWizardHandled", json!(true)),
        ("steamVrOverlay", json!(false)),
        ("steamVrTrackerAlerts", json!(false)),
        ("steamVrHidTrackerAlerts", json!(true)),
        ("steamVrLowBatteryAlerts", json!(false)),
        ("steamVrCalibrationGuide", json!(false)),
    ] {
        session.set_preference(key.to_owned(), value).unwrap();
    }
    let expected = json!({
        "themeId": "hanami", "locale": "zh-Hans", "fastMode": true,
        "font": "system", "uiScalePercent": 115, "setupWizardHandled": true,
        "steamVrOverlay": false, "steamVrCalibrationGuide": false,
        "steamVrTrackerAlerts": false, "steamVrHidTrackerAlerts": true,
        "steamVrLowBatteryAlerts": false,
        "updateChannel": default_update_channel(),
        "installedUpdateChannel": default_update_channel(),
        "autoCheckUpdates": true,
        "lastUpdateCheckAt": 0,
        "dismissedUpdateVersions": {},
    });
    assert_eq!(session.get_preferences(), expected);
    let saved: JsonValue =
        serde_json::from_str(&fs::read_to_string(directory.0.join("ui_preferences.json")).unwrap())
            .unwrap();
    assert_eq!(saved, expected);

    let restored = directory.session();
    assert_eq!(restored.get_preferences(), expected);
    assert_eq!(restored.ui.borrow().locale, "zh-Hans");
    assert_eq!(restored.ui.borrow().theme_id, "hanami");
    assert!(restored.ui.borrow().fast_mode);
    assert_eq!(restored.overview.borrow().bridge.rate(), OverviewRate::Fast);
    let raw = restored.read_raw_config().unwrap();
    for file in [
        PathBuf::from("global.json"),
        PathBuf::from("settings").join("default.json"),
        PathBuf::from("user").join("default.json"),
        PathBuf::from("devices.json"),
        PathBuf::from("ui_preferences.json"),
    ] {
        assert!(raw.contains(&format!("[{}]", file.display())));
    }
    assert!(raw.contains("\"uiScalePercent\": 115"));
}

#[test]
fn overlay_preferences_are_independent_and_gui_reset_restores_defaults() {
    let directory = TestConfigDir::new();
    fs::write(
        directory.0.join("ui_preferences.json"),
        r#"{"steamVrOverlay":true,"steamVrCalibrationGuide":false}"#,
    )
    .unwrap();
    let mut session = directory.session();
    let set = |session: &mut DangoFbtEngineSession, key: &str, value| {
        session.set_preference(key.into(), json!(value)).unwrap();
    };
    let original = dangofbt_native_core::ui_prefs::OverlayPreferences::load(&session.config);
    assert!(original.dashboard);
    assert!(!original.guide);
    assert!(original.tracker_alerts);
    assert!(!original.hid_tracker_alerts);
    assert!(original.low_battery_alerts);

    set(&mut session, "steamVrHidTrackerAlerts", true);
    set(&mut session, "steamVrTrackerAlerts", false);
    let saved = dangofbt_native_core::ui_prefs::OverlayPreferences::load(&session.config);
    assert!(saved.dashboard);
    assert!(!saved.guide);
    assert!(!saved.tracker_alerts);
    assert!(saved.hid_tracker_alerts);
    assert!(saved.low_battery_alerts);

    set(&mut session, "steamVrLowBatteryAlerts", false);
    let saved = dangofbt_native_core::ui_prefs::OverlayPreferences::load(&session.config);
    assert!(!saved.low_battery_alerts);
    assert!(!saved.tracker_alerts);
    assert!(saved.hid_tracker_alerts);

    session.reset_settings("gui".into()).unwrap();
    let saved = directory.session().get_preferences();
    assert_eq!(saved["steamVrOverlay"], false);
    assert_eq!(saved["steamVrCalibrationGuide"], true);
    assert_eq!(saved["steamVrTrackerAlerts"], true);
    assert_eq!(saved["steamVrHidTrackerAlerts"], false);
    assert_eq!(saved["steamVrLowBatteryAlerts"], true);

    set(&mut session, "steamVrOverlay", true);
    let saved = directory.session().get_preferences();
    assert_eq!(saved["steamVrOverlay"], true);
    assert_eq!(saved["steamVrCalibrationGuide"], true);
    set(&mut session, "steamVrCalibrationGuide", false);
    let saved = directory.session().get_preferences();
    assert_eq!(saved["steamVrOverlay"], true);
    assert_eq!(saved["steamVrCalibrationGuide"], false);
}

#[test]
fn close_behavior_and_connected_trackers_warning_persist_across_sessions() {
    let directory = TestConfigDir::new();
    let mut session = directory.session();
    session
        .set_preference("closeBehavior".into(), json!("quit"))
        .unwrap();
    session
        .set_preference("trayBehaviorConfigured".into(), json!(true))
        .unwrap();
    session
        .set_preference("minimizeToTray".into(), json!(false))
        .unwrap();
    session
        .set_preference("connectedTrackersWarning".into(), json!(false))
        .unwrap();

    let reloaded = directory.session().get_preferences();
    assert_eq!(reloaded["closeBehavior"], json!("quit"));
    assert_eq!(reloaded["trayBehaviorConfigured"], json!(true));
    assert_eq!(reloaded["minimizeToTray"], json!(false));
    assert_eq!(reloaded["connectedTrackersWarning"], json!(false));
}

#[test]
fn session_startup_persists_channel_sync_and_preserves_manual_override_across_restarts() {
    let directory = TestConfigDir::new();
    let current = default_update_channel();
    let other = if current == "nightly" {
        "beta"
    } else {
        "nightly"
    };

    fs::write(
        directory.0.join("ui_preferences.json"),
        serde_json::to_vec(&json!({
            "updateChannel": other,
            "lastUpdateCheckAt": 1_735_000_000_555u64,
        }))
        .unwrap(),
    )
    .unwrap();
    let mut first = directory.session();
    assert_eq!(first.get_preferences()["updateChannel"], json!(current));
    assert_eq!(
        first.get_preferences()["installedUpdateChannel"],
        json!(current)
    );
    assert_eq!(first.get_preferences()["lastUpdateCheckAt"], json!(0));
    let on_disk: JsonValue =
        serde_json::from_str(&fs::read_to_string(directory.0.join("ui_preferences.json")).unwrap())
            .unwrap();
    assert_eq!(on_disk["updateChannel"], json!(current));
    assert_eq!(on_disk["installedUpdateChannel"], json!(current));
    assert_eq!(on_disk["lastUpdateCheckAt"], json!(0));

    first
        .set_preference(
            "dismissedUpdateVersions".into(),
            json!({"beta": "26.12.0-beta.9", "nightly": 42, "unlisted": "26.12.0"}),
        )
        .unwrap();
    first
        .set_preference("updateChannel".into(), json!(other))
        .unwrap();
    let second = directory.session();
    assert_eq!(
        second.get_preferences()["dismissedUpdateVersions"],
        json!({"beta": "26.12.0-beta.9"})
    );
    assert_eq!(second.get_preferences()["updateChannel"], json!(other));
    assert_eq!(
        second.get_preferences()["installedUpdateChannel"],
        json!(current)
    );
}

#[test]
fn preferences_normalize_invalid_values_and_leave_ui_unchanged_on_write_failure() {
    let directory = TestConfigDir::new();
    fs::write(
        directory.0.join("ui_preferences.json"),
        r#"{"themeId":null,"locale":"unknown","fastMode":1,"setupWizardHandled":"true",
            "homeLayout":"table","steamVrTrackerAlerts":"false","steamVrHidTrackerAlerts":1,
            "steamVrLowBatteryAlerts":"false"}"#,
    )
    .unwrap();
    let mut session = directory.session();
    let previous = session.get_preferences();
    assert_eq!(
        previous,
        json!({
            "themeId": "dango-dark", "locale": default_locale(), "fastMode": true,
            "homeLayout": "table", "setupWizardHandled": false,
            "steamVrOverlay": false, "steamVrCalibrationGuide": true,
            "steamVrTrackerAlerts": true, "steamVrHidTrackerAlerts": false,
            "steamVrLowBatteryAlerts": true,
            "updateChannel": default_update_channel(),
            "installedUpdateChannel": default_update_channel(),
            "autoCheckUpdates": true,
            "lastUpdateCheckAt": 0,
            "dismissedUpdateVersions": {},
        })
    );

    session.config = ConfigStore::new(directory.0.join("ui_preferences.json"));
    assert!(
        session
            .set_preference("fastMode".into(), json!(false))
            .is_err()
    );
    assert_eq!(session.get_preferences(), previous);
    assert!(session.ui.borrow().fast_mode);
    assert_eq!(session.overview.borrow().bridge.rate(), OverviewRate::Fast);

    // Failed GUI reset must not clear in-memory preferences before disk write succeeds,
    // so a subsequent unrelated preference save preserves other keys.
    session
        .set_preference("themeId".into(), json!("daikazoku"))
        .unwrap_err();
    session.config = ConfigStore::new(&directory.0);
    session
        .set_preference("themeId".into(), json!("daikazoku"))
        .unwrap();
    assert!(session.get_preferences()["homeLayout"] == json!("table"));

    session.config = ConfigStore::new(directory.0.join("ui_preferences.json"));
    assert!(session.reset_settings("gui".into()).is_err());
    assert_eq!(session.get_preferences()["themeId"], json!("daikazoku"));
    assert_eq!(session.get_preferences()["homeLayout"], json!("table"));

    session.config = ConfigStore::new(&directory.0);
    session
        .set_preference("fastMode".into(), json!(true))
        .unwrap();
    let persisted: JsonValue =
        serde_json::from_str(&fs::read_to_string(directory.0.join("ui_preferences.json")).unwrap())
            .unwrap();
    assert_eq!(persisted["themeId"], json!("daikazoku"));
    assert_eq!(persisted["homeLayout"], json!("table"));
    assert_eq!(persisted["fastMode"], json!(true));
}

#[test]
fn maps_platform_locale_names_to_bundled_catalogues() {
    let available = &I18N_STORE.0;
    for (requested, expected) in [
        ("zh-CN", Some("zh-Hans")),
        ("zh_CN.UTF-8", Some("zh-Hans")),
        ("zh-SG", Some("zh-Hans")),
        ("zh-TW", Some("zh-Hant")),
        ("zh_HK", Some("zh-Hant")),
        ("zh-Hant-CN", Some("zh-Hant")),
        ("ja-JP", Some("ja")),
        ("ko_KR.UTF-8", Some("ko")),
        ("nb_NO", Some("nb-NO")),
        ("en-x-owo", Some("en-x-owo")),
        ("C.UTF-8", None),
        ("unknown", None),
    ] {
        assert_eq!(
            supported_locale(requested, available),
            expected,
            "{requested}"
        );
    }
}

#[test]
fn firmware_selection_preserves_the_frozen_candidate_and_job_progress() {
    use super::session_device_mgmt::{FirmwareSelection, unified_job_json};
    use dangofbt_host::{
        FirmwareCandidateSnapshot, FirmwareJobState, FirmwareMethod, FirmwareTarget,
        FirmwareUpdateKind, FrozenTrackerTarget, UnifiedFirmwareJob,
    };

    let candidate = FirmwareCandidateSnapshot {
        target: FirmwareTarget::Tracker(FrozenTrackerTarget::Wireless {
            receiver_serial: "rx-1".into(),
            slot: 4,
            rf_addr: [1, 2, 3, 4, 5, 6],
            persistent_id: "radio-1".into(),
        }),
        method: FirmwareMethod::EsbOta,
        kind: FirmwareUpdateKind::Application,
        board_id: Some("board-1".into()),
        current_version: None,
        firmware_date: Some("2026-12-23".into()),
        build_time: Some("16:30:42".into()),
        bootloader_type: Some("UF2".into()),
        bootloader_version: Some("0.11.0".into()),
        firmware_size: Some(262_144),
    };
    let wire = json!({
        "target": {"tracker": {"wireless": {
            "receiverSerial": "rx-1", "slot": 4, "rfAddr": [1, 2, 3, 4, 5, 6],
            "persistentId": "radio-1"
        }}},
        "method": "esbOta", "kind": "application", "boardId": "board-1",
        "currentVersion": null, "firmwareDate": "2026-12-23", "buildTime": "16:30:42",
        "bootloaderType": "UF2", "bootloaderVersion": "0.11.0", "firmwareSize": 262144
    });
    assert_eq!(super::device_json(&candidate).unwrap(), wire);
    let selection: FirmwareSelection = super::device_input(json!({
        "candidate": wire, "imageRef": "staged-3"
    }))
    .unwrap();
    assert_eq!(selection.candidate, candidate);
    assert_eq!(selection.image_ref, "staged-3");

    let job = UnifiedFirmwareJob {
        id: 42,
        candidate: selection.candidate,
        state: FirmwareJobState::Transferring {
            percent: None,
            bytes_written: 128,
            total_bytes: None,
        },
    };
    assert_eq!(
        unified_job_json(&job),
        json!({
            "id": 42, "candidate": wire,
            "state": {"transferring": {"percent": null, "bytesWritten": 128, "totalBytes": null}}
        })
    );
}

#[test]
fn firmware_channels_and_continuous_uf2_outcomes_match_the_bridge() {
    use super::session_device_mgmt::{FirmwareChannel, uf2_batch_json};
    use dangofbt_host::{FirmwareJobState, SourceChannel};

    for (value, channel) in [
        ("release", SourceChannel::Release),
        ("trackerCi", SourceChannel::TrackerCi),
        ("receiverCi", SourceChannel::ReceiverCi),
        ("bootloaderRelease", SourceChannel::BootloaderRelease),
        ("bootloaderCi", SourceChannel::BootloaderCi),
    ] {
        let parsed: FirmwareChannel = super::device_input(json!(value)).unwrap();
        assert_eq!(parsed.0, channel);
        assert_eq!(super::device_json(parsed).unwrap(), value);
    }
    assert_eq!(
        uf2_batch_json(FirmwareJobState::Transferring {
            percent: Some(100),
            bytes_written: 512,
            total_bytes: Some(512),
        }),
        json!({"active": true, "state": {"transferring": {
            "percent": 100, "bytesWritten": 512, "totalBytes": 512
        }}})
    );
    assert_eq!(
        uf2_batch_json(FirmwareJobState::Uf2CopyUnconfirmed),
        json!({"active": false, "state": "uf2CopyUnconfirmed"})
    );
}

#[test]
fn serializes_all_command_receipts() {
    assert_eq!(
        receipt_json(CommandReceipt::Applied {
            accepted_rev: Revision(8)
        }),
        json!({ "kind": "Applied", "acceptedRev": 8 }),
    );
    assert_eq!(
        receipt_json(CommandReceipt::Unchanged {
            current_rev: Revision(9)
        }),
        json!({ "kind": "Unchanged", "currentRev": 9 }),
    );
    assert_eq!(
        receipt_json(CommandReceipt::JobStarted {
            job: JobId(NonZeroU64::new(3).unwrap()),
            accepted_rev: Revision(10),
        }),
        json!({ "kind": "JobStarted", "job": 3, "acceptedRev": 10 }),
    );
}

#[test]
fn window_visibility_throttles_overview_and_restores_configured_rate() {
    let directory = TestConfigDir::new();
    let mut session = directory.session();
    session.set_fast_mode(true);
    assert_eq!(session.overview.borrow().bridge.rate(), OverviewRate::Fast);

    session.set_window_focused(false);
    assert_eq!(
        session.overview.borrow().bridge.rate(),
        OverviewRate::UnfocusedFast
    );

    session.set_window_visible(false);
    assert_eq!(
        session.overview.borrow().bridge.rate(),
        OverviewRate::Background
    );

    session.set_fast_mode(false);
    assert_eq!(
        session.overview.borrow().bridge.rate(),
        OverviewRate::Background
    );

    session.set_window_visible(true);
    assert_eq!(
        session.overview.borrow().bridge.rate(),
        OverviewRate::Normal
    );

    session.set_fast_mode(true);
    assert_eq!(
        session.overview.borrow().bridge.rate(),
        OverviewRate::UnfocusedFast
    );

    session.set_window_focused(true);
    assert_eq!(session.overview.borrow().bridge.rate(), OverviewRate::Fast);
}

#[test]
fn reset_settings_all_does_not_clear_gui_preferences_when_server_reset_fails() {
    let directory = TestConfigDir::new();
    let mut session = directory.session();
    session
        .set_preference("themeId".into(), json!("oled"))
        .unwrap();
    session
        .set_preference("fastMode".into(), json!(true))
        .unwrap();

    assert!(session.reset_settings("all".into()).is_err());
    assert_eq!(session.get_preferences()["themeId"], json!("oled"));
    assert_eq!(session.get_preferences()["fastMode"], json!(true));
}

#[test]
fn external_pause_and_resume_commands_publish_tracking_paused_in_overview_json() {
    use dangofbt_host::{HostOptions, RunningServer};
    let directory = TestConfigDir::new();
    let server = RunningServer::start(HostOptions {
        config_dir: directory.0.clone(),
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
    .unwrap();
    let engine = server.handle();
    let mut bridge = EngineBridge::new(engine.clone());

    let delivered = Arc::new(Mutex::new(Vec::<JsonValue>::new()));
    let capture = Arc::clone(&delivered);
    let _token = bridge.subscribe(move |delta| {
        capture.lock().unwrap().push(overview_json(delta));
    });

    let start = Instant::now();
    assert_eq!(bridge.poll_now(start), 1);

    engine
        .submit(Command::SetPauseTracking(true))
        .unwrap()
        .wait_blocking()
        .unwrap();
    assert_eq!(bridge.poll_now(start + Duration::from_millis(200)), 1);

    engine
        .submit(Command::SetPauseTracking(false))
        .unwrap()
        .wait_blocking()
        .unwrap();
    assert_eq!(bridge.poll_now(start + Duration::from_millis(400)), 1);

    let events = delivered.lock().unwrap();
    assert_eq!(events[0]["trackingPaused"], json!(false));
    assert_eq!(events[1]["trackingPaused"], json!(true));
    assert_eq!(events[2]["trackingPaused"], json!(false));
    drop(events);

    server.shutdown().unwrap();
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
mod dev_tools_wire {
    use super::super::session_dev_tools::desktop::{
        HidLogFilter, RawCaptureSource, RawTarget, capture_stop_error, open_recording,
        raw_route_serial, read_error,
    };
    use super::super::{device_input, device_json};
    use dangofbt_host::{
        HidLogBus, HidLogCategory, HidLogDirection, HidLogService, HidLogSource, RawCaptureTarget,
        VqfReplaySession, VqfSettings,
    };
    use serde_json::json;
    use std::{path::Path, sync::Arc};

    #[test]
    fn hid_log_filter_and_snapshot_keep_packet_identity() {
        let bus = Arc::new(HidLogBus::new());
        let service = HidLogService::new(Arc::clone(&bus));
        let source = HidLogSource::raw(Some("rx"), None);
        for slot in [1, 2] {
            bus.record_report(
                source.clone(),
                HidLogDirection::In,
                &[0x10, slot, 0xaf],
                None,
            );
        }
        let mut input = json!({
            "receiverSerial": "rx", "trackerSlot": 2, "category": "pose",
            "direction": "in", "afterSeq": 0, "limit": 5
        });
        let filter: HidLogFilter = device_input(input.clone()).unwrap();
        assert_eq!(device_json(&filter).unwrap(), input);
        let page = device_json(service.snapshot(filter.query())).unwrap();
        let row = &page["entries"][0];
        assert_eq!(page["entries"].as_array().unwrap().len(), 1);
        assert_eq!(page["total"], 2);
        assert_eq!(page["recording"], false);
        assert_eq!(row["seq"], 2);
        assert_eq!(row["receiverSerial"], "rx");
        assert_eq!(row["interface"], "raw");
        assert_eq!(row["direction"], "in");
        assert_eq!(row["hex"], "10 02 AF");
        assert_eq!(row.get("error"), Some(&json!(null)));
        assert!(row["elapsedUs"].is_number() && row["connectionId"].is_number());
        assert_eq!(
            row["summaries"],
            json!([{"category":"pose", "trackerSlot":2}])
        );

        input["category"] = json!("commandAck");
        input["direction"] = json!(null);
        let filter: HidLogFilter = device_input(input.clone()).unwrap();
        assert_eq!(filter.query().category, Some(HidLogCategory::CommandAck));
        assert_eq!(device_json(filter).unwrap(), input);
        input["category"] = json!("command_ack");
        assert!(device_input::<HidLogFilter>(input).is_err());
    }

    #[test]
    fn raw_capture_requires_a_live_writable_binary_receiver_and_preserves_its_key() {
        let mut route = dangofbt_host::ReceiverControlSnapshot {
            serial: "RxAb12".into(),
            protocol_version: Some(2),
            input_only: false,
            usb_ids: Some((0x1209, 0x7690)),
            product: None,
            remote_forwarded: false,
            binary_cmd_supported: Some(true),
            tracker_events_supported: false,
            paired_trackers: vec![],
        };
        let matches = |route: &dangofbt_host::ReceiverControlSnapshot| {
            raw_route_serial(std::slice::from_ref(route), " rxab12 ") == Some("RxAb12")
        };
        assert!(matches(&route));
        assert_eq!(raw_route_serial(&[], "RxAb12"), None);
        assert_eq!(
            raw_route_serial(std::slice::from_ref(&route), "other"),
            None
        );
        for version in [None, Some(3)] {
            route.protocol_version = version;
            assert!(!matches(&route));
        }
        route.protocol_version = Some(2);
        route.input_only = true;
        assert!(!matches(&route));
        route.input_only = false;
        for supported in [None, Some(false)] {
            route.binary_cmd_supported = supported;
            assert!(!matches(&route));
        }
        route.binary_cmd_supported = Some(true);
        route.usb_ids = Some((0x1209, 0x7692));
        assert!(!matches(&route));
        route.product = Some("SlimeNRF Receiver".into());
        assert!(matches(&route));
    }

    #[test]
    fn raw_disconnect_distinguishes_reader_failure_from_a_failed_file_sync() {
        let disconnect = std::io::Error::other("USB disconnected");
        let error = capture_stop_error(read_error(disconnect).to_string());
        assert!(error.contains("Recording saved"));
        assert!(error.ends_with("USB disconnected"));
        let io = std::io::Error::from(std::io::ErrorKind::BrokenPipe);
        let sync = io.to_string();
        assert!(capture_stop_error(read_error(io).to_string()).contains("Recording saved"));
        assert_eq!(capture_stop_error(sync.clone()), sync);
    }

    #[test]
    fn raw_stop_reports_finalized_command_failures_without_relabeling_io_errors() {
        for error in [
            "CollectStop rejected: Busy",
            "CollectBatchStop: timeout; USB disconnected",
        ] {
            let message = capture_stop_error(error.into());
            assert!(message.contains("Recording saved"));
            assert!(message.ends_with(error));
        }
        for error in [
            "No space left on device",
            "Raw capture worker panicked",
            "USB disconnected",
        ] {
            assert_eq!(capture_stop_error(error.into()), error);
        }
    }

    #[test]
    fn raw_sources_and_targets_keep_serial_and_external_tags() {
        for transport in ["hid", "cdc"] {
            let source = json!({"transport":transport, "serial":"RX-a7"});
            let parsed: RawCaptureSource = device_input(source.clone()).unwrap();
            assert_eq!(device_json(parsed).unwrap(), source);
        }
        for input in [json!({"single":2}), json!({"allPaired":{"rateHz":100}})] {
            let target: RawTarget = device_input(input.clone()).unwrap();
            assert_eq!(device_json(&target).unwrap(), input);
            match RawCaptureTarget::try_from(target).unwrap() {
                RawCaptureTarget::Single(slot) => assert_eq!(input["single"], slot.get()),
                RawCaptureTarget::AllPaired { rate_hz } => {
                    assert_eq!(input["allPaired"]["rateHz"], rate_hz);
                }
            }
        }
        let invalid: RawTarget = device_input(json!({"single":255})).unwrap();
        assert!(RawCaptureTarget::try_from(invalid).is_err());
        assert!(device_input::<RawTarget>(json!({"allPaired":{"rate_hz":100}})).is_err());
    }

    fn recording_path() -> std::path::PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join(
            "../../crates/dangofbt-slimenrf-recording/src/capture/fixtures/decimated_excerpt.csv",
        )
    }

    #[test]
    fn vqf_recording_replacement_waits_for_zip_export() {
        let path = recording_path();
        let mut replay = open_recording(None, &path).unwrap();
        replay.wait().unwrap();
        let directory = super::TestConfigDir::new();
        let zip = directory.0.join("recording.zip");
        let exporting = dangofbt_host::VqfReplaySnapshot {
            exporting: true,
            ..replay.snapshot()
        };
        assert_eq!(
            open_recording(Some(exporting), &path).unwrap_err(),
            "VQF export is in progress"
        );
        replay.export_csv_zip(&zip).unwrap();
        replay.wait_export().unwrap();
        let mut replacement = open_recording(Some(replay.snapshot()), &zip).unwrap();
        replacement.wait().unwrap();
        assert_eq!(replacement.snapshot().tracks[0].samples, 4);
    }

    #[test]
    fn vqf_recording_round_trips_nested_settings_and_nullable_drift() {
        let mut replay = VqfReplaySession::open(&recording_path()).unwrap();
        replay.wait().unwrap();
        let mut settings = device_json(replay.settings()).unwrap();
        settings["gyroMode"] = json!("bias");
        settings["preset"]["params"]["tauAcc"] = json!(2.5);
        settings["preset"]["params"]["restBiasEstEnabled"] = json!(false);
        let parsed: VqfSettings = device_input(settings.clone()).unwrap();
        assert_eq!(parsed.preset.params.tau_acc, 2.5);
        assert!(!parsed.preset.params.rest_bias_est_enabled);
        replay.set_settings(parsed).unwrap();
        replay.wait().unwrap();
        let snapshot = device_json(replay.snapshot()).unwrap();
        assert_eq!(snapshot["settings"], settings);
        assert_eq!(snapshot["settings"]["mode9d"], false);
        assert_eq!(snapshot["settings"].get("gyroRateHz"), Some(&json!(null)));
        assert_eq!(snapshot["progressPermille"], 1000);
        assert_eq!(snapshot["effectiveGyroMode"], "bias");
        assert_eq!(snapshot["activeTrack"], 0);
        assert_eq!(snapshot["tracks"][0]["samples"], 4);
        assert!(snapshot["tracks"][0].get("rfAddress").is_some());
        assert_eq!(snapshot["has9d"], false);
        assert!(snapshot["autoAbError"].is_string());
        let drift = device_json(replay.interval(0, 3).unwrap()).unwrap();
        assert_eq!(drift["a"], 0);
        assert_eq!(drift["b"], 3);
        assert!(drift["durationS"].as_f64().unwrap() > 0.0);
        assert!(drift["drift6Deg"].is_number() && drift["rate6DegMin"].is_number());
        assert_eq!(drift.get("drift9Deg"), Some(&json!(null)));
        assert_eq!(drift.get("rate9DegMin"), Some(&json!(null)));
    }
}

#[test]
fn decimate_imu_samples_caps_rate_and_preserves_distinct_fields_and_timestamps() {
    let mut raw = Vec::new();
    for i in 0..25 {
        let t_ms = 1000.0 + (i as f64) * 4.0;
        raw.push(TelemetrySample::Imu {
            t_ms,
            accel: [1.0, 0.0, 0.0],
            euler_deg: [0.0, 15.0, 0.0],
            raw_accel: Some([1.0, 0.0, 0.0]),
            linear_accel: Some([0.0, 1.0, 0.0]),
            raw_rotation_deg: Some([10.0, 45.0, -5.0]),
            adjusted_rotation_deg: Some([10.0, 15.0, -5.0]),
        });
    }
    let decimated = decimate_imu_samples(&raw, 33.0);
    assert!(
        decimated.len() <= 4,
        "expected <= 4 decimated samples, got {}",
        decimated.len()
    );
    assert!(decimated.len() >= 2);
    assert_eq!(decimated.last().unwrap().t_ms, 1096.0);
    for sample in &decimated {
        assert_ne!(sample.raw_rotation_deg, sample.adjusted_rotation_deg);
        assert_ne!(sample.raw_accel_mps2, sample.linear_accel_mps2);
    }
}

#[test]
fn build_info_exposes_non_empty_metadata() {
    let info = DangoFbtEngineSession::build_info();
    assert_eq!(info["name"], env!("DANGOFBT_APP_NAME"));
    assert!(!info["version"].as_str().unwrap_or_default().is_empty());
    assert!(!info["gitSha"].as_str().unwrap_or_default().is_empty());
    assert!(!info["buildTime"].as_str().unwrap_or_default().is_empty());
}

#[test]
fn autobone_status_json_serializes_ready_recording_and_failure_states() {
    use dangofbt_host::AutoBoneRecordingProgressSnapshot;
    use dangofbt_solver::{
        AutoBoneAppliedValues, AutoBoneBoneEstimate, AutoBoneProgress, AutoBoneReadiness,
        AutoBoneResult,
    };

    let readiness = AutoBoneReadiness {
        worker_available: true,
        has_head_position: true,
        has_head_rotation: true,
        has_torso: true,
        has_legs: true,
        busy_other_calibration: false,
        paused: false,
    };
    let rec_snap = AutoBoneStatusSnapshot {
        availability: AutoBoneAvailability::Available,
        phase: AutoBonePhase::Recording,
        readiness,
        job_id: Some(JobId(NonZeroU64::new(7).unwrap())),
        epoch: Some(ProfileEpoch(3)),
        recording: Some(AutoBoneRecordingProgressSnapshot {
            sub_phase: AutoBoneRecordingSubPhase::Moving,
            elapsed_secs: 33.5,
            total_secs: 40.0,
            progress_ratio: 0.8375,
            usable_frames: 400,
            hmd_excursion_m: 0.24,
            knee_excursion_deg: 36.0,
            torso_pitch_excursion_deg: 24.0,
            can_finish_early: true,
            preserve_user_height: true,
        }),
        processing: Some(AutoBoneProgress {
            step: 10,
            total_steps: 25,
            slide_rms_m: 0.015,
        }),
        result: None,
        failure: None,
    };
    let rec_json = autobone_status_json(&rec_snap);
    assert_eq!(rec_json["availability"], "available");
    assert_eq!(rec_json["phase"], "recording");
    assert_eq!(rec_json["jobId"], json!(7));
    assert_eq!(rec_json["epoch"], json!(3));
    assert_eq!(rec_json["readiness"]["isReady"], json!(true));
    assert_eq!(rec_json["recording"]["subPhase"], "moving");
    assert_eq!(rec_json["recording"]["cue"], "return");
    assert_eq!(rec_json["recording"]["cueSeconds"], 3);
    assert_eq!(rec_json["recording"]["canFinishEarly"], json!(true));

    let base = SkeletonProportions::DEFAULT;
    let applied = AutoBoneAppliedValues {
        neck: 0.11,
        upper_chest: 0.16,
        lower_chest: 0.14,
        upper_waist: 0.13,
        lower_waist: 0.12,
        hip: 0.15,
        hips_width: 0.27,
        upper_leg: 0.42,
        lower_leg: 0.41,
    };
    let mk = |bone_key, previous_metres, estimated_metres, support| AutoBoneBoneEstimate {
        bone_key,
        previous_metres,
        estimated_metres,
        support,
    };
    let ready_snap = AutoBoneStatusSnapshot {
        availability: AutoBoneAvailability::Available,
        phase: AutoBonePhase::Ready,
        readiness,
        job_id: Some(JobId(NonZeroU64::new(8).unwrap())),
        epoch: Some(ProfileEpoch(3)),
        recording: None,
        processing: None,
        result: Some(AutoBoneResult {
            initial_proportions: base,
            proposed_proportions: applied.apply_to(base),
            applied_values: applied,
            updated_eye_height: Some(1.6848),
            height_estimation_fallback: false,
            estimates: [
                mk("NECK", base.neck, applied.neck, BoneSupport::BandCoupled),
                mk(
                    "UPPER_CHEST",
                    base.upper_chest,
                    applied.upper_chest,
                    BoneSupport::BandCoupled,
                ),
                mk(
                    "LOWER_CHEST",
                    base.lower_chest,
                    applied.lower_chest,
                    BoneSupport::BandCoupled,
                ),
                mk(
                    "UPPER_WAIST",
                    base.upper_waist,
                    applied.upper_waist,
                    BoneSupport::BandCoupled,
                ),
                mk(
                    "LOWER_WAIST",
                    base.lower_waist,
                    applied.lower_waist,
                    BoneSupport::BandCoupled,
                ),
                mk("HIP", base.hip, applied.hip, BoneSupport::BandCoupled),
                mk(
                    "HIPS_WIDTH",
                    base.hips_width,
                    applied.hips_width,
                    BoneSupport::DataDriven,
                ),
                mk(
                    "UPPER_LEG",
                    base.upper_leg,
                    applied.upper_leg,
                    BoneSupport::DataDriven,
                ),
                mk(
                    "LOWER_LEG",
                    base.lower_leg,
                    applied.lower_leg,
                    BoneSupport::Clamped,
                ),
            ],
            ankle_slide_rms_before_m: 0.045,
            ankle_slide_rms_after_m: 0.011,
            ankle_slide_p90_after_m: 0.016,
            fk_slide_rms_before_m: 0.047,
            fk_slide_rms_after_m: 0.013,
            contact_uncertain: true,
            inlier_ratio_left: 0.96,
            inlier_ratio_right: 0.94,
            usable_frames: 680,
            total_frames: 710,
            spine_band_count: 3,
        }),
        failure: Some(AutoBoneFailure::InterruptedByReset),
    };
    let ready_json = autobone_status_json(&ready_snap);
    assert_eq!(ready_json["phase"], "ready");
    assert_eq!(ready_json["result"]["contactUncertain"], true);
    assert_eq!(ready_json["failure"], "InterruptedByReset");
    assert_eq!(
        ready_json["result"]["estimates"][6]["support"],
        "dataDriven"
    );
    assert_eq!(ready_json["result"]["estimates"][8]["support"], "clamped");
    let eye = ready_json["result"]["updatedEyeHeightMetres"]
        .as_f64()
        .unwrap();
    assert!((eye - 1.6848).abs() < 1e-4);
}

#[test]
fn linux_udev_rule_detection_checks_filename_and_slimenrf_vid_pid() {
    use super::ui_state::has_tracker_udev_rules_in_dirs;

    let dir = TestConfigDir::new();
    assert!(!has_tracker_udev_rules_in_dirs(&[dir.0.as_path()]));

    fs::write(
        dir.0.join("99-unrelated.rules"),
        r#"KERNEL=="hidraw*", ATTRS{idVendor}=="046d", MODE="0666""#,
    )
    .unwrap();
    assert!(!has_tracker_udev_rules_in_dirs(&[dir.0.as_path()]));

    fs::write(
        dir.0.join("99-custom.rules"),
        r#"KERNEL=="hidraw*", ATTRS{idVendor}=="1209", ATTRS{idProduct}=="7690", MODE="0666""#,
    )
    .unwrap();
    assert!(has_tracker_udev_rules_in_dirs(&[dir.0.as_path()]));

    let dir_glob = TestConfigDir::new();
    fs::write(
        dir_glob.0.join("99-custom.rules"),
        r#"KERNEL=="hidraw*", ATTRS{idVendor}=="1209", ATTRS{idProduct}=="769[0-3]", MODE="0666""#,
    )
    .unwrap();
    assert!(has_tracker_udev_rules_in_dirs(&[dir_glob.0.as_path()]));

    let dir_by_name = TestConfigDir::new();
    fs::write(dir_by_name.0.join("60-slimevr.rules"), "# slimevr").unwrap();
    assert!(has_tracker_udev_rules_in_dirs(&[dir_by_name.0.as_path()]));

    let dir_dango = TestConfigDir::new();
    fs::write(dir_dango.0.join("99-dangofbt.rules"), "# dangofbt").unwrap();
    assert!(has_tracker_udev_rules_in_dirs(&[dir_dango.0.as_path()]));

    let dir_dangovr = TestConfigDir::new();
    fs::write(dir_dangovr.0.join("99-dangovr.rules"), "# dangovr").unwrap();
    assert!(has_tracker_udev_rules_in_dirs(&[dir_dangovr.0.as_path()]));
}

#[test]
fn theme_preference_normalizes_legacy_themes_and_keeps_dango_themes() {
    use dangofbt_native_core::ui_prefs::normalized_preference;

    for (raw, expected) in [
        (json!("dango-dark"), "dango-dark"),
        (json!("chocolat-dark"), "chocolat-dark"),
        (json!("sakura-dark"), "sakura-dark"),
        (json!("matcha-dark"), "matcha-dark"),
        (json!("oled"), "oled"),
        (json!("hanami"), "hanami"),
        (json!("sakura-light"), "sakura-light"),
        (json!("matcha-light"), "matcha-light"),
        (json!("chocolat-light"), "chocolat-light"),
        (json!("daikazoku"), "daikazoku"),
        (json!("light"), "hanami"),
        (json!("trans"), "hanami"),
        (json!("slime"), "dango-dark"),
        (json!("space"), "dango-dark"),
        (json!("fox"), "dango-dark"),
        (json!(""), "dango-dark"),
        (JsonValue::Null, "dango-dark"),
    ] {
        assert_eq!(
            normalized_preference("themeId", raw.clone()),
            json!(expected),
            "themeId={raw:?}"
        );
    }
}

#[test]
fn custom_sound_chime_falls_back_to_legacy_mew_sound_and_clears_both() {
    let directory = TestConfigDir::new();
    let sounds_dir = directory.0.join("sounds");
    fs::create_dir_all(&sounds_dir).unwrap();
    let legacy_wav = b"RIFF\x24\x00\x00\x00WAVEfmt \x10\x00\x00\x00\x01\x00\x01\x00\x44\xAC\x00\x00\x88\x58\x01\x00\x02\x00\x10\x00data\x00\x00\x00\x00";
    let legacy_file = sounds_dir.join("mew-12345.wav");
    fs::write(&legacy_file, legacy_wav).unwrap();
    fs::write(
        directory.0.join("ui_preferences.json"),
        serde_json::to_vec(&json!({
            "customSounds": {
                "mew": {
                    "fileName": "bell.wav",
                    "storedFile": "mew-12345.wav"
                }
            }
        }))
        .unwrap(),
    )
    .unwrap();

    let mut session = directory.session();
    assert_eq!(
        session.get_preferences()["customSounds"]["chime"]["fileName"],
        json!("bell.wav")
    );
    assert_eq!(
        session.read_custom_sound("chime".into()).unwrap(),
        Some(legacy_wav.to_vec())
    );

    let cleared = session.clear_custom_sound("chime".into()).unwrap();
    assert!(cleared["customSounds"].get("chime").is_none());
    assert!(cleared["customSounds"].get("mew").is_none());
    assert!(!legacy_file.exists());
    assert_eq!(session.read_custom_sound("chime".into()).unwrap(), None);
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
#[test]
fn serial_json_enriches_dongles_by_usb_serial_and_serializes_system_events() {
    use std::collections::BTreeMap;

    use dangofbt_host::serial_console::{
        SerialConsoleSnapshot, SerialDeviceKind, SerialLineEntry, SerialLineKind, SerialPortInfo,
        SerialSystemEvent, WifiScanSnapshot,
    };

    use super::formatters::{SerialDeviceMatchIndex, serial_json};

    let mut matches = SerialDeviceMatchIndex::default();
    matches.dongles.insert(
        "AABBCC112233".into(),
        ("AABBCC112233".into(), Some("Living Room Dongle".into())),
    );
    matches
        .dongles
        .insert("DD44EE55FF66".into(), ("DD44EE55FF66".into(), None));

    let named = SerialPortInfo {
        id: "COM5".into(),
        label: "COM5 — SlimeNRF Receiver (VID:1209 PID:7690)".into(),
        vid: Some(0x1209),
        pid: Some(0x7690),
        serial_number: Some("aabbcc112233".into()),
        product: Some("Receiver SK".into()),
        kind: SerialDeviceKind::SlimeNrfReceiver,
        commands: vec!["get-info", "reboot"],
    };
    let unnamed = SerialPortInfo {
        id: "/dev/ttyACM0".into(),
        label: "Receiver SK — /dev/ttyACM0 (VID:1209 PID:7690)".into(),
        vid: Some(0x1209),
        pid: Some(0x7690),
        serial_number: Some("DD44EE55FF66".into()),
        product: Some("Receiver SK".into()),
        kind: SerialDeviceKind::SlimeNrfReceiver,
        commands: vec!["get-info"],
    };
    let offline = SerialPortInfo {
        id: "COM9".into(),
        label: "COM9 — SlimeNRF Tracker (VID:1209 PID:7692)".into(),
        vid: Some(0x1209),
        pid: Some(0x7692),
        serial_number: None,
        product: None,
        kind: SerialDeviceKind::SlimeNrfTracker,
        commands: vec!["get-info"],
    };

    let mut counts = BTreeMap::new();
    counts.insert("COM5".into(), 2);
    counts.insert("COM9".into(), 7);

    let mut ports = vec![named.clone(), unnamed];
    ports.extend(super::session_devices::console::discovered_ports(
        [" aabbcc112233 ", "", "aabbcc112233"].map(console_info),
    ));
    let snapshot = SerialConsoleSnapshot {
        ports,
        offline_logged_ports: vec![offline],
        port_log_counts: counts,
        selection: Some("COM5".into()),
        viewed_port: Some("COM5".into()),
        opened_port: Some(named),
        reconnecting: false,
        lines_revision: 4,
        line_count: 2,
        lines: vec![
            SerialLineEntry {
                id: 10,
                time_ms: 1_700_000_000_000,
                kind: SerialLineKind::System,
                text: "Connected to COM5 (115200 baud)".into(),
                event: Some(SerialSystemEvent::Connected {
                    port_id: "COM5".into(),
                    baud: 115200,
                }),
            },
            SerialLineEntry {
                id: 11,
                time_ms: 1_700_000_001_000,
                kind: SerialLineKind::Command,
                text: "> info".into(),
                event: None,
            },
        ],
        wifi_scan: WifiScanSnapshot::default(),
    };

    let wire = serial_json(snapshot, &matches);
    assert_eq!(wire["viewedPort"], "COM5");
    assert_eq!(wire["linesRevision"], json!(4.0));
    assert_eq!(wire["lineCount"], json!(2));
    assert_eq!(
        wire["ports"][0]["label"],
        "COM5 — SlimeNRF Receiver (VID:1209 PID:7690)"
    );
    assert_eq!(wire["ports"][0]["product"], "Receiver SK");
    assert_eq!(wire["ports"][0]["kind"], "slimenrf-receiver");
    assert_eq!(wire["ports"][0]["transport"], "cdc");
    assert_eq!(wire["openedPort"]["transport"], "cdc");
    assert_eq!(wire["openedPort"]["product"], "Receiver SK");
    assert_eq!(wire["offlineLoggedPorts"][0]["transport"], "cdc");
    assert_eq!(wire["offlineLoggedPorts"][0]["product"], JsonValue::Null);
    assert_eq!(wire["ports"].as_array().unwrap().len(), 3);
    let hid = &wire["ports"][2];
    assert_eq!(hid["transport"], "hidConsole");
    assert_eq!(hid["id"], "hid-console:aabbcc112233");
    assert_eq!(hid["label"], "SlimeNRF Receiver — aabbcc112233");
    assert_eq!(hid["product"], JsonValue::Null);
    assert_eq!(hid["serialNumber"], "aabbcc112233");
    assert_eq!(hid["matchedDongleId"], "AABBCC112233");
    assert_eq!(hid["matchedName"], "Living Room Dongle");
    assert_eq!(hid["kind"], "slimenrf-receiver");
    assert_eq!(hid["online"], json!(true));
    assert!(
        !hid["commands"]
            .as_array()
            .unwrap()
            .iter()
            .any(|cmd| cmd == "wifi-scan")
    );
    assert_eq!(wire["ports"][0]["matchedDongleId"], "AABBCC112233");
    assert_eq!(wire["ports"][0]["matchedName"], "Living Room Dongle");
    assert_eq!(wire["ports"][0]["online"], json!(true));
    assert_eq!(wire["ports"][0]["logCount"], json!(2));
    assert_eq!(
        wire["ports"][1]["label"],
        "Receiver SK — /dev/ttyACM0 (VID:1209 PID:7690)"
    );
    assert_eq!(wire["ports"][1]["product"], "Receiver SK");
    assert_eq!(wire["ports"][1]["matchedDongleId"], "DD44EE55FF66");
    assert_eq!(wire["ports"][1]["matchedName"], JsonValue::Null);
    assert_eq!(wire["offlineLoggedPorts"][0]["id"], "COM9");
    assert_eq!(wire["offlineLoggedPorts"][0]["online"], json!(false));
    assert_eq!(wire["offlineLoggedPorts"][0]["logCount"], json!(7));
    assert_eq!(wire["lines"][0]["kind"], "system");
    assert_eq!(wire["lines"][0]["systemEvent"]["code"], "connected");
    assert_eq!(wire["lines"][0]["systemEvent"]["portId"], "COM5");
    assert_eq!(wire["lines"][0]["systemEvent"]["baud"], json!(115200));
    assert_eq!(wire["lines"][1]["kind"], "command");
    assert_eq!(wire["lines"][1]["systemEvent"], JsonValue::Null);
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
#[test]
fn hid_console_routes_only_receiver_commands_and_single_raw_lines() {
    use super::session_devices::console::{command_line, hid_serial};

    assert_eq!(hid_serial("COM5"), None);
    assert_eq!(hid_serial("/dev/ttyACM0"), None);
    assert_eq!(hid_serial("hid-console:RX1"), Some("RX1"));
    assert_eq!(command_line("get-info", false, 4).unwrap(), "info");
    assert_eq!(command_line("clear-pairing", false, 5).unwrap(), "clear");
    assert!(command_line("wifi-scan", false, 127).is_err());
    assert!(command_line("reboot", false, 5).is_err());
    assert_eq!(command_line("info\r\n", true, 4).unwrap(), "info");
    assert!(command_line("info\nreboot", true, 127).is_err());
    assert!(command_line("info", true, 0).is_err());
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
fn console_info(serial: &str) -> dangofbt_host::HidConsoleInfo {
    dangofbt_host::HidConsoleInfo {
        serial: Some(serial.into()),
        product: None,
        vid: 0x4e76,
        pid: 0xd201,
        interface_number: 2,
        path: Default::default(),
    }
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
#[test]
fn hid_console_status_counts_offline_lines_without_returning_the_history() {
    use dangofbt_host::serial_console::{SerialConsoleSnapshot, SerialSystemEvent};

    use super::session_devices::console::Cache;

    let mut cache = Cache::default();
    let ports = super::session_devices::console::discovered_ports([console_info("RX1")]);
    assert_eq!(ports[0].vid.zip(ports[0].pid), Some((0x4e76, 0xd201)));
    cache.set_ports(ports);
    cache.event("RX1", SerialSystemEvent::Disconnected);
    cache.set_ports(vec![]);
    cache.event("RX2", SerialSystemEvent::PausedForTool);
    let mut status = SerialConsoleSnapshot {
        viewed_port: Some("hid-console:RX2".into()),
        ..Default::default()
    };
    let mut foreground = status.clone();
    cache.merge(&mut status, false);
    assert_eq!(status.line_count, 1);
    assert!(status.lines.is_empty());
    assert_eq!(status.port_log_counts["hid-console:RX1"], 1);
    assert_eq!(status.offline_logged_ports[1].id, "hid-console:RX2");
    let first = &status.offline_logged_ports[0];
    assert_eq!(first.vid.zip(first.pid), Some((0x4e76, 0xd201)));
    assert_eq!(status.offline_logged_ports[1].vid, None);
    assert_eq!(status.offline_logged_ports[1].pid, None);
    cache.merge(&mut foreground, true);
    assert_eq!(foreground.lines.len(), 1);
    assert_eq!(
        foreground.lines[0].event,
        Some(SerialSystemEvent::PausedForTool)
    );
}
