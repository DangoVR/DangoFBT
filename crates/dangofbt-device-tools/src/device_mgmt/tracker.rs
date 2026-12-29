use std::borrow::Cow;

use dangofbt_domain::{HardwareTrackerId, TrackerIdentity};
use dangofbt_host_core::{
    CalibrationResetScope as Scope, DeviceActionError as Error, DeviceActionOutcome as Outcome,
    DeviceOperation, DeviceOperationCoordinator, FrozenTrackerTarget, RemoteTrackerCommands,
    TcalSetting, TrackerAction, TrackerDfuMode,
};
use dangofbt_protocol::hid_cmd::{
    AckPayload, HidCommand, ReceiverTarget, TrackerCommand as Command, WomOperation,
};
use dangofbt_transport_slimenrf::CommandReply;

use super::SlimeNrfProvider;
use super::inventory::receiver_capabilities;
use super::radio::verify_wireless_snapshot;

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

    pub(super) fn execute_tracker(
        &self,
        coordinator: &DeviceOperationCoordinator,
        target: &FrozenTrackerTarget,
        action: &TrackerAction,
    ) -> Result<Outcome, Error> {
        let _lease = coordinator.try_acquire_tracker(target, DeviceOperation::DeviceAction)?;
        if matches!(action, TrackerAction::ResetCalibration { scopes } if scopes.is_empty()) {
            return Err(Error::InvalidArgument {
                reason: "select at least one calibration to reset".into(),
            });
        }
        match target {
            FrozenTrackerTarget::DirectSerial { .. } => {
                self.calibration
                    .send_direct(target, &direct_command(action)?)?;
                Ok(Outcome::Dispatched)
            }
            FrozenTrackerTarget::Wireless { rf_addr, .. } => {
                if requires_mag(action) && !(self.overview)().trackers.iter().any(|row| {
                    matches!(&row.identity, TrackerIdentity::Persistent(HardwareTrackerId::HidRadio { wireless_addr }) if wireless_addr == rf_addr)
                        && row.hardware.as_ref().is_some_and(|h| h.has_mag)
                }) {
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
        | Action::ResetCalibration { .. } => {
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
        Action::Forget | Action::FactoryReset => false,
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
