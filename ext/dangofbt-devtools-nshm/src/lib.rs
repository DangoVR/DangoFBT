//! Native Shell developer raw tools module for DangoFBT.
//!
//! Exports [`DevToolsSession`] covering HID packet log inspection/recording, raw HID/CDC sensor
//! capture, and offline VQF filter replay. Compiles on all targets with desktop-only backends
//! gated out on mobile.

#[cfg(not(any(target_os = "android", target_os = "ios")))]
mod desktop;

#[cfg(not(any(target_os = "android", target_os = "ios")))]
use std::path::Path;

#[cfg(not(any(target_os = "android", target_os = "ios")))]
use dangofbt_host::VqfReplaySession;
use nsh_core::JsonValue;
use nsh_core::element::{Instance, Registry, class, native_module};

#[cfg(not(any(target_os = "android", target_os = "ios")))]
use self::desktop::{
    HidLogFilter, RawCaptureSource, RawTarget, capture_stop_error, input, lock, open_recording,
    output, sources, with_engine, with_replay,
};

/// Native Shell import specifier for the developer raw tools module.
pub const MODULE_SPECIFIER: &str = "dangofbt-devtools-nshm";

#[cfg(any(target_os = "android", target_os = "ios"))]
const UNSUPPORTED_MESSAGE: &str = "Developer raw tools are only supported on desktop";

/// Registers the `dangofbt-devtools-nshm` exports used by TSX.
#[native_module("dangofbt-devtools-nshm")]
fn native(registry: &mut Registry) {
    registry.class::<DevToolsSession>();
}

/// Session handle exposing HID log queries, raw sensor capture, and offline VQF replay.
#[derive(Debug, Default)]
#[class]
pub struct DevToolsSession;

#[class]
impl DevToolsSession {
    /// Creates a developer tools session attached to the running DangoFBT host.
    pub fn new() -> Self {
        Self
    }

    /// Reads the requested window of HID log entries.
    pub async fn query_hid_log(
        this: Instance<Self>,
        filter: JsonValue,
    ) -> Result<JsonValue, String> {
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        {
            with_engine(this, move |engine| {
                let filter: HidLogFilter = input(filter)?;
                let page = lock(engine.hid_log_service())?.snapshot(filter.query());
                output(page)
            })
            .await
        }
        #[cfg(any(target_os = "android", target_os = "ios"))]
        {
            let _ = (this, filter);
            Err(UNSUPPORTED_MESSAGE.into())
        }
    }

    /// Writes recent HID log entries to disk.
    pub async fn export_hid_log_recent(
        this: Instance<Self>,
        path: String,
    ) -> Result<JsonValue, String> {
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        {
            with_engine(this, move |engine| {
                output(
                    lock(engine.hid_log_service())?
                        .export_recent(Path::new(&path))
                        .map_err(|e| e.to_string())?,
                )
            })
            .await
        }
        #[cfg(any(target_os = "android", target_os = "ios"))]
        {
            let _ = (this, path);
            Err(UNSUPPORTED_MESSAGE.into())
        }
    }

    /// Streams the HID log directly to a file.
    pub async fn start_hid_log_recording(this: Instance<Self>, path: String) -> Result<(), String> {
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        {
            with_engine(this, move |engine| {
                lock(engine.hid_log_service())?
                    .start_recording(Path::new(&path))
                    .map_err(|e| e.to_string())
            })
            .await
        }
        #[cfg(any(target_os = "android", target_os = "ios"))]
        {
            let _ = (this, path);
            Err(UNSUPPORTED_MESSAGE.into())
        }
    }

    /// Finishes the log file and returns recording statistics.
    pub async fn stop_hid_log_recording(this: Instance<Self>) -> Result<JsonValue, String> {
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        {
            with_engine(this, |engine| {
                output(
                    lock(engine.hid_log_service())?
                        .stop_recording()
                        .map_err(|e| e.to_string())?,
                )
            })
            .await
        }
        #[cfg(any(target_os = "android", target_os = "ios"))]
        {
            let _ = this;
            Err(UNSUPPORTED_MESSAGE.into())
        }
    }

    /// Lists receiver interfaces for raw sensor capture.
    pub async fn list_raw_capture_sources(this: Instance<Self>) -> Result<JsonValue, String> {
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        {
            with_engine(this, |engine| output(sources(engine)?)).await
        }
        #[cfg(any(target_os = "android", target_os = "ios"))]
        {
            let _ = this;
            Err(UNSUPPORTED_MESSAGE.into())
        }
    }

    /// Records raw samples natively for a selected receiver and target.
    pub async fn start_raw_capture(
        this: Instance<Self>,
        source: JsonValue,
        target: JsonValue,
        path: String,
    ) -> Result<JsonValue, String> {
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        {
            with_engine(this, move |engine| {
                let source: RawCaptureSource = input(source)?;
                let target: RawTarget = input(target)?;
                let mut capture = lock(engine.raw_capture())?;
                if capture.is_some() {
                    return Err("Raw capture already in progress".into());
                }
                let session = source.start(engine, target.try_into()?, Path::new(&path))?;
                let preview = capture.insert(session).preview();
                drop(capture);
                output(preview)
            })
            .await
        }
        #[cfg(any(target_os = "android", target_os = "ios"))]
        {
            let _ = (this, source, target, path);
            Err(UNSUPPORTED_MESSAGE.into())
        }
    }

    /// Reads raw capture statistics.
    pub async fn poll_raw_capture(this: Instance<Self>) -> Result<JsonValue, String> {
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        {
            with_engine(this, |engine| {
                let preview = lock(engine.raw_capture())?
                    .as_ref()
                    .ok_or("No active raw capture")?
                    .preview();
                output(preview)
            })
            .await
        }
        #[cfg(any(target_os = "android", target_os = "ios"))]
        {
            let _ = this;
            Err(UNSUPPORTED_MESSAGE.into())
        }
    }

    /// Stops capture and finalizes the recording.
    pub async fn stop_raw_capture(this: Instance<Self>) -> Result<JsonValue, String> {
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        {
            with_engine(this, |engine| {
                let mut capture = lock(engine.raw_capture())?;
                let session = capture.take().ok_or("No active raw capture")?;
                output(session.stop().map_err(capture_stop_error)?)
            })
            .await
        }
        #[cfg(any(target_os = "android", target_os = "ios"))]
        {
            let _ = this;
            Err(UNSUPPORTED_MESSAGE.into())
        }
    }

    /// Loads a recording for offline VQF replay.
    pub async fn load_vqf_recording(
        this: Instance<Self>,
        path: String,
    ) -> Result<JsonValue, String> {
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        {
            with_engine(this, move |engine| {
                let mut replay = lock(engine.vqf_replay())?;
                let session = open_recording(
                    replay.as_mut().map(VqfReplaySession::snapshot),
                    Path::new(&path),
                )?;
                output(replay.insert(session).snapshot())
            })
            .await
        }
        #[cfg(any(target_os = "android", target_os = "ios"))]
        {
            let _ = (this, path);
            Err(UNSUPPORTED_MESSAGE.into())
        }
    }

    /// Reads replay status and the selected track.
    pub async fn poll_vqf_replay(this: Instance<Self>) -> Result<JsonValue, String> {
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        {
            with_replay(this, |session| output(session.snapshot())).await
        }
        #[cfg(any(target_os = "android", target_os = "ios"))]
        {
            let _ = this;
            Err(UNSUPPORTED_MESSAGE.into())
        }
    }

    /// Selects a recorded track by index.
    pub async fn select_vqf_track(this: Instance<Self>, index: u32) -> Result<JsonValue, String> {
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        {
            with_replay(this, move |session| {
                session.select_track(index as usize)?;
                output(session.snapshot())
            })
            .await
        }
        #[cfg(any(target_os = "android", target_os = "ios"))]
        {
            let _ = (this, index);
            Err(UNSUPPORTED_MESSAGE.into())
        }
    }

    /// Recomputes the selected track with the supplied filter settings.
    pub async fn update_vqf_settings(
        this: Instance<Self>,
        settings: JsonValue,
    ) -> Result<JsonValue, String> {
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        {
            with_replay(this, move |session| {
                session.set_settings(input(settings)?)?;
                output(session.snapshot())
            })
            .await
        }
        #[cfg(any(target_os = "android", target_os = "ios"))]
        {
            let _ = (this, settings);
            Err(UNSUPPORTED_MESSAGE.into())
        }
    }

    /// Returns a bounded sample of the replay chart.
    pub async fn vqf_chart_points(
        this: Instance<Self>,
        max_points: u32,
    ) -> Result<JsonValue, String> {
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        {
            with_replay(this, move |session| {
                output(session.chart(max_points as usize)?)
            })
            .await
        }
        #[cfg(any(target_os = "android", target_os = "ios"))]
        {
            let _ = (this, max_points);
            Err(UNSUPPORTED_MESSAGE.into())
        }
    }

    /// Measures drift between optional sample indices.
    pub async fn vqf_drift(
        this: Instance<Self>,
        a: Option<u32>,
        b: Option<u32>,
    ) -> Result<JsonValue, String> {
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        {
            with_replay(this, move |session| {
                let drift = match (a, b) {
                    (None, None) => session.auto_ab()?,
                    (Some(a), Some(b)) => session.interval(a as usize, b as usize)?,
                    _ => return Err("Specify both VQF drift endpoints or neither".into()),
                };
                output(drift)
            })
            .await
        }
        #[cfg(any(target_os = "android", target_os = "ios"))]
        {
            let _ = (this, a, b);
            Err(UNSUPPORTED_MESSAGE.into())
        }
    }

    /// Imports a VQF settings preset.
    pub async fn import_vqf_preset(
        this: Instance<Self>,
        path: String,
    ) -> Result<JsonValue, String> {
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        {
            with_replay(this, move |session| {
                session.import_yaml(Path::new(&path))?;
                output(session.snapshot())
            })
            .await
        }
        #[cfg(any(target_os = "android", target_os = "ios"))]
        {
            let _ = (this, path);
            Err(UNSUPPORTED_MESSAGE.into())
        }
    }

    /// Saves the current VQF settings.
    pub async fn export_vqf_preset(this: Instance<Self>, path: String) -> Result<(), String> {
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        {
            with_replay(this, move |session| session.export_yaml(Path::new(&path))).await
        }
        #[cfg(any(target_os = "android", target_os = "ios"))]
        {
            let _ = (this, path);
            Err(UNSUPPORTED_MESSAGE.into())
        }
    }

    /// Exports the VQF replay as a ZIP archive.
    pub async fn export_vqf_zip(this: Instance<Self>, path: String) -> Result<(), String> {
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        {
            with_replay(this, move |session| {
                session.export_csv_zip(Path::new(&path))
            })
            .await
        }
        #[cfg(any(target_os = "android", target_os = "ios"))]
        {
            let _ = (this, path);
            Err(UNSUPPORTED_MESSAGE.into())
        }
    }
}

#[cfg(all(test, not(any(target_os = "android", target_os = "ios"))))]
mod tests {
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::sync::Arc;
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::task::{Context, Poll, Waker};

    use dangofbt_host::{
        HidLogBus, HidLogCategory, HidLogDirection, HidLogService, HidLogSource, RawCaptureTarget,
        VqfReplaySession, VqfSettings,
    };
    use nsh_core::element::Instance;
    use serde_json::json;

    use crate::DevToolsSession;
    use crate::desktop::{
        HidLogFilter, RawCaptureSource, RawTarget, capture_stop_error, input, open_recording,
        output, raw_route_serial, read_error,
    };

    struct TempDir(PathBuf);

    impl TempDir {
        fn new() -> Self {
            static COUNTER: AtomicU64 = AtomicU64::new(0);
            let dir = std::env::temp_dir().join(format!(
                "dangofbt-devtools-nshm-{}-{}",
                std::process::id(),
                COUNTER.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir_all(&dir).expect("create temp test dir");
            Self(dir)
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn recording_path() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join(
            "../../crates/dangofbt-slimenrf-recording/src/capture/fixtures/decimated_excerpt.csv",
        )
    }

    #[test]
    fn poll_vqf_replay_reports_a_detached_engine() {
        let session = Instance::new(DevToolsSession::new());
        let future = DevToolsSession::poll_vqf_replay(session);
        assert_eq!(
            std::pin::pin!(future).poll(&mut Context::from_waker(Waker::noop())),
            Poll::Ready(Err("engine not attached".into()))
        );
    }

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
        let mut raw_input = json!({
            "receiverSerial": "rx", "trackerSlot": 2, "category": "pose",
            "direction": "in", "afterSeq": 0, "limit": 5
        });
        let filter: HidLogFilter = input(raw_input.clone()).unwrap();
        assert_eq!(output(&filter).unwrap(), raw_input);
        let page = output(service.snapshot(filter.query())).unwrap();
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

        raw_input["category"] = json!("commandAck");
        raw_input["direction"] = json!(null);
        let filter: HidLogFilter = input(raw_input.clone()).unwrap();
        assert_eq!(filter.query().category, Some(HidLogCategory::CommandAck));
        assert_eq!(output(filter).unwrap(), raw_input);
        raw_input["category"] = json!("command_ack");
        assert!(input::<HidLogFilter>(raw_input).is_err());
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
            let parsed: RawCaptureSource = input(source.clone()).unwrap();
            assert_eq!(output(parsed).unwrap(), source);
        }
        for raw_target in [json!({"single":2}), json!({"allPaired":{"rateHz":100}})] {
            let target: RawTarget = input(raw_target.clone()).unwrap();
            assert_eq!(output(&target).unwrap(), raw_target);
            match RawCaptureTarget::try_from(target).unwrap() {
                RawCaptureTarget::Single(slot) => assert_eq!(raw_target["single"], slot.get()),
                RawCaptureTarget::AllPaired { rate_hz } => {
                    assert_eq!(raw_target["allPaired"]["rateHz"], rate_hz);
                }
            }
        }
        let invalid: RawTarget = input(json!({"single":255})).unwrap();
        assert!(RawCaptureTarget::try_from(invalid).is_err());
        assert!(input::<RawTarget>(json!({"allPaired":{"rate_hz":100}})).is_err());
    }

    #[test]
    fn vqf_recording_replacement_waits_for_zip_export() {
        let path = recording_path();
        let mut replay = open_recording(None, &path).unwrap();
        replay.wait().unwrap();
        let directory = TempDir::new();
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
        let mut settings = output(replay.settings()).unwrap();
        settings["gyroMode"] = json!("bias");
        settings["preset"]["params"]["tauAcc"] = json!(2.5);
        settings["preset"]["params"]["restBiasEstEnabled"] = json!(false);
        let parsed: VqfSettings = input(settings.clone()).unwrap();
        assert_eq!(parsed.preset.params.tau_acc, 2.5);
        assert!(!parsed.preset.params.rest_bias_est_enabled);
        replay.set_settings(parsed).unwrap();
        replay.wait().unwrap();
        let snapshot = output(replay.snapshot()).unwrap();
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
        let drift = output(replay.interval(0, 3).unwrap()).unwrap();
        assert_eq!(drift["a"], 0);
        assert_eq!(drift["b"], 3);
        assert!(drift["durationS"].as_f64().unwrap() > 0.0);
        assert!(drift["drift6Deg"].is_number() && drift["rate6DegMin"].is_number());
        assert_eq!(drift.get("drift9Deg"), Some(&json!(null)));
        assert_eq!(drift.get("rate9DegMin"), Some(&json!(null)));
    }
}
