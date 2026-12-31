use std::collections::{HashMap, HashSet};
use std::sync::{Arc, mpsc};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use dangofbt_domain::{HardwareTrackerId, TrackerIdentity};
use dangofbt_host_core::{
    CapabilityAvailability, ChannelScope, CustomCommandLease, DeviceActionError as Error,
    DeviceActionOutcome as Outcome, DeviceLeaseGuard, DeviceOperation, DeviceOperationCoordinator,
    HidTapWriteStatus, PairedTrackerNotice, PairingCapability, PairingSessionSnapshot,
    ProtocolFamily, ReceiverAction,
};
use dangofbt_protocol::hid::Command;
use dangofbt_protocol::hid_cmd::{
    HidCmdStatus, HidCommand, ReceiverTarget, RfChannel, TrackerCommand,
};
use dangofbt_state::TrackerSummary;
use dangofbt_transport_slimenrf::{PairedSlotInfo, ReceiverControlSnapshot};
use serde::Deserialize;
use serde_json::Value;

use super::inventory::{MAX_SLOTS, direct_hid, receiver_capabilities};
use super::radio::{COMMAND_TIMEOUT, persistent_id};
use super::{OverviewReader, SlimeNrfProvider};

type Result<T, E = Error> = std::result::Result<T, E>;

const SLIMENRF_NAMESPACE: &str = "slimenrf";

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct TestModePayload {
    enabled: bool,
    #[serde(default)]
    tps: Option<u16>,
}

fn ensure_empty_payload(payload: &Value) -> Result<()> {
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
) -> Result<T> {
    if !payload.is_object() {
        return Err(Error::InvalidArgument {
            reason: format!("invalid {command} payload: expected a JSON object").into(),
        });
    }
    T::deserialize(payload).map_err(|err| Error::InvalidArgument {
        reason: format!("invalid {command} payload: {err}").into(),
    })
}

fn all_test_mode_command(enabled: bool, tps: Option<u16>) -> Result<HidCommand> {
    let command = if enabled {
        let tps = tps.unwrap_or(0);
        if tps > 1000 {
            return Err(Error::InvalidArgument {
                reason: "test mode rate must be 0 through 1000 TPS".into(),
            });
        }
        TrackerCommand::TestOn { tps }
    } else {
        TrackerCommand::TestOff
    };
    Ok(HidCommand::Tracker {
        target: ReceiverTarget::All,
        command,
    })
}

#[derive(Default)]
pub(super) struct ReceiverState(HashMap<Arc<str>, Runtime>);

#[derive(Default)]
struct Runtime {
    channel: Option<u8>,
    pairing: Option<Pairing>,
    completed: Option<Vec<PairedTrackerNotice>>,
}

enum PairingRoster {
    Legacy(Vec<PairedSlotInfo>),
    V3 {
        overview: OverviewReader,
        dongle: Option<Arc<str>>,
        seen: HashSet<[u8; 8]>,
    },
}

fn v3_id(row: &TrackerSummary, serial: &str, dongle: Option<&str>) -> Option<[u8; 8]> {
    let owner = row.dongle_id.as_ref()?.0.as_ref();
    if owner != serial && Some(owner) != dongle {
        return None;
    }
    match row.identity {
        TrackerIdentity::Persistent(HardwareTrackerId::HidRadioV3 { hardware_id }) => {
            Some(hardware_id)
        }
        _ => None,
    }
}

struct Pairing {
    roster: PairingRoster,
    newly_paired: Vec<PairedTrackerNotice>,
    started_at_ms: u64,
    target_count: Option<u8>,
    binary: bool,
    stopping: bool,
    stop: mpsc::Sender<()>,
    worker: Option<JoinHandle<()>>,
}

impl Pairing {
    fn start(
        provider: &SlimeNrfProvider,
        route: &ReceiverControlSnapshot,
        binary: bool,
        target_count: Option<u8>,
        started_at_ms: u64,
        lease: DeviceLeaseGuard,
    ) -> Result<Self> {
        let serial = route.serial.clone();
        let roster = if route.protocol_version == Some(3) {
            let dongle = provider.tap.as_ref().and_then(|tap| {
                tap.devices()
                    .into_iter()
                    .find(|d| d.serial == serial)?
                    .dongle
            });
            let seen = (provider.overview)()
                .trackers
                .iter()
                .filter_map(|row| v3_id(row, &serial, dongle.as_deref()))
                .collect();
            PairingRoster::V3 {
                overview: provider.overview.clone(),
                dongle,
                seen,
            }
        } else {
            PairingRoster::Legacy(route.paired_trackers.clone())
        };
        let radio = provider.radio.clone();
        let (stop, rx) = mpsc::channel();
        // Release the radio even if the UI stops inspecting the receiver before it disconnects.
        let worker = thread::Builder::new()
            .name("receiver-pairing".into())
            .spawn(move || {
                let _lease = lease;
                while rx.recv_timeout(Duration::from_millis(200))
                    == Err(mpsc::RecvTimeoutError::Timeout)
                {
                    if radio
                        .snapshot(&serial)
                        .is_none_or(|current| !Arc::ptr_eq(&current.serial, &serial))
                    {
                        break;
                    }
                }
            })
            .map_err(|err| Error::Transport {
                reason: err.to_string().into(),
            })?;
        Ok(Self {
            roster,
            newly_paired: Vec::new(),
            started_at_ms,
            target_count,
            binary,
            stopping: false,
            stop,
            worker: Some(worker),
        })
    }

    fn observe(&mut self, route: &ReceiverControlSnapshot) {
        match &mut self.roster {
            PairingRoster::Legacy(seen) => {
                for &entry in &route.paired_trackers {
                    if !seen.contains(&entry) {
                        seen.push(entry);
                        self.newly_paired.push(PairedTrackerNotice {
                            persistent_id: persistent_id(entry.rf_addr),
                            slot: entry.slot,
                            rf_addr: entry.rf_addr,
                        });
                    }
                }
            }
            PairingRoster::V3 {
                overview,
                dongle,
                seen,
            } => {
                for row in &overview().trackers {
                    if row.status.is_present()
                        && let Some(hardware_id) = v3_id(row, &route.serial, dongle.as_deref())
                        && seen.insert(hardware_id)
                    {
                        // Only the full eight-byte ID identifies a v3 tracker.
                        let [_, _, a, b, c, d, e, f] = hardware_id;
                        self.newly_paired.push(PairedTrackerNotice {
                            persistent_id: HardwareTrackerId::HidRadioV3 { hardware_id }
                                .to_string()
                                .into(),
                            slot: row
                                .hardware
                                .as_ref()
                                .and_then(|h| h.pairing_id)
                                .unwrap_or(0),
                            rf_addr: [a, b, c, d, e, f],
                        });
                    }
                }
            }
        }
    }
}

impl Drop for Pairing {
    fn drop(&mut self) {
        let _ = self.stop.send(());
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

impl ReceiverState {
    pub(super) fn retain_connections(&mut self, routes: &[ReceiverControlSnapshot]) {
        self.0
            .retain(|serial, _| routes.iter().any(|r| Arc::ptr_eq(serial, &r.serial)));
    }

    fn disconnect_old(&mut self, serial: &str, current: Option<&ReceiverControlSnapshot>) {
        if let Some((old, _)) = self.0.get_key_value(serial)
            && current.is_none_or(|route| !Arc::ptr_eq(old, &route.serial))
        {
            self.0.remove(serial);
        }
    }

    fn current(&mut self, serial: &Arc<str>) -> Option<&mut Runtime> {
        let (key, _) = self.0.get_key_value(serial)?;
        if !Arc::ptr_eq(key, serial) {
            return None;
        }
        self.0.get_mut(serial)
    }

    pub(super) fn observe(
        &mut self,
        route: &ReceiverControlSnapshot,
    ) -> (PairingSessionSnapshot, Vec<PairedTrackerNotice>, Option<u8>) {
        let Some(runtime) = self.current(&route.serial) else {
            return (PairingSessionSnapshot::Idle, Vec::new(), None);
        };
        let pairing = match &mut runtime.pairing {
            Some(session) => {
                session.observe(route);
                PairingSessionSnapshot::Active {
                    receiver_serial: route.serial.as_ref().into(),
                    started_at_ms: session.started_at_ms,
                    target_count: session.target_count,
                    newly_paired: session.newly_paired.clone(),
                }
            }
            None if runtime.completed.is_some() => PairingSessionSnapshot::Completed,
            None => PairingSessionSnapshot::Idle,
        };
        (
            pairing,
            runtime.completed.clone().unwrap_or_default(),
            runtime.channel,
        )
    }
}

impl SlimeNrfProvider {
    pub(super) fn execute_receiver(
        &self,
        coordinator: &DeviceOperationCoordinator,
        serial: &str,
        action: ReceiverAction,
    ) -> Result<Outcome> {
        let route = self.radio.snapshot(serial);
        self.receivers
            .lock()
            .expect("receiver state poisoned")
            .disconnect_old(serial, route.as_ref());
        if let ReceiverAction::Custom {
            namespace,
            command,
            lease,
            payload,
        } = action
        {
            return self.execute_receiver_custom(
                coordinator,
                serial,
                route.as_ref(),
                &namespace,
                &command,
                lease,
                &payload,
            );
        }
        let route = route.ok_or(Error::NotConnected)?;
        if direct_hid(&route) {
            return Err(Error::Unsupported);
        }
        if action == ReceiverAction::StopPairing {
            return self.stop_pairing(&route);
        }
        let operation = match action {
            ReceiverAction::StartPairing { .. }
            | ReceiverAction::ClearAllPairings
            | ReceiverAction::AddPairing { .. }
            | ReceiverAction::RemovePairing { .. } => DeviceOperation::Pairing,
            ReceiverAction::StartRssiScan => DeviceOperation::RssiScan,
            ReceiverAction::SetChannel { .. }
            | ReceiverAction::ClearChannel { .. }
            | ReceiverAction::SetAutoChannel { .. } => DeviceOperation::ChannelMigration,
            _ => DeviceOperation::DeviceAction,
        };
        let lease = coordinator.try_acquire_receiver(serial, operation)?;
        let channels = match action {
            ReceiverAction::StartRssiScan | ReceiverAction::SetAutoChannel { .. } => {
                self.consoles.channels(serial)
            }
            ReceiverAction::StartPairing { .. } | ReceiverAction::ClearAllPairings
                if route.binary_cmd_supported != Some(true)
                    || route.input_only
                    || route.protocol_version == Some(3) =>
            {
                self.consoles.channels(serial)
            }
            _ => (false, false),
        };
        let live = self.radio.snapshot(serial).ok_or(Error::NotConnected)?;
        if !Arc::ptr_eq(&route.serial, &live.serial) {
            return Err(Error::TargetChanged);
        }
        let caps = receiver_capabilities(&live, channels, None);
        let binary = matches!(caps.pairing, PairingCapability::FullBinary { .. });
        let mut channel_update = None;
        let command = match action {
            ReceiverAction::StartPairing { target_count }
                if binary || caps.pairing == PairingCapability::ConsoleOnly =>
            {
                if matches!(target_count, Some(0)) || target_count.is_some_and(|n| n > MAX_SLOTS) {
                    return Err(Error::InvalidArgument {
                        reason: "pairing count must be 1 through 16".into(),
                    });
                }
                let session = Pairing::start(
                    self,
                    &live,
                    binary,
                    target_count,
                    self.epoch.elapsed().as_millis() as u64,
                    lease,
                )?;
                if binary {
                    self.radio.send(
                        serial,
                        HidCommand::Pair {
                            count: target_count.unwrap_or(0),
                        },
                    )?;
                } else if let Some(count) = target_count {
                    self.consoles.send(serial, &format!("pair {count}"))?;
                } else {
                    self.consoles.send(serial, "pair")?;
                }
                let current = self.radio.snapshot(serial).ok_or(Error::NotConnected)?;
                if !Arc::ptr_eq(&live.serial, &current.serial) {
                    return Err(Error::TargetChanged);
                }
                let mut state = self.receivers.lock().expect("receiver state poisoned");
                let runtime = state.0.entry(live.serial).or_default();
                runtime.pairing = Some(session);
                runtime.completed = None;
                return Ok(Outcome::Accepted);
            }
            ReceiverAction::ClearAllPairings if binary => HidCommand::Clear,
            ReceiverAction::ClearAllPairings
                if caps.family == ProtocolFamily::SlimeNrfV3
                    && caps.actions.clear_all_pairings
                    && self.tap.is_some() =>
            {
                let outcome = self.clear_v3(serial)?;
                self.forget_pairings(&live.serial, None);
                return Ok(outcome);
            }
            ReceiverAction::ClearAllPairings if caps.pairing == PairingCapability::ConsoleOnly => {
                self.consoles.send(serial, "clear")?;
                if caps.family == ProtocolFamily::SlimeNrfLegacy {
                    live.invalidate_legacy_pairings(None);
                }
                self.forget_pairings(&live.serial, None);
                return Ok(Outcome::Dispatched);
            }
            ReceiverAction::AddPairing { rf_addr } if binary => {
                let [a, b, c, d, e, f] = rf_addr;
                let address = u64::from_be_bytes([0, 0, a, b, c, d, e, f]);
                if address == 0 || address == 0xffff_ffff_ffff {
                    return Err(Error::InvalidArgument {
                        reason: "invalid tracker address".into(),
                    });
                }
                HidCommand::Add { address }
            }
            ReceiverAction::RemovePairing { slot, rf_addr } if binary => {
                if !live
                    .paired_trackers
                    .contains(&PairedSlotInfo { slot, rf_addr })
                {
                    return Err(Error::TargetChanged);
                }
                // OP_REMOVE has no slot argument. It always removes the last registration.
                if live.paired_trackers.iter().any(|paired| paired.slot > slot) {
                    return Err(Error::BlockedByPolicy {
                        reason: "only the last paired slot can be removed".into(),
                    });
                }
                HidCommand::Remove
            }
            ReceiverAction::SetChannel { scope, channel } if binary => {
                let rf = RfChannel::new(channel).ok_or_else(|| Error::InvalidArgument {
                    reason: "RF channel must be 0 through 100".into(),
                })?;
                channel_update = Some(Some(channel));
                match scope {
                    ChannelScope::Local => HidCommand::ChannelSet(rf),
                    ChannelScope::CoordinatedAll => HidCommand::TrackerChannelAll(rf),
                }
            }
            ReceiverAction::ClearChannel { scope } if binary => {
                channel_update = Some(None);
                match scope {
                    ChannelScope::Local => HidCommand::ChannelClear,
                    ChannelScope::CoordinatedAll => HidCommand::TrackerChannelClear,
                }
            }
            ReceiverAction::StartRssiScan
                if caps.rssi_scan == CapabilityAvailability::Available =>
            {
                self.consoles
                    .start_scan(self.radio.clone(), live.serial, lease)?;
                return Ok(Outcome::Accepted);
            }
            ReceiverAction::SetAutoChannel { enabled }
                if caps.auto_channel == CapabilityAvailability::Available =>
            {
                self.consoles.set_auto(&live.serial, enabled)?;
                return Ok(Outcome::Dispatched);
            }
            ReceiverAction::SetAllTestMode { enabled, tps }
                if binary && caps.remote_tracker_commands.test_mode =>
            {
                all_test_mode_command(enabled, tps)?
            }
            ReceiverAction::Reboot if binary && caps.actions.reboot => HidCommand::Reboot,
            ReceiverAction::EnterDfu if binary && caps.actions.enter_dfu => {
                HidCommand::Dfu { ota: false }
            }
            _ => return Err(Error::Unsupported),
        };
        let reply = self.radio.send(serial, command)?;
        if reply.terminal.status != HidCmdStatus::Ok {
            return Ok(Outcome::Accepted);
        }
        match action {
            ReceiverAction::ClearAllPairings => self.forget_pairings(&live.serial, None),
            ReceiverAction::RemovePairing { slot, rf_addr } => {
                self.forget_pairings(&live.serial, Some(PairedSlotInfo { slot, rf_addr }));
            }
            _ => {}
        }
        if let Some(channel) = channel_update {
            self.consoles.invalidate_scan_channel(&live.serial);
            self.receivers
                .lock()
                .expect("receiver state poisoned")
                .0
                .entry(live.serial)
                .or_default()
                .channel = channel;
        }
        Ok(Outcome::Complete)
    }

    #[allow(
        clippy::too_many_arguments,
        reason = "internal helper mirrors ReceiverAction::Custom fields and live route snapshot"
    )]
    fn execute_receiver_custom(
        &self,
        coordinator: &DeviceOperationCoordinator,
        serial: &str,
        route: Option<&ReceiverControlSnapshot>,
        namespace: &str,
        command: &str,
        lease: CustomCommandLease,
        payload: &Value,
    ) -> Result<Outcome> {
        let _lease = coordinator.try_acquire_receiver_custom(serial, lease)?;
        let live = self.radio.snapshot(serial).ok_or(Error::NotConnected)?;
        if let Some(route) = route
            && !Arc::ptr_eq(&route.serial, &live.serial)
        {
            return Err(Error::TargetChanged);
        }
        if direct_hid(&live) {
            return Err(Error::Unsupported);
        }
        if namespace != SLIMENRF_NAMESPACE {
            return Err(Error::Unsupported);
        }
        match command {
            "capabilities" => {
                ensure_empty_payload(payload)?;
                let channels = self.consoles.channels(serial);
                let firmware = self.firmware.as_ref().and_then(|read| read(serial, None));
                let mut caps = receiver_capabilities(&live, channels, firmware.as_ref());
                let data = caps
                    .extensions
                    .remove(SLIMENRF_NAMESPACE)
                    .unwrap_or_else(|| serde_json::json!({}));
                Ok(Outcome::CustomPayload {
                    namespace: SLIMENRF_NAMESPACE.into(),
                    data,
                })
            }
            "setAllTestMode" => {
                let caps = receiver_capabilities(&live, (false, false), None);
                let binary = matches!(caps.pairing, PairingCapability::FullBinary { .. });
                if !(binary && caps.remote_tracker_commands.test_mode) {
                    return Err(Error::Unsupported);
                }
                if lease == CustomCommandLease::SharedRead {
                    return Err(Error::InvalidArgument {
                        reason: "slimenrf setAllTestMode requires an exclusive lease".into(),
                    });
                }
                let parsed: TestModePayload = parse_object_payload("setAllTestMode", payload)?;
                let wire_command = all_test_mode_command(parsed.enabled, parsed.tps)?;
                let reply = self.radio.send(serial, wire_command)?;
                if reply.terminal.status != HidCmdStatus::Ok {
                    Ok(Outcome::Accepted)
                } else {
                    Ok(Outcome::Complete)
                }
            }
            "relayDiagnostics" => Err(Error::Unsupported),
            _ => Err(Error::Unsupported),
        }
    }

    fn forget_pairings(&self, serial: &Arc<str>, removed: Option<PairedSlotInfo>) {
        let mut state = self.receivers.lock().expect("receiver state poisoned");
        let Some(runtime) = state.current(serial) else {
            return;
        };
        if let Some(removed) = removed {
            if let Some(completed) = &mut runtime.completed {
                completed.retain(|t| t.slot != removed.slot || t.rf_addr != removed.rf_addr);
            }
        } else {
            runtime.completed = None;
        }
    }

    fn stop_pairing(&self, route: &ReceiverControlSnapshot) -> Result<Outcome> {
        let serial = &route.serial;
        let binary = {
            let mut state = self.receivers.lock().expect("receiver state poisoned");
            let session = state
                .current(serial)
                .and_then(|runtime| runtime.pairing.as_mut())
                .ok_or_else(|| Error::InvalidArgument {
                    reason: "no active pairing session".into(),
                })?;
            if session.stopping {
                return Err(Error::Busy {
                    operation: DeviceOperation::Pairing,
                });
            }
            session.stopping = true;
            session.binary
        };
        let result = if binary {
            self.radio.send(serial, HidCommand::ExitPair).map(|reply| {
                if reply.terminal.status == HidCmdStatus::Ok {
                    Outcome::Complete
                } else {
                    Outcome::Accepted
                }
            })
        } else {
            self.consoles
                .send(serial, "exit")
                .map(|()| Outcome::Dispatched)
        };
        let current = self.radio.snapshot(serial);
        let mut state = self.receivers.lock().expect("receiver state poisoned");
        let runtime = state.current(serial).ok_or(Error::TargetChanged)?;
        let session = runtime
            .pairing
            .as_mut()
            .filter(|s| s.stopping)
            .ok_or(Error::TargetChanged)?;
        session.stopping = false;
        let current = current.ok_or(Error::NotConnected)?;
        if !Arc::ptr_eq(serial, &current.serial) {
            return Err(Error::TargetChanged);
        }
        session.observe(&current);
        if matches!(result, Ok(Outcome::Complete | Outcome::Dispatched)) {
            runtime.completed = Some(std::mem::take(&mut session.newly_paired));
            let finished = runtime.pairing.take();
            drop(state);
            drop(finished);
        }
        result
    }

    fn clear_v3(&self, serial: &str) -> Result<Outcome> {
        let tap = self.tap.as_ref().ok_or(Error::Unsupported)?;
        let report = Command::ClearPairing {
            seq: 1,
            tracker: None,
        }
        .encode();
        let write = tap.send(serial, &report).map_err(|err| Error::Transport {
            reason: err.to_string().into(),
        })?;
        match write.wait(COMMAND_TIMEOUT) {
            Some(HidTapWriteStatus::Written(n)) if n as usize == report.len() => {
                Ok(Outcome::Dispatched)
            }
            None => Err(Error::TimedOut),
            Some(HidTapWriteStatus::NotWritten) => Err(Error::NotConnected),
            Some(status) => Err(Error::Transport {
                reason: format!("v3 clear pairing write: {status:?}").into(),
            }),
        }
    }
}
