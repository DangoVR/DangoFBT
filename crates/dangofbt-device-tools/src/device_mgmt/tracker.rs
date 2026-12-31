use std::borrow::Cow;

use dangofbt_domain::{HardwareTrackerId, TrackerIdentity};
use dangofbt_host_core::{
    CalibrationResetScope as Scope, CustomCommandLease, DeviceActionError as Error,
    DeviceActionOutcome as Outcome, DeviceOperation, DeviceOperationCoordinator,
    FrozenTrackerTarget, HidTapBridge, RemoteTrackerCommands, TcalSetting, TrackerAction,
    TrackerCapabilities, TrackerDfuMode,
};
use dangofbt_protocol::hid_cmd::{
    AckPayload, HidCommand, ReceiverTarget, TrackerCommand as Command, WomOperation,
};
use dangofbt_transport_slimenrf::{CommandReply, ReceiverControlSnapshot};
use serde::Deserialize;
use serde_json::Value;

use super::SlimeNrfProvider;
use super::inventory::{direct_hid, receiver_capabilities};
use super::radio::{persistent_id, verify_wireless_snapshot, wireless_target};
use crate::calibration::DirectTracker;

const SLIMENRF_NAMESPACE: &str = "slimenrf";

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct TogglePayload {
    enabled: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct TestModePayload {
    enabled: bool,
    #[serde(default)]
    tps: Option<u16>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct TcalPayload {
    setting: TcalSetting,
    enabled: bool,
}

fn ensure_empty_payload(payload: &Value) -> Result<(), Error> {
    match payload {
        Value::Null => Ok(()),
        Value::Object(map) if map.is_empty() => Ok(()),
        _ => Err(Error::InvalidArgument {
            reason: "command does not accept payload arguments".into(),
        }),
    }
}

fn parse_object_payload<T: serde::de::DeserializeOwned>(
    command: &str,
    payload: &Value,
) -> Result<T, Error> {
    if !payload.is_object() {
        return Err(Error::InvalidArgument {
            reason: format!("invalid {command} payload: expected a JSON object").into(),
        });
    }
    T::deserialize(payload).map_err(|err| Error::InvalidArgument {
        reason: format!("invalid {command} payload: {err}").into(),
    })
}

fn parse_slimenrf_tracker_mutation(
    command: &str,
    lease: CustomCommandLease,
    payload: &Value,
) -> Result<TrackerAction, Error> {
    if !matches!(command, "meow" | "setTdma" | "setTestMode" | "setTcal") {
        return Err(Error::Unsupported);
    }
    if lease == CustomCommandLease::SharedRead {
        return Err(Error::InvalidArgument {
            reason: format!("slimenrf {command} requires an exclusive lease").into(),
        });
    }
    match command {
        "meow" => {
            ensure_empty_payload(payload)?;
            Ok(TrackerAction::Meow)
        }
        "setTdma" => {
            let TogglePayload { enabled } = parse_object_payload("setTdma", payload)?;
            Ok(TrackerAction::SetTdma { enabled })
        }
        "setTestMode" => {
            let TestModePayload { enabled, tps } = parse_object_payload("setTestMode", payload)?;
            Ok(TrackerAction::SetTestMode { enabled, tps })
        }
        "setTcal" => {
            let TcalPayload { setting, enabled } = parse_object_payload("setTcal", payload)?;
            Ok(TrackerAction::SetTcal { setting, enabled })
        }
        _ => Err(Error::Unsupported),
    }
}

enum VerifiedTarget {
    Direct(DirectTracker),
    Wireless {
        receiver: ReceiverControlSnapshot,
        slot: u8,
        rf_addr: [u8; 6],
    },
}

fn supports_wireless_custom_command(commands: RemoteTrackerCommands, command: &str) -> bool {
    match command {
        "meow" => commands.meow,
        "setTdma" => commands.tdma,
        "setTestMode" => commands.test_mode,
        "setTcal" => commands.tcal_settings,
        _ => false,
    }
}

impl SlimeNrfProvider {
    /// One result per frozen selection, in input order. A failed target never widens the selection.
    #[must_use]
    pub fn execute_batch(
        &self,
        coordinator: &DeviceOperationCoordinator,
        targets: &[FrozenTrackerTarget],
        action: &TrackerAction,
    ) -> Vec<Result<Outcome, Error>> {
        targets
            .iter()
            .map(|target| self.execute_tracker(coordinator, target, action))
            .collect()
    }

    fn sync_direct_hid_aliases(&self, coordinator: &DeviceOperationCoordinator) {
        let direct_routes: Vec<_> = self
            .radio
            .snapshots()
            .into_iter()
            .filter(direct_hid)
            .collect();
        if direct_routes.is_empty() {
            return;
        }
        for route in &direct_routes {
            for paired in &route.paired_trackers {
                coordinator
                    .associate_tracker_identity(&route.serial, &persistent_id(paired.rf_addr));
            }
        }
        let overview = (self.overview)();
        let tap_devices = self
            .tap
            .as_ref()
            .map_or_else(Vec::new, HidTapBridge::devices);
        for row in &overview.trackers {
            let TrackerIdentity::Persistent(
                id @ (HardwareTrackerId::HidRadio { .. } | HardwareTrackerId::HidRadioV3 { .. }),
            ) = &row.identity
            else {
                continue;
            };
            let Some(dongle) = row.dongle_id.as_ref().map(|d| d.0.as_ref()) else {
                continue;
            };
            if let Some(route) = direct_routes.iter().find(|route| {
                route.serial.eq_ignore_ascii_case(dongle)
                    || tap_devices.iter().any(|device| {
                        device.serial == route.serial && device.dongle.as_deref() == Some(dongle)
                    })
            }) {
                coordinator.associate_tracker_identity(&route.serial, &id.to_string());
            }
        }
    }

    pub(super) fn execute_tracker(
        &self,
        coordinator: &DeviceOperationCoordinator,
        target: &FrozenTrackerTarget,
        action: &TrackerAction,
    ) -> Result<Outcome, Error> {
        self.sync_direct_hid_aliases(coordinator);
        if let TrackerAction::Custom {
            namespace,
            command,
            lease,
            payload,
        } = action
        {
            return self.execute_tracker_custom(
                coordinator,
                target,
                namespace,
                command,
                *lease,
                payload,
            );
        }
        let _lease = coordinator.try_acquire_tracker(target, DeviceOperation::DeviceAction)?;
        self.dispatch_tracker_under_lease(target, action)
    }

    fn execute_tracker_custom(
        &self,
        coordinator: &DeviceOperationCoordinator,
        target: &FrozenTrackerTarget,
        namespace: &str,
        command: &str,
        lease: CustomCommandLease,
        payload: &Value,
    ) -> Result<Outcome, Error> {
        let _lease = coordinator.try_acquire_tracker_custom(target, lease)?;
        let verified = self.verify_custom_target(target)?;
        if namespace != SLIMENRF_NAMESPACE {
            return Err(Error::Unsupported);
        }
        if command == "capabilities" {
            ensure_empty_payload(payload)?;
            return self.tracker_slimenrf_capabilities(&verified);
        }
        if !matches!(command, "meow" | "setTdma" | "setTestMode" | "setTcal") {
            return Err(Error::Unsupported);
        }
        if let VerifiedTarget::Wireless { receiver, .. } = &verified {
            if receiver.protocol_version != Some(2)
                || receiver.input_only
                || receiver.binary_cmd_supported != Some(true)
            {
                return Err(Error::Unsupported);
            }
            let commands =
                receiver_capabilities(receiver, (false, false), None).remote_tracker_commands;
            if !supports_wireless_custom_command(commands, command) {
                return Err(Error::Unsupported);
            }
        }
        let translated = parse_slimenrf_tracker_mutation(command, lease, payload)?;
        match verified {
            VerifiedTarget::Direct(_) => {
                let line = direct_command(&translated)?;
                self.calibration.send_direct(target, &line)?;
                Ok(Outcome::Dispatched)
            }
            VerifiedTarget::Wireless { .. } => self.send_wireless_action(target, &translated),
        }
    }

    fn verify_direct_target(
        &self,
        port_id: &str,
        port_gen: u64,
        identity: &str,
    ) -> Result<DirectTracker, Error> {
        let console = self.direct.as_ref().ok_or(Error::Unsupported)?;
        let trackers = console.try_trackers()?;
        if let Some(tracker) = trackers
            .iter()
            .find(|tracker| tracker.port_id.as_ref() == port_id)
        {
            if tracker.port_gen != port_gen || tracker.identity.as_ref() != identity {
                return Err(Error::TargetChanged);
            }
            return Ok(tracker.clone());
        }
        if trackers
            .iter()
            .any(|tracker| tracker.identity.eq_ignore_ascii_case(identity))
        {
            return Err(Error::TargetChanged);
        }
        Err(Error::NotConnected)
    }

    fn verify_custom_target(&self, target: &FrozenTrackerTarget) -> Result<VerifiedTarget, Error> {
        match target {
            FrozenTrackerTarget::DirectSerial {
                port_id,
                port_gen,
                identity,
            } => Ok(VerifiedTarget::Direct(
                self.verify_direct_target(port_id, *port_gen, identity)?,
            )),
            FrozenTrackerTarget::Wireless {
                receiver_serial,
                slot,
                rf_addr,
                ..
            } => {
                let receiver = self
                    .radio
                    .snapshot(receiver_serial)
                    .ok_or(Error::NotConnected)?;
                if direct_hid(&receiver) {
                    return Err(Error::Unsupported);
                }
                let paired = receiver
                    .paired_trackers
                    .iter()
                    .find(|p| p.slot == *slot)
                    .ok_or(Error::TargetChanged)?;
                target.verify(&wireless_target(&receiver.serial, *paired))?;
                Ok(VerifiedTarget::Wireless {
                    receiver,
                    slot: *slot,
                    rf_addr: *rf_addr,
                })
            }
            FrozenTrackerTarget::WifiUdp { .. } => Err(Error::Unsupported),
        }
    }

    fn tracker_slimenrf_capabilities(&self, verified: &VerifiedTarget) -> Result<Outcome, Error> {
        let mut caps = match verified {
            VerifiedTarget::Direct(tracker) => {
                TrackerCapabilities::slime_nrf_usb_direct(tracker.port_id.clone(), tracker.has_mag)
            }
            VerifiedTarget::Wireless {
                receiver,
                slot,
                rf_addr,
            } => {
                let has_mag = self.wireless_has_mag(rf_addr);
                let rx_caps = receiver_capabilities(receiver, (false, false), None);
                TrackerCapabilities::wireless(&rx_caps, receiver.serial.as_ref(), *slot, has_mag)
            }
        };
        let data = caps
            .extensions
            .remove(SLIMENRF_NAMESPACE)
            .unwrap_or_else(|| serde_json::json!({}));
        Ok(Outcome::CustomPayload {
            namespace: SLIMENRF_NAMESPACE.into(),
            data,
        })
    }

    fn wireless_has_mag(&self, rf_addr: &[u8; 6]) -> bool {
        (self.overview)().trackers.iter().any(|row| {
            matches!(
                &row.identity,
                TrackerIdentity::Persistent(HardwareTrackerId::HidRadio { wireless_addr })
                    if wireless_addr == rf_addr
            ) && row.hardware.as_ref().is_some_and(|h| h.has_mag)
        })
    }

    fn dispatch_tracker_under_lease(
        &self,
        target: &FrozenTrackerTarget,
        action: &TrackerAction,
    ) -> Result<Outcome, Error> {
        if matches!(action, TrackerAction::ResetCalibration { scopes } if scopes.is_empty()) {
            return Err(Error::InvalidArgument {
                reason: "select at least one calibration to reset".into(),
            });
        }
        match target {
            FrozenTrackerTarget::DirectSerial {
                port_id,
                port_gen,
                identity,
            } => {
                self.verify_direct_target(port_id, *port_gen, identity)?;
                let line = direct_command(action)?;
                self.calibration.send_direct(target, &line)?;
                Ok(Outcome::Dispatched)
            }
            FrozenTrackerTarget::Wireless { rf_addr, .. } => {
                if requires_mag(action) && !self.wireless_has_mag(rf_addr) {
                    return Err(Error::Unsupported);
                }
                if let TrackerAction::ResetCalibration { scopes } = action {
                    for (index, scope) in scopes.iter().enumerate() {
                        if scopes[..index].contains(scope) {
                            continue;
                        }
                        self.send_wireless_reset(target, *scope)?;
                    }
                    return Ok(Outcome::Dispatched);
                }
                self.send_wireless_action(target, action)
            }
            FrozenTrackerTarget::WifiUdp { .. } => Err(Error::Unsupported),
        }
    }

    fn send_wireless_reset(&self, frozen: &FrozenTrackerTarget, scope: Scope) -> Result<(), Error> {
        let (receiver, target) = verify_wireless_snapshot(self.radio.as_ref(), frozen)?;
        if !receiver_capabilities(&receiver, (false, false), None)
            .remote_tracker_commands
            .reset_scopes
        {
            return Err(Error::Unsupported);
        }
        let command = match scope {
            Scope::Zro => Command::ResetZro,
            Scope::Acc => Command::ResetAcc,
            Scope::Bat => Command::ResetBat,
            Scope::Mag => Command::MagClear,
            Scope::Tcal => Command::ResetTcal,
        };
        self.radio
            .send(&receiver.serial, HidCommand::Tracker { target, command })?;
        Ok(())
    }

    fn send_wireless_action(
        &self,
        frozen: &FrozenTrackerTarget,
        action: &TrackerAction,
    ) -> Result<Outcome, Error> {
        let (receiver, target) = verify_wireless_snapshot(self.radio.as_ref(), frozen)?;
        let commands =
            receiver_capabilities(&receiver, (false, false), None).remote_tracker_commands;
        if !supports_wireless_action(commands, action) {
            return Err(Error::Unsupported);
        }
        let command = wireless_command(action)?;
        let reply = self
            .radio
            .send(&receiver.serial, HidCommand::Tracker { target, command })?;
        if let Command::Wom(operation) = command {
            return wom_outcome(target, operation, &reply);
        }
        // Even an OK from the receiver does not prove application on the tracker.
        Ok(Outcome::Dispatched)
    }
}

fn wom_outcome(
    target: ReceiverTarget,
    operation: WomOperation,
    reply: &CommandReply,
) -> Result<Outcome, Error> {
    let ReceiverTarget::Single(slot) = target else {
        return Err(Error::Unsupported);
    };
    let AckPayload::WomSummary {
        token,
        success_mask,
        failure_mask,
    } = reply.terminal.payload
    else {
        return Ok(Outcome::Dispatched);
    };
    let bit = 1_u32 << slot.get();
    if failure_mask & bit != 0 || success_mask & bit == 0 {
        return Err(Error::Rejected {
            reason: "WOM command failed for this tracker".into(),
        });
    }
    for result in &reply.wom_results {
        if let AckPayload::WomResult {
            tracker,
            value,
            errno,
            token: result_token,
        } = *result
            && tracker == slot
            && token == result_token
        {
            if errno != 0 {
                return Err(Error::Rejected {
                    reason: format!("tracker WOM error {errno}").into(),
                });
            }
            if operation == WomOperation::Query {
                return Ok(Outcome::WomTimeout { minutes: value });
            }
            return Ok(Outcome::Complete);
        }
    }
    Err(Error::Transport {
        reason: "missing matching WOM result".into(),
    })
}

fn requires_mag(action: &TrackerAction) -> bool {
    matches!(
        action,
        TrackerAction::SetMagnetometer { .. }
            | TrackerAction::SetMagnetometerAuto { .. }
            | TrackerAction::ClearMagnetometerCalibration
    ) || matches!(action, TrackerAction::ResetCalibration { scopes } if scopes.contains(&Scope::Mag))
}

fn wireless_command(action: &TrackerAction) -> Result<Command, Error> {
    use TrackerAction as Action;
    Ok(match *action {
        Action::Identify => Command::Ping,
        Action::EnterWomSleep => Command::Wom(WomOperation::Enter),
        Action::QueryWomTimeout => Command::Wom(WomOperation::Query),
        Action::SetWomTimeout { minutes } if (1..=35791).contains(&minutes) => {
            Command::Wom(WomOperation::SetMinutes(minutes))
        }
        Action::SetWomTimeout { .. } => {
            return Err(Error::InvalidArgument {
                reason: "WOM timeout must be 1 through 35791 minutes".into(),
            });
        }
        Action::ResetWomTimeout => Command::Wom(WomOperation::Clear),
        Action::Shutdown => Command::Shutdown,
        Action::Reboot => Command::Reboot,
        Action::SetMagnetometer { enabled: true } => Command::MagOn,
        Action::SetMagnetometer { enabled: false } => Command::MagOff,
        Action::SetMagnetometerAuto { enabled: true } => Command::MagAutoOn,
        Action::SetMagnetometerAuto { enabled: false } => Command::MagAutoOff,
        Action::ClearMagnetometerCalibration => Command::MagClear,
        Action::SetGyroSensitivity {
            x_cdeg,
            y_cdeg,
            z_cdeg,
        } => Command::SensSet([x_cdeg, y_cdeg, z_cdeg]),
        Action::ResetGyroSensitivity => Command::SensReset,
        Action::ScanImu => Command::Scan,
        Action::FusionReset => Command::FusionReset,
        Action::SetTcal { setting, enabled } => match (setting, enabled) {
            (TcalSetting::Compensation, true) => Command::TcalOn,
            (TcalSetting::Compensation, false) => Command::TcalOff,
            (TcalSetting::AutoSampling, true) => Command::TcalAutoOn,
            (TcalSetting::AutoSampling, false) => Command::TcalAutoOff,
            (TcalSetting::OnBoot, true) => Command::TcalBootOn,
            (TcalSetting::OnBoot, false) => Command::TcalBootOff,
        },
        Action::EnterDfu {
            mode: TrackerDfuMode::Uf2,
        } => Command::DfuUf2,
        Action::EnterDfu {
            mode: TrackerDfuMode::Ble,
        } => Command::DfuBleOta,
        Action::SetTestMode { enabled: true, tps } => {
            let tps = tps.unwrap_or(0);
            if tps > 1000 {
                return Err(Error::InvalidArgument {
                    reason: "test mode rate must be 0 through 1000 TPS".into(),
                });
            }
            Command::TestOn { tps }
        }
        Action::SetTestMode { enabled: false, .. } => Command::TestOff,
        Action::SetTdma { enabled: true } => Command::TdmaOn,
        Action::SetTdma { enabled: false } => Command::TdmaOff,
        Action::Meow => Command::Meow,
        // SlimeNRF receivers cannot unpair an arbitrary single tracker.
        Action::Unpair
        | Action::FactoryReset
        | Action::Forget
        | Action::ResetCalibration { .. }
        | Action::Custom { .. } => {
            return Err(Error::Unsupported);
        }
    })
}

fn supports_wireless_action(commands: RemoteTrackerCommands, action: &TrackerAction) -> bool {
    use TrackerAction as Action;
    match *action {
        Action::Identify => commands.identify,
        Action::EnterWomSleep => commands.wom_sleep,
        Action::QueryWomTimeout | Action::SetWomTimeout { .. } | Action::ResetWomTimeout => {
            commands.wom_timeout
        }
        Action::Shutdown => commands.shutdown,
        Action::Reboot => commands.reboot,
        Action::Unpair => commands.unpair,
        Action::Forget | Action::FactoryReset | Action::Custom { .. } => false,
        Action::SetMagnetometer { .. } => commands.mag_toggle,
        Action::SetMagnetometerAuto { .. } => commands.mag_auto,
        Action::ClearMagnetometerCalibration | Action::ResetCalibration { .. } => {
            commands.reset_scopes
        }
        Action::SetGyroSensitivity { .. } | Action::ResetGyroSensitivity => commands.cal_gyro_sens,
        Action::ScanImu => commands.scan_imu,
        Action::FusionReset => commands.fusion_reset,
        Action::SetTcal { .. } => commands.tcal_settings,
        Action::EnterDfu {
            mode: TrackerDfuMode::Uf2,
        } => commands.enter_dfu_uf2,
        Action::EnterDfu {
            mode: TrackerDfuMode::Ble,
        } => commands.enter_dfu_ble,
        Action::SetTestMode { .. } => commands.test_mode,
        Action::SetTdma { .. } => commands.tdma,
        Action::Meow => commands.meow,
    }
}

fn direct_command(action: &TrackerAction) -> Result<Cow<'static, str>, Error> {
    use TrackerAction as Action;
    let command = match *action {
        Action::SetMagnetometer { enabled: true } => "mag on",
        Action::SetMagnetometer { enabled: false } => "mag off",
        Action::SetMagnetometerAuto { enabled: true } => "mag auto on",
        Action::SetMagnetometerAuto { enabled: false } => "mag auto off",
        Action::ClearMagnetometerCalibration => "mag clear",
        Action::SetGyroSensitivity {
            x_cdeg,
            y_cdeg,
            z_cdeg,
        } => {
            let [x, y, z] = [x_cdeg, y_cdeg, z_cdeg].map(|v| f64::from(v) / 100.0);
            return Ok(format!("sens {x:.2},{y:.2},{z:.2}").into());
        }
        Action::ResetGyroSensitivity => "sens reset",
        Action::SetTcal { setting, enabled } => match (setting, enabled) {
            (TcalSetting::Compensation, true) => "tcal on",
            (TcalSetting::Compensation, false) => "tcal off",
            (TcalSetting::AutoSampling, true) => "tcal auto on",
            (TcalSetting::AutoSampling, false) => "tcal auto off",
            (TcalSetting::OnBoot, true) => "tcal boot on",
            (TcalSetting::OnBoot, false) => "tcal boot off",
        },
        Action::EnterDfu {
            mode: TrackerDfuMode::Uf2,
        } => "dfu",
        Action::SetTestMode {
            enabled: true,
            tps: None | Some(0),
        } => "test on",
        Action::SetTestMode {
            enabled: true,
            tps: Some(_),
        } => {
            return Err(Error::InvalidArgument {
                reason: "direct USB test mode uses the tracker's default packet rate".into(),
            });
        }
        Action::SetTestMode { enabled: false, .. } => "test off",
        Action::SetTdma { enabled: true } => "tdma on",
        Action::SetTdma { enabled: false } => "tdma off",
        Action::Meow => "meow",
        _ => return Err(Error::Unsupported),
    };
    Ok(command.into())
}
