use serde_json::json;

use super::{
    ChannelScope, CustomCommandLease, DeviceAction, DeviceActionError, DeviceActionOutcome,
    DeviceOperation, FirmwareCandidateSnapshot, FrozenTrackerTarget, ManagedDeviceId,
    PairingSessionSnapshot, ReceiverAction, ReceiverCapabilities, ReceiverManagementSnapshot,
    TrackerAction,
};

#[test]
fn firmware_candidates_without_build_metadata_keep_their_wire_format() {
    let wire = json!({
        "target": {"receiver": {"family": "slimeNrfCustom", "serial": "rx1"}},
        "method": "esbOta",
        "kind": "application",
        "boardId": "promicro_uf2/nrf52840",
        "currentVersion": "1.2.3"
    });
    let candidate: FirmwareCandidateSnapshot = serde_json::from_value(wire.clone()).unwrap();
    assert_eq!(json!(candidate), wire);
}

#[test]
fn queued_command_rejects_a_reused_radio_slot() {
    let wire = json!({"tracker": {
        "target": {"wireless": {
            "receiverSerial": "rx1", "slot": 0, "rfAddr": [1, 2, 3, 4, 5, 6], "persistentId": "imu1"
        }},
        "action": {"setWomTimeout": {"minutes": 15}}
    }});
    let command: DeviceAction = serde_json::from_value(wire.clone()).unwrap();
    assert_eq!(json!(command), wire);
    let DeviceAction::Tracker { target, action } = command else {
        panic!("expected a tracker command");
    };
    assert_eq!(action, TrackerAction::SetWomTimeout { minutes: 15 });
    let mut current = target.clone();
    assert_eq!(target.verify(&current), Ok(()));
    let FrozenTrackerTarget::Wireless { rf_addr, .. } = &mut current else {
        panic!("expected a radio route");
    };
    rf_addr[0] = 7;
    assert_eq!(
        target.verify(&current),
        Err(DeviceActionError::TargetChanged)
    );
}

#[test]
fn port_reenumeration_and_wifi_address_changes_invalidate_pending_writes() {
    let usb = |port_gen| FrozenTrackerTarget::DirectSerial {
        port_id: "COM3".into(),
        port_gen,
        identity: "usb-1".into(),
    };
    assert_eq!(
        usb(2).verify(&usb(3)),
        Err(DeviceActionError::TargetChanged)
    );
    assert_eq!(
        json!(usb(3).device_id()),
        json!({"wiredUsbTracker": {"identity": "usb-1", "portGen": 3}})
    );

    let wifi = |host: &str| FrozenTrackerTarget::WifiUdp {
        device_id: "udp-1".into(),
        host: host.into(),
    };
    let queued = wifi("192.0.2.1");
    let current = wifi("192.0.2.2");
    assert_eq!(queued.device_id(), current.device_id());
    assert_eq!(
        current.device_id(),
        ManagedDeviceId::Tracker {
            persistent_id: "udp-1".into()
        }
    );
    assert_eq!(
        queued.verify(&current),
        Err(DeviceActionError::TargetChanged)
    );
}

#[test]
fn channel_zero_and_clear_are_distinct_receiver_requests() {
    let request = |action| DeviceAction::Receiver {
        receiver_serial: "rx1".into(),
        action,
    };
    let scope = ChannelScope::CoordinatedAll;
    let set = request(ReceiverAction::SetChannel { scope, channel: 0 });
    assert_eq!(
        json!(set),
        json!({"receiver": {
            "receiverSerial": "rx1",
            "action": {"setChannel": {"scope": "coordinatedAll", "channel": 0}}
        }})
    );
    let clear = request(ReceiverAction::ClearChannel { scope });
    assert_eq!(
        json!(clear)["receiver"]["action"],
        json!({"clearChannel": {"scope": "coordinatedAll"}})
    );
}

#[test]
fn receiver_snapshot_distinguishes_unknown_slots_from_an_empty_table() {
    let mut wire = json!({
        "serial": "usb-1", "online": true, "firmwareVersion": null,
        "capabilities": ReceiverCapabilities::slime_nrf_legacy(Default::default()),
        "pairing": "completed", "rssiScan": "idle",
        "channel": {"currentChannel": null, "autoChannel": null, "onlineTrackers": 0}
    });
    let legacy: ReceiverManagementSnapshot = serde_json::from_value(wire.clone()).unwrap();
    assert_eq!(legacy.paired_slot_count, None);
    assert_eq!(json!(legacy), wire);

    wire["dongleId"] = json!("radio-1");
    wire["pairedSlotCount"] = json!(0);
    wire["lastPaired"] = json!([{"persistentId": "imu1", "slot": 0, "rfAddr": [1, 2, 3, 4, 5, 6]}]);
    let current: ReceiverManagementSnapshot = serde_json::from_value(wire.clone()).unwrap();
    assert_eq!(current.dongle_id.as_deref(), Some("radio-1"));
    assert_eq!(current.paired_slot_count, Some(0));
    assert_eq!(current.last_paired[0].rf_addr, [1, 2, 3, 4, 5, 6]);
    assert_eq!(json!(current), wire);
}

#[test]
fn pairing_progress_retains_the_registered_radio_identity() {
    let wire = json!({"active": {
        "receiverSerial": "rx2", "startedAtMs": 1250, "targetCount": null,
        "newlyPaired": [{"persistentId": "imu2", "slot": 1, "rfAddr": [6, 5, 4, 3, 2, 1]}]
    }});
    let snapshot: PairingSessionSnapshot = serde_json::from_value(wire.clone()).unwrap();
    assert_eq!(json!(snapshot), wire);
}

#[test]
fn debug_and_receiver_test_mode_actions_round_trip_in_camel_case() {
    let all_on = DeviceAction::Receiver {
        receiver_serial: "rx1".into(),
        action: ReceiverAction::SetAllTestMode {
            enabled: true,
            tps: Some(250),
        },
    };
    assert_eq!(
        json!(all_on),
        json!({"receiver": {
            "receiverSerial": "rx1",
            "action": {"setAllTestMode": {"enabled": true, "tps": 250}}
        }})
    );
    assert_eq!(
        serde_json::from_value::<DeviceAction>(json!(all_on)).unwrap(),
        all_on
    );
    let all_off_omitted: ReceiverAction =
        serde_json::from_value(json!({"setAllTestMode": {"enabled": false}})).unwrap();
    assert_eq!(
        all_off_omitted,
        ReceiverAction::SetAllTestMode {
            enabled: false,
            tps: None,
        }
    );

    let target = FrozenTrackerTarget::Wireless {
        receiver_serial: "rx1".into(),
        slot: 2,
        rf_addr: [1, 2, 3, 4, 5, 6],
        persistent_id: "imu1".into(),
    };
    for (action, wire_action) in [
        (
            TrackerAction::SetTestMode {
                enabled: true,
                tps: Some(200),
            },
            json!({"setTestMode": {"enabled": true, "tps": 200}}),
        ),
        (
            TrackerAction::SetTestMode {
                enabled: false,
                tps: None,
            },
            json!({"setTestMode": {"enabled": false, "tps": null}}),
        ),
        (
            TrackerAction::SetTdma { enabled: true },
            json!({"setTdma": {"enabled": true}}),
        ),
        (
            TrackerAction::SetTdma { enabled: false },
            json!({"setTdma": {"enabled": false}}),
        ),
        (TrackerAction::Meow, json!("meow")),
    ] {
        let wrapped = DeviceAction::Tracker {
            target: target.clone(),
            action,
        };
        assert_eq!(json!(wrapped)["tracker"]["action"], wire_action);
        assert_eq!(
            serde_json::from_value::<DeviceAction>(json!(wrapped)).unwrap(),
            wrapped
        );
    }
    let test_omitted: TrackerAction =
        serde_json::from_value(json!({"setTestMode": {"enabled": true}})).unwrap();
    assert_eq!(
        test_omitted,
        TrackerAction::SetTestMode {
            enabled: true,
            tps: None,
        }
    );
}

#[test]
fn custom_actions_leases_and_outcomes_round_trip_in_camel_case() {
    for (lease, wire) in [
        (CustomCommandLease::SharedRead, json!("sharedRead")),
        (
            CustomCommandLease::ExclusiveControl,
            json!("exclusiveControl"),
        ),
        (
            CustomCommandLease::ExclusiveSession,
            json!("exclusiveSession"),
        ),
    ] {
        assert_eq!(json!(lease), wire);
        assert_eq!(
            serde_json::from_value::<CustomCommandLease>(wire).unwrap(),
            lease
        );
    }

    assert_eq!(
        json!(DeviceOperation::CustomSession),
        json!("customSession")
    );
    assert_eq!(
        serde_json::from_value::<DeviceOperation>(json!("customSession")).unwrap(),
        DeviceOperation::CustomSession
    );

    let rx_custom = DeviceAction::Receiver {
        receiver_serial: "rx1".into(),
        action: ReceiverAction::Custom {
            namespace: "slimenrf".into(),
            command: "setAllTestMode".into(),
            lease: CustomCommandLease::ExclusiveControl,
            payload: json!({"enabled": true, "tps": 250}),
        },
    };
    let rx_wire = json!({
        "receiver": {
            "receiverSerial": "rx1",
            "action": {
                "custom": {
                    "namespace": "slimenrf",
                    "command": "setAllTestMode",
                    "lease": "exclusiveControl",
                    "payload": {"enabled": true, "tps": 250}
                }
            }
        }
    });
    assert_eq!(json!(rx_custom), rx_wire);
    assert_eq!(
        serde_json::from_value::<DeviceAction>(rx_wire).unwrap(),
        rx_custom
    );

    let rx_omitted_payload: ReceiverAction = serde_json::from_value(json!({
        "custom": {
            "namespace": "slimenrf",
            "command": "capabilities",
            "lease": "sharedRead"
        }
    }))
    .unwrap();
    assert_eq!(
        rx_omitted_payload,
        ReceiverAction::Custom {
            namespace: "slimenrf".into(),
            command: "capabilities".into(),
            lease: CustomCommandLease::SharedRead,
            payload: serde_json::Value::Null,
        }
    );

    let tr_custom = DeviceAction::Tracker {
        target: FrozenTrackerTarget::DirectSerial {
            port_id: "COM3".into(),
            port_gen: 2,
            identity: "usb-1".into(),
        },
        action: TrackerAction::Custom {
            namespace: "slimenrf".into(),
            command: "setTcal".into(),
            lease: CustomCommandLease::ExclusiveSession,
            payload: json!({"setting": "compensation", "enabled": true}),
        },
    };
    let tr_wire = json!({
        "tracker": {
            "target": {
                "directSerial": {
                    "portId": "COM3",
                    "portGen": 2,
                    "identity": "usb-1"
                }
            },
            "action": {
                "custom": {
                    "namespace": "slimenrf",
                    "command": "setTcal",
                    "lease": "exclusiveSession",
                    "payload": {"setting": "compensation", "enabled": true}
                }
            }
        }
    });
    assert_eq!(json!(tr_custom), tr_wire);
    assert_eq!(
        serde_json::from_value::<DeviceAction>(tr_wire).unwrap(),
        tr_custom
    );

    let tr_omitted_payload: TrackerAction = serde_json::from_value(json!({
        "custom": {
            "namespace": "slimenrf",
            "command": "meow",
            "lease": "exclusiveControl"
        }
    }))
    .unwrap();
    assert_eq!(
        tr_omitted_payload,
        TrackerAction::Custom {
            namespace: "slimenrf".into(),
            command: "meow".into(),
            lease: CustomCommandLease::ExclusiveControl,
            payload: serde_json::Value::Null,
        }
    );

    let outcome = DeviceActionOutcome::CustomPayload {
        namespace: "slimenrf".into(),
        data: json!({"commands": ["capabilities", "meow"]}),
    };
    let outcome_wire = json!({
        "customPayload": {
            "namespace": "slimenrf",
            "data": {"commands": ["capabilities", "meow"]}
        }
    });
    assert_eq!(json!(outcome), outcome_wire);
    assert_eq!(
        serde_json::from_value::<DeviceActionOutcome>(outcome_wire).unwrap(),
        outcome
    );
}

#[test]
fn tracker_identity_normalization_matches_hid_prefixed_and_bare_serials() {
    assert_eq!(
        ManagedDeviceId::normalized_tracker_key("hid:010203040506"),
        "010203040506"
    );
    assert_eq!(
        ManagedDeviceId::normalized_tracker_key("HID:010203040506"),
        "010203040506"
    );
    assert_eq!(
        ManagedDeviceId::normalized_tracker_key("010203040506"),
        "010203040506"
    );
    assert_eq!(ManagedDeviceId::normalized_tracker_key("hid:"), "hid:");
    assert_eq!(ManagedDeviceId::normalized_tracker_key("日本語"), "日本語");

    assert!(ManagedDeviceId::same_tracker_identity(
        "hid:010203040506",
        "010203040506"
    ));
    assert!(ManagedDeviceId::same_tracker_identity(
        "HID:010203040506",
        "010203040506"
    ));
    assert!(ManagedDeviceId::same_tracker_identity(
        "hid:aabbccddeeff",
        "AABBCCDDEEFF"
    ));
    assert!(!ManagedDeviceId::same_tracker_identity(
        "udp:AA:BB:CC:DD:EE:FF:1",
        "AA:BB:CC:DD:EE:FF"
    ));
    assert!(!ManagedDeviceId::same_tracker_identity("hid:", ""));
}
