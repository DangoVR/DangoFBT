//! Native Shell device management, sensor calibration, firmware updates, and HID forwarding
//! module for DangoFBT.
//!
//! Exports [`DeviceHubSession`], backed by the shared `dangofbt-host` runtime discovered via
//! `dangofbt_native_core::runtime_singleton::running_engine_handle`.

mod device_mgmt;
#[cfg(not(target_os = "ios"))]
mod hid_forward;

use std::cell::{Cell, RefCell};
use std::future::Future;
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::task::{Poll, Waker};
use std::time::Instant;

use dangofbt_native_core::runtime_singleton::{
    register_runtime_change_listener, unregister_runtime_change_listener,
};
use nsh_core::JsonValue;
use nsh_core::element::{CallCx, Callback, Instance, Registry, Stop, class, native_module, timer};

pub(crate) enum JsonListener {
    Callback(Callback<JsonValue>),
    #[cfg(test)]
    Test(Box<dyn Fn(JsonValue)>),
}

impl JsonListener {
    pub(crate) fn post(&self, value: JsonValue) {
        match self {
            Self::Callback(cb) => cb.post(value),
            #[cfg(test)]
            Self::Test(cb) => cb(value),
        }
    }
}

#[derive(Default)]
struct PollWakeInner {
    seq: u64,
    waker: Option<Waker>,
}

#[derive(Default)]
pub(crate) struct PollWake {
    inner: Mutex<PollWakeInner>,
}

impl PollWake {
    pub(crate) fn seq(&self) -> u64 {
        self.inner
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .seq
    }

    pub(crate) fn wake(&self) {
        let waker = {
            let mut inner = self
                .inner
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            inner.seq = inner.seq.wrapping_add(1);
            inner.waker.take()
        };
        if let Some(waker) = waker {
            waker.wake();
        }
    }
}

pub(crate) struct RuntimeChangeRegistration(u64);

impl RuntimeChangeRegistration {
    pub(crate) fn wake_on_change(wake: &Arc<PollWake>) -> Self {
        let weak = Arc::downgrade(wake);
        let id = register_runtime_change_listener(Arc::new(move || {
            if let Some(wake) = weak.upgrade() {
                wake.wake();
            }
        }));
        Self(id)
    }
}

impl Drop for RuntimeChangeRegistration {
    fn drop(&mut self) {
        unregister_runtime_change_listener(self.0);
    }
}

pub(crate) async fn wait_for_due_or_wake(
    due: Option<Instant>,
    wake: &Arc<PollWake>,
    expected_seq: u64,
) {
    let Some(due) = due else {
        std::future::poll_fn(|cx| {
            let mut inner = wake
                .inner
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            if inner.seq != expected_seq {
                return Poll::Ready(());
            }
            inner.waker = Some(cx.waker().clone());
            Poll::Pending
        })
        .await;
        return;
    };
    let wait = due.saturating_duration_since(Instant::now());
    if wait.is_zero() {
        return;
    }
    let mut sleeper = std::pin::pin!(timer(wait));
    std::future::poll_fn(|cx| {
        {
            let mut inner = wake
                .inner
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            if inner.seq != expected_seq {
                return Poll::Ready(());
            }
            inner.waker = Some(cx.waker().clone());
        }
        match sleeper.as_mut().poll(cx) {
            Poll::Ready(()) => {
                wake.inner
                    .lock()
                    .unwrap_or_else(|poisoned| poisoned.into_inner())
                    .waker = None;
                Poll::Ready(())
            }
            Poll::Pending => Poll::Pending,
        }
    })
    .await;
}

/// Native Shell import specifier for the device hub and HID forwarding module.
pub const MODULE_SPECIFIER: &str = "dangofbt-devices-nshm";

/// Registers the `dangofbt-devices-nshm` exports used by TSX.
#[native_module("dangofbt-devices-nshm")]
fn native(registry: &mut Registry) {
    registry.class::<DeviceHubSession>();
}

#[derive(Default)]
pub(crate) struct DeviceHubState {
    pub(crate) device_mgmt: device_mgmt::Subscribers,
    pub(crate) remote_firmware: device_mgmt::RemoteFirmware,
    #[cfg(not(target_os = "ios"))]
    pub(crate) hid_forward: hid_forward::Subscribers,
}

impl Drop for DeviceHubState {
    fn drop(&mut self) {
        self.device_mgmt.wake();
        #[cfg(not(target_os = "ios"))]
        self.hid_forward.wake();
    }
}

/// Session handle for device inventory, sensor calibration, T-Cal analysis, firmware updates,
/// and remote HID receiver forwarding.
#[class]
pub struct DeviceHubSession {
    pub(crate) state: Rc<RefCell<DeviceHubState>>,
    next_listener: Cell<u64>,
}

impl std::fmt::Debug for DeviceHubSession {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DeviceHubSession").finish_non_exhaustive()
    }
}

impl Default for DeviceHubSession {
    fn default() -> Self {
        Self::new()
    }
}

impl DeviceHubSession {
    pub(crate) fn listener_id(&self) -> u64 {
        let id = self.next_listener.get().wrapping_add(1);
        self.next_listener.set(id);
        id
    }
}

#[class]
impl DeviceHubSession {
    /// Creates a device hub session attached to the running DangoFBT host.
    pub fn new() -> Self {
        Self {
            state: Rc::default(),
            next_listener: Cell::new(0),
        }
    }

    /// Receives the current device inventory and subsequent changes.
    pub fn on_snapshot(
        &mut self,
        #[args(snapshot)] listener: Callback<JsonValue>,
        cx: CallCx<'_>,
    ) -> Stop {
        self.on_snapshot_impl(listener, cx)
    }

    /// Reads receivers, trackers and untracked USB devices.
    pub async fn inspect(this: Instance<Self>) -> Result<JsonValue, String> {
        Self::inspect_impl(this).await
    }

    /// Sends one receiver or tracker action.
    pub async fn execute_action(
        this: Instance<Self>,
        action: JsonValue,
    ) -> Result<JsonValue, String> {
        Self::execute_action_impl(this, action).await
    }

    /// Returns one success or error per frozen target, in selection order.
    pub async fn execute_batch_actions(
        this: Instance<Self>,
        targets: JsonValue,
        action: JsonValue,
    ) -> Result<JsonValue, String> {
        Self::execute_batch_actions_impl(this, targets, action).await
    }

    /// Starts a sensor calibration and returns its observation session.
    pub async fn start_calibration(
        this: Instance<Self>,
        target: JsonValue,
        kind: JsonValue,
    ) -> Result<JsonValue, String> {
        Self::start_calibration_impl(this, target, kind).await
    }

    /// Reads calibration progress and tracker evidence.
    pub async fn poll_calibration(
        this: Instance<Self>,
        session_id: u64,
    ) -> Result<JsonValue, String> {
        Self::poll_calibration_impl(this, session_id).await
    }

    /// Stops observing without cancelling calibration on the tracker.
    pub async fn stop_calibration_observation(
        this: Instance<Self>,
        session_id: u64,
    ) -> Result<JsonValue, String> {
        Self::stop_calibration_observation_impl(this, session_id).await
    }

    /// Reads a T-Cal dump from a directly connected tracker.
    pub async fn read_direct_tcal_dump(
        this: Instance<Self>,
        target: JsonValue,
    ) -> Result<String, String> {
        Self::read_direct_tcal_dump_impl(this, target).await
    }

    /// Fits the temperature samples and returns per-axis chart data.
    pub async fn analyze_tcal_dump(
        this: Instance<Self>,
        text: String,
    ) -> Result<JsonValue, String> {
        Self::analyze_tcal_dump_impl(this, text).await
    }

    /// Saves the T-Cal chart as SVG.
    pub async fn export_tcal_svg(
        this: Instance<Self>,
        text: String,
        path: String,
    ) -> Result<(), String> {
        Self::export_tcal_svg_impl(this, text, path).await
    }

    /// Discovers firmware destinations and supported update methods.
    pub async fn discover_firmware(this: Instance<Self>) -> Result<JsonValue, String> {
        Self::discover_firmware_impl(this).await
    }

    /// Refreshes one receiver by serial or all receivers for `null`, returning all firmware candidates.
    pub async fn refresh_firmware(
        this: Instance<Self>,
        receiver_serial: JsonValue,
    ) -> Result<JsonValue, String> {
        Self::refresh_firmware_impl(this, receiver_serial).await
    }

    /// Lists published versions on a firmware channel.
    pub async fn list_remote_versions(
        this: Instance<Self>,
        channel: JsonValue,
    ) -> Result<JsonValue, String> {
        Self::list_remote_versions_impl(this, channel).await
    }

    /// Lists the images published for a firmware version.
    pub async fn list_remote_artifacts(
        this: Instance<Self>,
        version: JsonValue,
    ) -> Result<JsonValue, String> {
        Self::list_remote_artifacts_impl(this, version).await
    }

    /// Downloads a previously listed firmware artifact.
    pub async fn download_remote_firmware(
        this: Instance<Self>,
        artifact: JsonValue,
    ) -> Result<JsonValue, String> {
        Self::download_remote_firmware_impl(this, artifact).await
    }

    /// Validates a local image for the selected device and returns its staging ID.
    pub async fn stage_local_firmware(
        this: Instance<Self>,
        candidate: JsonValue,
        path: String,
    ) -> Result<String, String> {
        Self::stage_local_firmware_impl(this, candidate, path).await
    }

    /// Releases a staged image and returns whether the reference was still available.
    pub async fn discard_firmware_image(
        this: Instance<Self>,
        image_ref: String,
    ) -> Result<bool, String> {
        Self::discard_firmware_image_impl(this, image_ref).await
    }

    /// Matches local images to discovered devices.
    pub async fn match_local_firmware_batch(
        this: Instance<Self>,
        paths: JsonValue,
        kind: JsonValue,
    ) -> Result<JsonValue, String> {
        Self::match_local_firmware_batch_impl(this, paths, kind).await
    }

    /// Queues a batch of staged firmware selections.
    pub async fn enqueue_firmware(
        this: Instance<Self>,
        selections: JsonValue,
    ) -> Result<JsonValue, String> {
        Self::enqueue_firmware_impl(this, selections).await
    }

    /// Reads firmware progress and recent outcomes.
    pub async fn firmware_jobs(this: Instance<Self>) -> Result<JsonValue, String> {
        Self::firmware_jobs_impl(this).await
    }

    /// Requests cancellation of a firmware job.
    pub async fn cancel_firmware_job(this: Instance<Self>, job_id: u64) -> Result<(), String> {
        Self::cancel_firmware_job_impl(this, job_id).await
    }

    /// Checks for activation after reboot without flashing again.
    pub async fn reconcile_firmware_activation(
        this: Instance<Self>,
        job_id: u64,
    ) -> Result<JsonValue, String> {
        Self::reconcile_firmware_activation_impl(this, job_id).await
    }

    /// Requests DFU mode on a receiver or tracker.
    pub async fn enter_dfu(this: Instance<Self>, target: JsonValue) -> Result<JsonValue, String> {
        Self::enter_dfu_impl(this, target).await
    }

    /// Asks a mounted UF2 bootloader to restart.
    pub async fn exit_uf2_dfu(
        this: Instance<Self>,
        volume_identity: String,
    ) -> Result<JsonValue, String> {
        Self::exit_uf2_dfu_impl(this, volume_identity).await
    }

    /// Starts flashing a batch of matching UF2 volumes.
    pub async fn start_uf2_batch(
        this: Instance<Self>,
        selection: JsonValue,
    ) -> Result<JsonValue, String> {
        Self::start_uf2_batch_impl(this, selection).await
    }

    /// Stops the current UF2 batch.
    pub async fn stop_uf2_batch(this: Instance<Self>) -> Result<(), String> {
        Self::stop_uf2_batch_impl(this).await
    }

    /// Reads per-volume UF2 batch progress.
    pub async fn uf2_batch_status(this: Instance<Self>) -> Result<JsonValue, String> {
        Self::uf2_batch_status_impl(this).await
    }

    /// Whether a device update is queued or in progress.
    pub fn has_active_firmware_jobs(&self) -> bool {
        self.has_active_firmware_jobs_impl()
    }

    /// Returns the latest remote HID receiver forwarding status snapshot, or `null` when unavailable.
    pub fn hid_forward_snapshot(&self) -> JsonValue {
        #[cfg(not(target_os = "ios"))]
        return self.hid_forward_snapshot_impl();
        #[cfg(target_os = "ios")]
        JsonValue::Null
    }

    /// Subscribes to changed remote HID receiver forwarding summaries. No raw reports or credentials.
    #[allow(unused_variables, reason = "USB forwarding is unavailable on iOS")]
    pub fn on_hid_forward_snapshot(
        &mut self,
        #[args(status)] listener: Callback<JsonValue>,
        cx: CallCx<'_>,
    ) -> Stop {
        #[cfg(not(target_os = "ios"))]
        return self.on_hid_forward_snapshot_impl(listener, cx);
        #[cfg(target_os = "ios")]
        Stop::default()
    }

    /// Applies one remote HID receiver forwarding action. Only explicit link creation returns a secret.
    #[allow(unused_variables, reason = "USB forwarding is unavailable on iOS")]
    pub async fn hid_forward_action(
        this: Instance<Self>,
        action: JsonValue,
    ) -> Result<JsonValue, String> {
        #[cfg(not(target_os = "ios"))]
        return Self::hid_forward_action_impl(this, action).await;
        #[cfg(target_os = "ios")]
        Err("HID forwarding unavailable".into())
    }
}

#[cfg(test)]
mod tests {
    use std::task::{Context, Poll, Waker};

    use nsh_core::JsonValue;
    use nsh_core::element::Instance;
    use serde_json::json;

    use crate::DeviceHubSession;
    use crate::device_mgmt::{
        FirmwareChannel, FirmwareSelection, device_input, device_json, uf2_batch_json,
        unified_job_json,
    };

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
        let value = device_json(&snapshot).unwrap();
        let receiver = &value["receivers"][0];
        assert_eq!(receiver["capabilities"]["family"], "slimeNrfCustom");
        assert_eq!(receiver["capabilities"]["channels"]["hidConsole"], true);
        assert_eq!(
            receiver["capabilities"]["pairing"],
            json!({"fullBinary":{"maxSlots":16}})
        );
        assert_eq!(
            receiver["capabilities"]["extensions"]["slimenrf"],
            json!({
                "family": "slimeNrfCustom",
                "commands": ["capabilities", "setAllTestMode"],
                "setAllTestMode": true,
                "relayDiagnostics": false,
            })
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
            usb["capabilities"]["extensions"]["slimenrf"],
            json!({
                "family": "slimeNrfUsbDirect",
                "commands": ["capabilities", "meow", "setTdma", "setTestMode", "setTcal"],
                "meow": true,
                "setTdma": true,
                "setTestMode": true,
                "setTestModeTps": false,
                "setTcal": true,
            })
        );
        assert_eq!(
            usb["capabilities"]["link"],
            json!({"directUsb":{"portId":"COM3"}})
        );
        assert_eq!(
            device_input::<DeviceManagementSnapshot>(value).unwrap(),
            snapshot
        );

        for input in [
            json!({"receiver":{"receiverSerial":"rx1","action":{"startPairing":{"targetCount":null}}}}),
            json!({"receiver":{"receiverSerial":"rx1","action":{"custom":{
                "namespace":"slimenrf","command":"setAllTestMode","lease":"exclusiveControl",
                "payload":{"enabled":true,"tps":250}
            }}}}),
            json!({"tracker":{
                "target":{"wireless":{"receiverSerial":"rx1","slot":2,"rfAddr":[1,2,3,4,5,6],"persistentId":"hid:010203040506"}},
                "action":{"setGyroSensitivity":{"xCdeg":-1,"yCdeg":2,"zCdeg":0}}
            }}),
            json!({"tracker":{
                "target":{"directSerial":{"portId":"COM3","portGen":4,"identity":"imu"}},
                "action":{"custom":{
                    "namespace":"slimenrf","command":"capabilities","lease":"sharedRead","payload":null
                }}
            }}),
        ] {
            let action: DeviceAction = device_input(input.clone()).unwrap();
            assert_eq!(device_json(action).unwrap(), input);
        }
        let results = json!([
            {"Ok":"dispatched"}, {"Err":{"busy":{"operation":"wirelessOta"}}},
            {"Ok":{"womTimeout":{"minutes":17}}}, {"Err":"targetChanged"},
            {"Ok":{"customPayload":{"namespace":"slimenrf","data":{"commands":["capabilities"]}}}},
            {"Err":{"busy":{"operation":"customSession"}}}
        ]);
        let decoded: Vec<Result<DeviceActionOutcome, DeviceActionError>> =
            device_input(results.clone()).unwrap();
        assert_eq!(decoded[3], Err(DeviceActionError::TargetChanged));
        assert_eq!(device_json(decoded).unwrap(), results);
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
            let session: CalibrationSessionSnapshot = device_input(value.clone()).unwrap();
            assert!(session.evidence.tracker_accepted && !session.evidence.applied);
            assert_eq!(device_json(session).unwrap(), value);
        }
    }

    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    #[test]
    fn usb_inventory_freezes_the_port_generation_until_disconnect() {
        use crate::device_mgmt::usb::Inventory;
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
            let wire = device_json(snapshot).unwrap();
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
        use crate::device_mgmt::usb::Inventory;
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
        let session = Instance::new(DeviceHubSession::new());
        let discard = DeviceHubSession::discard_firmware_image(session, "firmware-1".into());
        assert_eq!(
            std::pin::pin!(discard).poll(&mut Context::from_waker(Waker::noop())),
            Poll::Ready(Err("engine not attached".into()))
        );
    }

    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    #[test]
    fn direct_tcal_busy_port_is_a_pre_dispatch_error() {
        use crate::device_mgmt::usb::open_error;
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
            "../../../crates/dangofbt-slimenrf-recording/src/thermal_dump/fixtures/signed_sparse.txt"
        );
        let value = device_json(ThermalDumpAnalysisSnapshot::parse_text(text).unwrap()).unwrap();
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
    fn firmware_selection_preserves_the_frozen_candidate_and_job_progress() {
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
        assert_eq!(device_json(&candidate).unwrap(), wire);
        let selection: FirmwareSelection = device_input(json!({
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
        use dangofbt_host::{FirmwareJobState, SourceChannel};

        for (value, channel) in [
            ("release", SourceChannel::Release),
            ("trackerCi", SourceChannel::TrackerCi),
            ("receiverCi", SourceChannel::ReceiverCi),
            ("bootloaderRelease", SourceChannel::BootloaderRelease),
            ("bootloaderCi", SourceChannel::BootloaderCi),
        ] {
            let parsed: FirmwareChannel = device_input(json!(value)).unwrap();
            assert_eq!(parsed.0, channel);
            assert_eq!(device_json(parsed).unwrap(), value);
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

    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    #[test]
    fn device_mgmt_rebuilds_usb_devices_and_refreshes_snapshot_on_generation_change() {
        use std::sync::{Arc, Mutex};
        use std::time::{SystemTime, UNIX_EPOCH};

        use dangofbt_host::{DeviceManagementSnapshot, HostOptions, RunningServer};

        use crate::device_mgmt::Devices;
        use crate::{DeviceHubState, JsonListener};

        let start_server = |suffix: &str| {
            let dir = std::env::temp_dir().join(format!(
                "dangofbt-device-mgmt-gen-{suffix}-{}",
                SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_nanos()
            ));
            std::fs::create_dir_all(&dir).unwrap();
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
            (dir, server)
        };

        let (dir1, server1) = start_server("first");
        let (dir2, server2) = start_server("second");

        let pushed = Arc::new(Mutex::new(Vec::<JsonValue>::new()));
        let sink = Arc::clone(&pushed);
        let mut state = DeviceHubState::default();
        state.device_mgmt.listeners.insert(
            1,
            JsonListener::Test(Box::new(move |value| {
                sink.lock().unwrap().push(value);
            })),
        );

        let attached1 = Devices::attached_for_engine(&state, Some((1, server1.handle()))).unwrap();
        let attached1_again =
            Devices::attached_for_engine(&state, Some((1, server1.handle()))).unwrap();
        assert!(
            Arc::ptr_eq(&attached1.usb, &attached1_again.usb),
            "same engine generation must reuse cached usb::Devices"
        );
        state
            .device_mgmt
            .publish_for_generation(Some(1), DeviceManagementSnapshot::default());
        assert_eq!(pushed.lock().unwrap().len(), 1);
        state
            .device_mgmt
            .publish_for_generation(Some(1), DeviceManagementSnapshot::default());
        assert_eq!(
            pushed.lock().unwrap().len(),
            1,
            "unchanged snapshot within the same generation must not re-publish"
        );

        // Detaching drops the cached usb::Devices and pushes a detached baseline.
        assert!(Devices::attached_for_engine(&state, None).is_none());
        assert!(!state.device_mgmt.has_cached_usb());
        state
            .device_mgmt
            .publish_for_generation(None, DeviceManagementSnapshot::default());
        assert_eq!(pushed.lock().unwrap().len(), 2);

        // Attaching generation 2 rebuilds usb::Devices and pushes a fresh snapshot.
        let attached2 = Devices::attached_for_engine(&state, Some((2, server2.handle()))).unwrap();
        assert!(!Arc::ptr_eq(&attached1.usb, &attached2.usb));
        state
            .device_mgmt
            .publish_for_generation(Some(2), DeviceManagementSnapshot::default());
        assert_eq!(pushed.lock().unwrap().len(), 3);

        // Advancing directly to generation 3 rebuilds usb::Devices even if the engine handle's
        // control routes pointer matches an earlier generation.
        let attached3 = Devices::attached_for_engine(&state, Some((3, server1.handle()))).unwrap();
        assert!(!Arc::ptr_eq(&attached2.usb, &attached3.usb));
        assert!(!Arc::ptr_eq(&attached1.usb, &attached3.usb));
        state
            .device_mgmt
            .publish_for_generation(Some(3), DeviceManagementSnapshot::default());
        assert_eq!(pushed.lock().unwrap().len(), 4);

        drop((attached1, attached1_again, attached2, attached3, state));
        server1.shutdown().unwrap();
        server2.shutdown().unwrap();
        let _ = std::fs::remove_dir_all(&dir1);
        let _ = std::fs::remove_dir_all(&dir2);
    }

    #[test]
    fn dropping_device_hub_state_wakes_poll_loops() {
        let state = crate::DeviceHubState::default();
        let device_wake = state.device_mgmt.wake_handle();
        let device_seq = device_wake.seq();
        #[cfg(not(target_os = "ios"))]
        let hid_wake = state.hid_forward.wake_handle();
        #[cfg(not(target_os = "ios"))]
        let hid_seq = hid_wake.seq();

        drop(state);

        assert_ne!(device_wake.seq(), device_seq);
        #[cfg(not(target_os = "ios"))]
        assert_ne!(hid_wake.seq(), hid_seq);
    }
}
