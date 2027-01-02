//! In-process tracking runtime, transport bridges, and headless server.

#![cfg_attr(not(windows), deny(unsafe_code))]

#[cfg(feature = "bvh")]
mod bridges;
#[cfg(feature = "config-import")]
pub mod config_import;
pub mod config_migration;
#[cfg(feature = "discord-rpc")]
pub mod discord_rpc;
#[cfg(feature = "gamepad")]
pub mod gamepad;
mod runtime;
mod step_recording;

#[cfg(feature = "bridge-osc")]
pub use dangofbt_bridge_osc::{
    VrcAvatarMeasurementType, VrcConfigValues, VrcSpineMode, VrcTrackerModel, VrcWarningKind,
    VrcWarningReport, VrcWarningValue, vrc_warnings, vrchat_trial,
};
#[cfg(all(windows, feature = "bridge-solarxr-ipc"))]
#[doc(hidden)]
pub use dangofbt_bridge_solarxr::{WinUnixStream, connect_desktop_ipc};
#[cfg(feature = "bridge-solarxr-ipc")]
pub use dangofbt_bridge_solarxr::{desktop_ipc_compat_socket_path, desktop_ipc_socket_path};
#[cfg(all(feature = "dev-tools", feature = "serial"))]
pub use dangofbt_device_tools::RawCdcPort;
#[cfg(all(feature = "device-mgmt", feature = "serial"))]
pub use dangofbt_device_tools::ReceiverConsole;
#[cfg(feature = "serial")]
pub use dangofbt_device_tools::serial_console;
#[cfg(feature = "device-mgmt")]
pub use dangofbt_device_tools::{
    ActivationReceipt, DeviceManagementHub, DirectConsole, DirectTracker, EsbTarget, EsbUpdate,
    EspWifiProvider, FirmwareLookup, OtaChannel, OverviewReader, SlimeNrfCalibrationEngine,
    SlimeNrfProvider, calibration, device_mgmt, esb_ota,
};
#[cfg(feature = "remote-firmware")]
pub use dangofbt_device_tools::{Artifact, DownloadedFile, SourceChannel, Version, remote_sources};
#[cfg(feature = "dev-tools")]
pub use dangofbt_device_tools::{
    AxisStatistics, Gyro, GyroMode, HidLogPacket, HidLogRow, HidLogService, HidLogSnapshot,
    RawCaptureControl, RawCapturePreview, RawCaptureSession, RawCaptureSummary, RawCaptureTarget,
    RawCdcTransport, RawPreviewPoint, RawTrackPreview, ReplayParams, ThermalAxisSnapshot,
    ThermalDump, ThermalDumpAnalysisSnapshot, ThermalDumpError, TrackIdentity, VqfChartPoint,
    VqfDrift, VqfReplaySession, VqfReplaySnapshot, VqfSettings, VqfTrack, dev_tools, presets,
    thermal_dump_service,
};
#[cfg(any(
    feature = "device-mgmt",
    feature = "device-uf2",
    feature = "device-opendfu",
    feature = "remote-firmware"
))]
pub use dangofbt_device_tools::{
    BoardCatalog, BoardTarget, EsbOtaKind, OpenDfuTarget, UnifiedFirmwareHub, UnifiedFirmwareJob,
    board_catalog, firmware,
};
#[cfg(feature = "device-uf2")]
pub use dangofbt_device_tools::{DfuTarget, Uf2BatchController, Uf2Image, Uf2Volume, uf2};
#[cfg(feature = "device-ota")]
pub use dangofbt_device_tools::{
    FirmwareJobSnapshot, FirmwareManager, FirmwareOtaTarget, FirmwareTargetInfo,
    FirmwareTargetMethod, FirmwareTransferStage, StagedFirmwareImage, esp_ota, firmware_manager,
};
#[cfg(feature = "device-opendfu")]
pub use dangofbt_device_tools::{OpenDfuPort, opendfu};
pub use dangofbt_engine::{
    ACTIVE_TICK, AutoBonePhase, AutoBoneRecordingProgressSnapshot, AutoBoneStatusSnapshot,
    CHECKLIST_STANDABLE_INSTALLED_BIT, CHECKLIST_STEAMVR_DISCONNECTED_BIT,
    CalibrationStatusSnapshot, ChecklistSnapshot, ConnectionEventReason, ConnectionEventSnapshot,
    ConnectionHealthSnapshot, IDLE_TICK, ImportedConfigPayload, MAX_CONNECTION_EVENTS,
    OverviewCadence, StepSwapStatus, TrackerConnectionHealth,
};
pub use dangofbt_host_core::{
    BindingsProviderCommand, BindingsProviderHealth, BindingsProviderState, BvhRecordingStatus,
    CommandTicket, CoreHandle, DiscoveredOscQueryTarget, DriverFallbackHandStatus,
    DriverFallbackStatusSnapshot, EgressBridge, EgressContext, HostOptions, IngressContext,
    IngressError, IngressPort, IngressTransport, LogEntry, LogFileInfo, LogLevel, MergedLogEntry,
    OverviewSubscription, PendingWifiDevice, ServerLogBuffer, StartupError, StartupStage,
    TelemetrySample, TelemetryTopic, TopologySubscription, TopologyUpdate, TrackerRadioSample,
    VmcStatusSnapshot, VrchatOscStatusSnapshot, VrchatOscTrackingDataState, WIFI_DISCOVERY_WINDOW,
    brand, export_log_bundle, external_logs_fingerprint, format_utc_filename_stamp,
    install_local_crash_hook, list_external_log_files, list_log_files, merge_logs_chronologically,
    network_profile, parse_log_timestamp_ns, read_log_file_full, read_log_file_tail,
    read_log_file_tail_since, recording, server_logs, write_crash_report,
};
#[cfg(any(
    feature = "device-mgmt",
    feature = "device-uf2",
    feature = "device-opendfu",
    feature = "remote-firmware"
))]
pub use dangofbt_host_core::{
    BootloaderDeviceKind, CalibrationEvidence, CalibrationResetScope, CalibrationSessionSnapshot,
    CalibrationStage, CapabilityAvailability, ChannelCapability, ChannelScope,
    ChannelStateSnapshot, ChannelSupport, CustomCommandLease, DeviceAction, DeviceActionError,
    DeviceActionOutcome, DeviceLeaseGuard, DeviceManagementProvider, DeviceManagementSnapshot,
    DeviceOperation, DeviceOperationCoordinator, DfuSupport, FirmwareCandidateSnapshot,
    FirmwareJobState, FirmwareMethod, FirmwareTarget, FirmwareUpdateKind, FirmwareUpdateProvider,
    FrozenTrackerTarget, ManagedDeviceId, PairedTrackerNotice, PairingCapability,
    PairingSessionSnapshot, ProtocolFamily, ReceiverAction, ReceiverActions, ReceiverCapabilities,
    ReceiverManagementSnapshot, ReceiverUpdateSupport, RemoteTrackerCommands, RssiChannelSample,
    RssiScanSnapshot, SensorAxis, SensorCalibrationKind, SensorCalibrationProvider, TcalSetting,
    TrackerAction, TrackerCalibrations, TrackerCapabilities, TrackerDebugSupport, TrackerDfuMode,
    TrackerLinkKind, TrackerManagementSnapshot, TrackerPower, TrackerResets, TrackerUpdateSupport,
    UntrackedDeviceSnapshot,
};
#[cfg(any(
    feature = "transport-slimenrf-legacy",
    feature = "transport-slimenrf-v3"
))]
pub use dangofbt_protocol::{
    FirmwareInfo, hid_cmd,
    hid_cmd::{
        AckPayload, HidCmdAck, HidCmdStatus, HidCommand, ReceiverTarget, RfChannel, TrackerSlot,
    },
    hid_ota,
};
#[cfg(all(feature = "steamvr", any(target_os = "linux", windows)))]
pub use dangofbt_steamvr::configure_application_autolaunch;
#[cfg(feature = "steamvr")]
pub use dangofbt_steamvr::{bindings_provider, steamvr_driver, steamvr_status};
#[cfg(feature = "transport-hid-forward")]
pub use dangofbt_transport_hid_forward as hid_forward;
#[cfg(any(
    feature = "transport-slimenrf-legacy",
    feature = "transport-slimenrf-v3"
))]
pub use dangofbt_transport_slimenrf::{
    CommandReply, HidConsoleLine, HidConsoleLineKind, HidConsoleLogLevel, HidConsoleManager,
    HidConsoleSession, HidConsoleSessionState, HidConsoleSnapshot, HidConsoleTrace,
    HidConsoleTransport, HidLogBus, HidLogCategory, HidLogDirection, HidLogEntry, HidLogInterface,
    HidLogQuery, HidLogSource, HidLogStats, HidLogSummary, HidServerSource, HidTap, OtaLease,
    PairedSlotInfo, RawHidCaptureInfo, RawHidReader, RawHidTransport, ReceiverControlError,
    ReceiverControlRoutes, ReceiverControlSnapshot, TrackerEvent, hid_console, hid_log,
    hid_receiver,
};
#[cfg(all(
    feature = "hid",
    any(
        feature = "transport-slimenrf-legacy",
        feature = "transport-slimenrf-v3"
    )
))]
pub use dangofbt_transport_slimenrf::{
    HidApiConsoleTransport, HidApiRawTransport, HidConsoleInfo, enumerate_slimenrf_hid_consoles,
    enumerate_slimenrf_raw_hid, hid_hardware,
};

#[cfg(feature = "config-import")]
pub use config_import::{
    DiscoveredOfficialConfig, OfficialImportMode, OfficialImportResult,
    apply_official_config_bundle, discover_official_configs, discover_official_configs_in_dirs,
    import_official_config_from_path, import_official_config_from_str, load_official_config_path,
};
pub use config_migration::{MIGRATION_MARKER_FILE, MigrationOutcome, migrate_legacy_config_dir};
#[cfg(feature = "discord-rpc")]
pub use discord_rpc::{DANGOFBT_DISCORD_CLIENT_ID_ENV, DiscordActivity, DiscordPresenceClient};
#[cfg(feature = "gamepad")]
pub use gamepad::{GamepadAction, GamepadPoller, GamepadStateMachine, RawGamepadSnapshot};
pub use runtime::{EngineHandle, PersistenceLockGuard, RunningServer, ServerBuilder};

#[cfg(all(test, feature = "device-mgmt"))]
mod device_service_tests {
    use std::io;
    use std::time::Duration;

    use dangofbt_protocol::hid_console::ConsoleControlOp;

    use super::{
        DeviceAction, DeviceActionError, DeviceActionOutcome, DeviceManagementProvider,
        DeviceManagementSnapshot, DeviceOperationCoordinator, HidConsoleLogLevel,
        HidConsoleTransport, HidLogDirection, HidLogInterface, HostOptions, RunningServer,
        UntrackedDeviceSnapshot,
    };

    struct TestVolume;

    impl DeviceManagementProvider for TestVolume {
        fn name(&self) -> &str {
            "test-volume"
        }

        fn inspect(&self) -> Result<DeviceManagementSnapshot, DeviceActionError> {
            Ok(DeviceManagementSnapshot {
                untracked_devices: vec![UntrackedDeviceSnapshot::Uf2Volume {
                    volume_identity: self.name().into(),
                    board_id: None,
                }],
                ..Default::default()
            })
        }

        fn execute(
            &self,
            _: &DeviceOperationCoordinator,
            _: DeviceAction,
        ) -> Result<DeviceActionOutcome, DeviceActionError> {
            Err(DeviceActionError::Unsupported)
        }
    }

    struct Console(Option<[u8; 64]>);

    impl HidConsoleTransport for Console {
        fn serial_number(&self) -> Option<&str> {
            Some("rx1")
        }

        fn read_report(&mut self, buf: &mut [u8; 64], timeout: Duration) -> io::Result<usize> {
            if let Some(ack) = self.0.take() {
                *buf = ack;
                return Ok(64);
            }
            std::thread::sleep(timeout);
            Ok(0)
        }

        fn write_report(&mut self, buf: &[u8; 64]) -> io::Result<usize> {
            let op = ConsoleControlOp::try_from(buf[4]).unwrap();
            let subscribed = u8::from(op == ConsoleControlOp::Subscribe);
            let mut ack = [0; 64];
            ack[..8].copy_from_slice(&[0x11, buf[1], 0, 24, 0x11, buf[4], 1, 1 + subscribed]);
            ack[8..14].copy_from_slice(&[15, 0, 127, 0, 0x98, 0x3a]);
            ack[16] = subscribed;
            self.0 = Some(ack);
            Ok(64)
        }
    }

    #[cfg(feature = "dev-tools")]
    fn start_capture(handle: &super::EngineHandle, path: &std::path::Path) {
        use super::{
            HidCmdStatus, HidCommand, PairedSlotInfo, RawCaptureControl, RawCaptureSession,
            RawCaptureTarget, RawHidTransport, ReceiverControlError, TrackerSlot,
        };

        struct Receiver;

        impl RawCaptureControl for Receiver {
            fn paired(&self, _: &str) -> Result<Vec<PairedSlotInfo>, ReceiverControlError> {
                Ok(vec![PairedSlotInfo {
                    slot: 1,
                    rf_addr: [1; 6],
                }])
            }

            fn command(
                &self,
                _: &str,
                _: HidCommand,
            ) -> Result<HidCmdStatus, ReceiverControlError> {
                Ok(HidCmdStatus::Ok)
            }
        }

        impl RawHidTransport for Receiver {
            fn serial_number(&self) -> Option<&str> {
                Some("rx1")
            }

            fn read_report(&mut self, _: &mut [u8; 64], timeout: Duration) -> io::Result<usize> {
                std::thread::sleep(timeout);
                Ok(0)
            }
        }

        let coordinator = handle.device_management().coordinator();
        let session = RawCaptureSession::start_hid(
            coordinator,
            std::sync::Arc::new(Receiver),
            "rx1",
            RawCaptureTarget::Single(TrackerSlot::new(1).unwrap()),
            path,
            || Ok(Receiver),
        )
        .expect("start raw capture");
        *handle.raw_capture().lock().unwrap() = Some(session);
        assert!(
            coordinator
                .try_acquire_receiver("rx1", super::DeviceOperation::Pairing)
                .is_err()
        );
    }

    #[test]
    fn registered_devices_are_visible_and_shutdown_stops_services_with_a_live_handle() {
        let dir = std::env::temp_dir().join(format!("dangofbt-devices-{}", std::process::id()));
        std::fs::create_dir(&dir).expect("create isolated config directory");
        let server = RunningServer::builder(HostOptions {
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
        .with_device_provider(Box::new(TestVolume))
        .start()
        .expect("start server with device provider");
        let handle = server.handle();
        let inventory = handle.device_management().inspect_all();
        assert!(inventory.untracked_devices.iter().any(|device| matches!(
            device,
            UntrackedDeviceSnapshot::Uf2Volume { volume_identity, .. }
                if volume_identity.as_ref() == "test-volume"
        )));
        assert!(!handle.has_active_firmware_jobs());

        #[cfg(feature = "dev-tools")]
        {
            use super::VqfReplaySession;

            start_capture(&handle, &dir.join("session.slimecap"));

            let mut log = handle.hid_log_service().lock().expect("lock HID log");
            log.start_recording(&dir.join("session.hidlog"))
                .expect("start HID recording");
            assert!(log.snapshot(Default::default()).recording);
            let fixture = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../dangofbt-slimenrf-recording/src/capture/fixtures/decimated_excerpt.csv");
            *handle.vqf_replay().lock().expect("lock replay") =
                Some(VqfReplaySession::open(&fixture).expect("open replay"));
        }

        #[cfg(not(feature = "dev-tools"))]
        let _ = handle.hid_log_bus().query(Default::default());

        handle
            .open_hid_console_transport(Console(None), HidConsoleLogLevel::All)
            .unwrap();
        assert!(
            server
                .handle()
                .hid_console_manager()
                .snapshot("rx1")
                .is_some()
        );
        server.shutdown().expect("shut down device services");
        assert!(!handle.has_active_firmware_jobs());
        assert!(handle.hid_console_manager().snapshot("rx1").is_none());
        let entries = handle.hid_log_bus().query(Default::default());
        assert!(
            entries
                .iter()
                .any(|entry| entry.direction == HidLogDirection::In)
        );
        let release = entries.last().expect("console unsubscribe");
        assert_eq!(release.source.interface(), HidLogInterface::Console);
        assert_eq!(release.source.receiver_serial(), Some("rx1"));
        assert_eq!(release.direction, HidLogDirection::Out);
        assert_eq!(release.bytes[4], u8::from(ConsoleControlOp::Unsubscribe));
        #[cfg(feature = "dev-tools")]
        {
            let log = handle.hid_log_service().lock().expect("lock HID log");
            assert!(!log.snapshot(Default::default()).recording);
            assert!(handle.vqf_replay().lock().expect("lock replay").is_none());
            assert!(handle.raw_capture().lock().unwrap().is_none());
            assert!(
                handle
                    .device_management()
                    .coordinator()
                    .try_acquire_receiver("rx1", super::DeviceOperation::Pairing)
                    .is_ok()
            );
        }
        drop(handle);
        std::fs::remove_dir_all(dir).expect("remove isolated config directory");
    }
}
