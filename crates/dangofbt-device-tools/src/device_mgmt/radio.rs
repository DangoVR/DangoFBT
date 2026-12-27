use std::sync::{Arc, mpsc};
use std::time::Duration;

use dangofbt_domain::HardwareTrackerId;
use dangofbt_host_core::{DeviceActionError as Error, DeviceOperation, FrozenTrackerTarget};
use dangofbt_protocol::hid_cmd::{HidCmdStatus, HidCommand, ReceiverTarget, TrackerCommand};
use dangofbt_transport_slimenrf::{
    CommandReply, PairedSlotInfo, ReceiverControlError, ReceiverControlRoutes,
    ReceiverControlSnapshot, TrackerEvent,
};

pub(super) const COMMAND_TIMEOUT: Duration = Duration::from_secs(5);

pub(crate) trait Radio: Send + Sync {
    fn snapshots(&self) -> Vec<ReceiverControlSnapshot>;
    fn snapshot(&self, serial: &str) -> Option<ReceiverControlSnapshot>;
    fn send(&self, serial: &str, command: HidCommand) -> Result<CommandReply, Error>;
    fn subscribe_tracker_events(&self) -> mpsc::Receiver<TrackerEvent>;
}

fn control_error(error: ReceiverControlError) -> Error {
    match error {
        ReceiverControlError::NotConnected => Error::NotConnected,
        ReceiverControlError::Timeout => Error::TimedOut,
        ReceiverControlError::Unsupported => Error::Unsupported,
        ReceiverControlError::InvalidReport(reason) => Error::InvalidArgument {
            reason: reason.0.into(),
        },
        ReceiverControlError::Busy => Error::Busy {
            operation: DeviceOperation::DeviceAction,
        },
        ReceiverControlError::Write(_) => Error::Transport {
            reason: error.to_string().into(),
        },
    }
}

impl Radio for ReceiverControlRoutes {
    fn snapshots(&self) -> Vec<ReceiverControlSnapshot> {
        self.snapshots()
    }

    fn snapshot(&self, serial: &str) -> Option<ReceiverControlSnapshot> {
        self.snapshot(serial)
    }

    fn send(&self, serial: &str, command: HidCommand) -> Result<CommandReply, Error> {
        let reply = self
            .send_command(serial, command, COMMAND_TIMEOUT)
            .map_err(control_error)?;
        match reply.terminal.status {
            HidCmdStatus::Ok | HidCmdStatus::Queued | HidCmdStatus::Started => Ok(reply),
            HidCmdStatus::NotSupported => Err(Error::Unsupported),
            // A relay confirmation timeout is not a tracker-side calibration rejection.
            HidCmdStatus::NotFound
                if matches!(
                    command,
                    HidCommand::Tracker {
                        command: TrackerCommand::CalibrateZro
                            | TrackerCommand::CalibrateAccel
                            | TrackerCommand::SensAuto { .. }
                            | TrackerCommand::MagCal
                            | TrackerCommand::TcalHeatStart,
                        ..
                    }
                ) =>
            {
                Err(Error::TimedOut)
            }
            status => Err(Error::Rejected {
                reason: format!("receiver returned {status:?}").into(),
            }),
        }
    }

    fn subscribe_tracker_events(&self) -> mpsc::Receiver<TrackerEvent> {
        self.subscribe_tracker_events()
    }
}

pub(super) fn persistent_id(rf_addr: [u8; 6]) -> Box<str> {
    HardwareTrackerId::HidRadio {
        wireless_addr: rf_addr,
    }
    .to_string()
    .into()
}

pub(super) fn wireless_target(serial: &str, paired: PairedSlotInfo) -> FrozenTrackerTarget {
    FrozenTrackerTarget::Wireless {
        receiver_serial: serial.into(),
        slot: paired.slot,
        rf_addr: paired.rf_addr,
        persistent_id: persistent_id(paired.rf_addr),
    }
}

pub(crate) fn verify_wireless(
    radio: &dyn Radio,
    target: &FrozenTrackerTarget,
) -> Result<(Arc<str>, ReceiverTarget), Error> {
    let FrozenTrackerTarget::Wireless {
        receiver_serial,
        slot,
        ..
    } = target
    else {
        return Err(Error::Unsupported);
    };
    let receiver = radio.snapshot(receiver_serial).ok_or(Error::NotConnected)?;
    if receiver.input_only
        || receiver.protocol_version == Some(3)
        || receiver.binary_cmd_supported != Some(true)
    {
        return Err(Error::Unsupported);
    }
    let paired = receiver
        .paired_trackers
        .iter()
        .find(|p| p.slot == *slot)
        .ok_or(Error::TargetChanged)?;
    target.verify(&wireless_target(&receiver.serial, *paired))?;
    let single = ReceiverTarget::single(*slot).ok_or(Error::TargetChanged)?;
    Ok((receiver.serial, single))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn receiver_contention_is_distinct_from_a_failed_write() {
        assert_eq!(
            control_error(ReceiverControlError::Busy),
            Error::Busy {
                operation: DeviceOperation::DeviceAction,
            }
        );
        assert!(matches!(
            control_error(ReceiverControlError::Write(std::io::Error::other(
                "offline"
            ))),
            Error::Transport { .. }
        ));
    }
}
