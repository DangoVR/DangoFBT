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
const WIRELESS_COMMAND_TIMEOUT: Duration = Duration::from_secs(12);

fn command_timeout(command: HidCommand) -> Duration {
    // Wireless tracker commands wait up to a 5s firmware confirmation window plus relay switch latency.
    if matches!(
        command,
        HidCommand::Tracker { .. }
            | HidCommand::TrackerChannelAll(_)
            | HidCommand::TrackerChannelClear
    ) {
        WIRELESS_COMMAND_TIMEOUT
    } else {
        COMMAND_TIMEOUT
    }
}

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

pub(super) fn classify_reply(
    command: HidCommand,
    reply: CommandReply,
) -> Result<CommandReply, Error> {
    match reply.terminal.status {
        HidCmdStatus::Ok | HidCmdStatus::Queued | HidCmdStatus::Started => Ok(reply),
        // All-target test mode updates the receiver's sticky policy even when 0 active trackers ack.
        HidCmdStatus::NotFound
            if matches!(
                command,
                HidCommand::Tracker {
                    target: ReceiverTarget::All,
                    command: TrackerCommand::TestOn { .. } | TrackerCommand::TestOff,
                }
            ) =>
        {
            Ok(reply)
        }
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

impl Radio for ReceiverControlRoutes {
    fn snapshots(&self) -> Vec<ReceiverControlSnapshot> {
        self.snapshots()
    }

    fn snapshot(&self, serial: &str) -> Option<ReceiverControlSnapshot> {
        self.snapshot(serial)
    }

    fn send(&self, serial: &str, command: HidCommand) -> Result<CommandReply, Error> {
        let reply = self
            .send_command(serial, command, command_timeout(command))
            .map_err(control_error)?;
        classify_reply(command, reply)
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

pub(super) fn verify_wireless_snapshot(
    radio: &dyn Radio,
    target: &FrozenTrackerTarget,
) -> Result<(ReceiverControlSnapshot, ReceiverTarget), Error> {
    let FrozenTrackerTarget::Wireless {
        receiver_serial,
        slot,
        ..
    } = target
    else {
        return Err(Error::Unsupported);
    };
    let receiver = radio.snapshot(receiver_serial).ok_or(Error::NotConnected)?;
    if receiver.protocol_version != Some(2)
        || receiver.input_only
        || receiver.is_direct_tracker()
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
    Ok((receiver, single))
}

pub(crate) fn verify_wireless(
    radio: &dyn Radio,
    target: &FrozenTrackerTarget,
) -> Result<(Arc<str>, ReceiverTarget), Error> {
    let (receiver, single) = verify_wireless_snapshot(radio, target)?;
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

    #[test]
    fn wireless_commands_use_extended_timeout_and_local_commands_stay_short() {
        use dangofbt_protocol::hid_cmd::RfChannel;
        for command in [
            HidCommand::Tracker {
                target: ReceiverTarget::All,
                command: TrackerCommand::TestOn { tps: 0 },
            },
            HidCommand::Tracker {
                target: ReceiverTarget::single(0).unwrap(),
                command: TrackerCommand::TestOn { tps: 0 },
            },
            HidCommand::Tracker {
                target: ReceiverTarget::single(0).unwrap(),
                command: TrackerCommand::CalibrateZro,
            },
            HidCommand::TrackerChannelAll(RfChannel::new(10).unwrap()),
            HidCommand::TrackerChannelClear,
        ] {
            assert_eq!(
                command_timeout(command),
                Duration::from_secs(12),
                "{command:?}"
            );
        }
        for command in [
            HidCommand::Reboot,
            HidCommand::Pair { count: 1 },
            HidCommand::Nop,
            HidCommand::ChannelSet(RfChannel::new(10).unwrap()),
            HidCommand::ChannelClear,
            HidCommand::Add { address: 1 },
            HidCommand::Remove,
            HidCommand::Clear,
            HidCommand::Dfu { ota: false },
        ] {
            assert_eq!(
                command_timeout(command),
                Duration::from_secs(5),
                "{command:?}"
            );
        }
    }

    #[test]
    fn classify_reply_allows_not_found_for_all_target_test_mode_only() {
        use dangofbt_protocol::hid_cmd::{AckPayload, HidCmdAck};
        let reply = |status| CommandReply {
            terminal: HidCmdAck {
                seq: 1,
                opcode: 0x1f,
                status,
                payload: AckPayload::None,
            },
            wom_results: Vec::new(),
        };
        for command in [
            HidCommand::Tracker {
                target: ReceiverTarget::All,
                command: TrackerCommand::TestOn { tps: 0 },
            },
            HidCommand::Tracker {
                target: ReceiverTarget::All,
                command: TrackerCommand::TestOff,
            },
        ] {
            let ok = classify_reply(command, reply(HidCmdStatus::NotFound)).unwrap();
            assert_eq!(ok.terminal.status, HidCmdStatus::NotFound);
        }
        for command in [
            HidCommand::Tracker {
                target: ReceiverTarget::single(0).unwrap(),
                command: TrackerCommand::TestOn { tps: 0 },
            },
            HidCommand::Tracker {
                target: ReceiverTarget::single(0).unwrap(),
                command: TrackerCommand::TestOff,
            },
        ] {
            assert!(matches!(
                classify_reply(command, reply(HidCmdStatus::NotFound)),
                Err(Error::Rejected { .. })
            ));
        }
        assert_eq!(
            classify_reply(
                HidCommand::Tracker {
                    target: ReceiverTarget::single(0).unwrap(),
                    command: TrackerCommand::CalibrateZro,
                },
                reply(HidCmdStatus::NotFound)
            ),
            Err(Error::TimedOut)
        );
    }
}
