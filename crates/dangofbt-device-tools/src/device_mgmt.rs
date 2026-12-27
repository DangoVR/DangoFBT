//! Device management providers, pairing, RF channel management, RSSI scans, and remote actions.

mod console;
mod hub;
mod inventory;
mod radio;
mod receiver;
mod tracker;
mod wifi;

use std::fmt;
use std::sync::{Arc, Mutex};
use std::time::Instant;

use dangofbt_host_core::{
    DeviceAction, DeviceActionError, DeviceActionOutcome, DeviceManagementProvider,
    DeviceManagementSnapshot, DeviceOperationCoordinator, FrozenTrackerTarget,
    SensorCalibrationProvider, TrackerCapabilities, TrackerManagementSnapshot,
};
use dangofbt_protocol::FirmwareInfo;
use dangofbt_state::{OverviewSnapshot, TrackerSummary};
use dangofbt_transport_slimenrf::{HidConsoleManager, HidTap, ReceiverControlRoutes};

use crate::calibration::{DirectConsole, SlimeNrfCalibrationEngine};

#[cfg(feature = "serial")]
pub use console::ReceiverConsole;
pub use hub::DeviceManagementHub;
pub(crate) use radio::{Radio, verify_wireless};
pub use wifi::EspWifiProvider;

/// The host's latest low-rate inventory, without opening another device connection.
pub type OverviewReader = Arc<dyn Fn() -> OverviewSnapshot + Send + Sync>;

/// Cached firmware metadata keyed by receiver and, for trackers, the current slot and address.
pub type FirmwareLookup =
    Arc<dyn Fn(&str, Option<(u8, [u8; 6])>) -> Option<FirmwareInfo> + Send + Sync>;

/// Commands and calibration share the tracking loop's existing receiver handles.
pub struct SlimeNrfProvider {
    radio: Arc<dyn Radio>,
    overview: OverviewReader,
    firmware: Option<FirmwareLookup>,
    tap: Option<HidTap>,
    consoles: console::Consoles,
    direct: Option<Arc<dyn DirectConsole>>,
    calibration: SlimeNrfCalibrationEngine,
    epoch: Instant,
    receivers: Mutex<receiver::ReceiverState>,
}

impl fmt::Debug for SlimeNrfProvider {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SlimeNrfProvider")
            .field("hid_tap", &self.tap.is_some())
            .field("direct_console", &self.direct.is_some())
            .finish_non_exhaustive()
    }
}

impl SlimeNrfProvider {
    #[must_use]
    pub fn new(routes: Arc<ReceiverControlRoutes>, overview: OverviewReader) -> Self {
        Self::from_radio(routes, overview)
    }

    fn from_radio(radio: Arc<dyn Radio>, overview: OverviewReader) -> Self {
        Self {
            calibration: SlimeNrfCalibrationEngine::from_radio(Arc::clone(&radio)),
            radio,
            overview,
            firmware: None,
            tap: None,
            consoles: console::Consoles::default(),
            direct: None,
            epoch: Instant::now(),
            receivers: Mutex::default(),
        }
    }

    /// The tap associates v3 dongle IDs with USB serials and writes `CLEAR_PAIRING`.
    #[must_use]
    pub fn with_hid_tap(mut self, tap: HidTap) -> Self {
        self.tap = Some(tap);
        self
    }

    #[must_use]
    pub fn with_hid_console(mut self, manager: Arc<HidConsoleManager>) -> Self {
        self.consoles.set_hid(manager);
        self
    }

    #[cfg(feature = "serial")]
    #[must_use]
    pub fn with_serial_console(mut self, console: Arc<dyn ReceiverConsole>) -> Self {
        self.consoles.set_serial(console);
        self
    }

    #[must_use]
    pub fn with_direct_console(mut self, console: Arc<dyn DirectConsole>) -> Self {
        self.calibration = self.calibration.with_direct_console(Arc::clone(&console));
        self.direct = Some(console);
        self
    }

    #[must_use]
    pub fn with_firmware_lookup(mut self, lookup: FirmwareLookup) -> Self {
        self.firmware = Some(lookup);
        self
    }

    #[must_use]
    pub fn calibration(&self) -> &SlimeNrfCalibrationEngine {
        &self.calibration
    }
}

impl DeviceManagementProvider for SlimeNrfProvider {
    fn name(&self) -> &str {
        "slimenrf"
    }

    fn inspect(&self) -> Result<DeviceManagementSnapshot, DeviceActionError> {
        Ok(self.inventory())
    }

    fn execute(
        &self,
        coordinator: &DeviceOperationCoordinator,
        action: DeviceAction,
    ) -> Result<DeviceActionOutcome, DeviceActionError> {
        match action {
            DeviceAction::Receiver {
                receiver_serial,
                action,
            } => self.execute_receiver(coordinator, &receiver_serial, action),
            DeviceAction::Tracker { target, action } => {
                self.execute_tracker(coordinator, &target, &action)
            }
        }
    }

    fn calibration_provider(&self) -> Option<&dyn SensorCalibrationProvider> {
        Some(&self.calibration)
    }
}

fn tracker_snapshot(
    row: &TrackerSummary,
    persistent_id: Box<str>,
    capabilities: TrackerCapabilities,
    target: Option<FrozenTrackerTarget>,
) -> TrackerManagementSnapshot {
    TrackerManagementSnapshot {
        persistent_id,
        online: row.status.is_present(),
        firmware_version: row
            .hardware
            .as_ref()
            .filter(|h| !h.firmware.is_empty())
            .map(|h| h.firmware.clone()),
        battery_pct: row
            .battery_pct
            .filter(|pct| pct.is_finite())
            .map(|pct| (pct.clamp(0.0, 1.0) * 100.0).round() as u8),
        rssi_dbm: row.rssi_dbm,
        mag_enabled: row
            .hardware
            .as_ref()
            .filter(|h| h.has_mag)
            .map(|h| h.mag_enabled),
        capabilities,
        target,
    }
}

#[cfg(test)]
fn overview(
    identities: impl IntoIterator<Item = dangofbt_domain::TrackerIdentity>,
) -> OverviewSnapshot {
    use dangofbt_domain::{ProfileEpoch, Revision};
    use dangofbt_state::{DongleRegistry, OverviewBuilder, TrackerRegistry};

    let mut trackers = TrackerRegistry::default();
    for id in identities {
        trackers.register(id, Revision(1));
    }
    OverviewBuilder {
        accepted_revision: Revision(1),
        applied_revision: Revision(1),
        durable_revision: Revision(1),
        profile_epoch: ProfileEpoch(1),
        selected_settings_profile: "default",
        selected_user_profile: "default",
        tracking_paused: false,
        continuous_calibration_bypassed: false,
        checklist_bits: 0,
        last_reset: None,
    }
    .build(&trackers, &DongleRegistry::default())
}

#[cfg(test)]
mod tests;
