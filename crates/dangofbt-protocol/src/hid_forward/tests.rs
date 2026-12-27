use super::*;
use crate::hid::HidProtocolVersion::{LegacyV2, V3};

fn batch(seq: u32, epoch: u32) -> Batch {
    Batch {
        epoch,
        seq,
        reports: vec![Report::new(u64::from(seq) * 4000, &[seq as u8, 8, 0, 0]).unwrap()],
    }
}

#[test]
fn frames_are_bounded_incremental_and_preserve_optional_descriptors_and_short_reports() {
    for frame in [
        Frame::Hello {
            name: "relay".into(),
            proof: Some([7; 32]),
        },
        Frame::Result {
            status: AuthStatus::PendingSas,
            name: "host".into(),
            proof: None,
        },
        Frame::Confirm(false),
        Frame::Attach {
            generation: 3,
            descriptor: Descriptor {
                vid: 0x1209,
                pid: 0x7692,
                serial: None,
                product: Some("收发器".into()),
                manufacturer: Some(String::new()),
            },
        },
        Frame::Out {
            seq: 20,
            bytes: [0xf4; 64],
        },
        Frame::Ack {
            seq: 42,
            status: WriteStatus::Unsupported,
        },
        Frame::Mode(V3),
        Frame::Preempt {
            generation: 3,
            reason: 1,
        },
        Frame::Link {
            generation: 3,
            loss_permille: 32,
            bursts: 1,
            jitter_us: 1200,
            redundancy: 2,
        },
        Frame::Reliable {
            epoch: 4,
            report: Report::new(1_020_000, &[0xee]).unwrap(),
        },
        Frame::Detach(0),
    ] {
        let mut wire = frame.encode().unwrap();
        for len in 0..wire.len() {
            assert_eq!(Frame::decode(&wire[..len]).unwrap(), None);
        }
        let len = wire.len();
        wire.extend_from_slice(&[2, 0, 3, 1]);
        assert_eq!(Frame::decode(&wire).unwrap(), Some((frame, len)));
    }
    assert_eq!(Frame::Confirm(true).encode().unwrap(), [2, 0, 3, 1]);
    for invalid in [
        &[0, 0][..],
        &[1, 4],
        &[2, 0, 3, 2],
        &[2, 0, 0x30, 0],
        &[1, 0, 0x99],
    ] {
        assert!(Frame::decode(invalid).is_err());
    }
    assert!(Report::new(0, &[]).is_err());
    assert!(Report::new(0, &[0; 65]).is_err());
}

#[test]
fn mode_is_host_authoritative_and_registrations_change_epoch_only_on_change() {
    let mut c = Classifier::default();
    let mut bytes = [0u8; 64];
    bytes[0] = 1;
    for slot in 1..4 {
        bytes[16 * slot] = 255;
        bytes[16 * slot + 1] = 1;
        bytes[16 * slot + 2] = 7;
    }
    assert_eq!(
        c.classify(&bytes),
        Delivery::Reliable {
            changes_state: false
        }
    );
    c.set_mode(LegacyV2);
    assert_eq!(
        c.classify(&bytes),
        Delivery::Reliable {
            changes_state: true
        }
    );
    assert_eq!(c.classify(&bytes), Delivery::Motion);
    for slot in 1..4 {
        bytes[16 * slot + 15] = 8;
    }
    assert_eq!(
        c.classify(&bytes),
        Delivery::Reliable {
            changes_state: true
        }
    );
    assert_eq!(c.classify(&bytes), Delivery::Motion);
    for id in 0..=255 {
        bytes[0] = id;
        assert_eq!(
            c.classify(&bytes) == Delivery::Motion,
            matches!(id, 1 | 2 | 4 | 0xf8),
            "type {id}"
        );
    }
    assert_ne!(c.classify(&bytes[..63]), Delivery::Motion);
}

#[test]
fn legacy_remove_and_clear_acks_fence_delayed_registrations() {
    use crate::hid::RCV_HID_TYPE_CMD_ACK;
    use crate::hid_cmd::{OP_CLEAR, OP_LIST, OP_REMOVE};

    let changed = Delivery::Reliable {
        changes_state: true,
    };
    let unchanged = Delivery::Reliable {
        changes_state: false,
    };
    for opcode in [OP_REMOVE, OP_CLEAR] {
        let mut c = Classifier::default();
        c.set_mode(LegacyV2);
        let mut report = [0; 32];
        report[0] = 1;
        report[16..19].copy_from_slice(&[255, 5, 7]);
        assert_eq!(c.classify(&report), changed);

        let mut ack = [0; 16];
        ack[0] = RCV_HID_TYPE_CMD_ACK;
        for header in [[1, opcode, 4], [1, OP_LIST, 0], [0, opcode, 0]] {
            ack[1..4].copy_from_slice(&header);
            assert_eq!(c.classify(&ack), unchanged);
            assert_eq!(c.classify(&report), Delivery::Motion);
        }

        let delayed = Batch {
            seq: 0,
            epoch: 1,
            reports: vec![Report::new(1000, &report).unwrap()],
        };
        ack[1..4].copy_from_slice(&[2, opcode, 0]);
        let Delivery::Reliable { changes_state } = c.classify(&ack) else {
            panic!("ACK must be reliable");
        };
        let mut rx = MotionReceiver::default();
        rx.apply(1 + u32::from(changes_state), 2000);
        rx.receive(delayed, None, 3000, |_, _| panic!("stale registration"));

        ack[1] = 3;
        assert_eq!(c.classify(&ack), changed);
        assert_eq!(c.classify(&report), changed);
        assert_eq!(c.classify(&report), Delivery::Motion);
    }
}

#[test]
fn v3_requires_complete_motion_coverage_even_for_legacy_sized_bundles() {
    let mut c = Classifier::default();
    c.set_mode(V3);
    let mut bytes = [0u8; 64];
    bytes[0] = 1;
    bytes[1] = 9;
    bytes[12] = 20;
    assert_ne!(c.classify(&bytes[..16]), Delivery::Motion);
    assert_ne!(c.classify(&bytes[..16]), Delivery::Motion);
    assert_ne!(c.classify(&bytes[..10]), Delivery::Motion);
    bytes[12] = 8;
    assert_eq!(c.classify(&bytes), Delivery::Motion);
    bytes[11] = 2;
    assert_eq!(c.classify(&bytes[..15]), Delivery::Motion);
    bytes[63] = 1;
    assert_ne!(c.classify(&bytes), Delivery::Motion);
    bytes[12] = 208;
    assert_eq!(
        c.classify(&bytes),
        Delivery::Reliable {
            changes_state: true
        }
    );
}

#[test]
fn batches_split_on_time_or_capacity_and_copy_only_the_right_prior_epoch() {
    let mut s = BatchSender::default();
    s.redundancy = Redundancy::Copy2;
    for seq in 0..4 {
        for i in 0..6 {
            s.push(Report::new(seq * 4000 + i, &[1; 64]).unwrap())
                .unwrap();
        }
        assert!(s.must_flush(seq * 4000 + 10));
        let datagram = s.flush(1, u32::from(seq == 3)).unwrap();
        let wire = datagram.encode().unwrap();
        assert_eq!(wire.len(), if seq == 2 { 844 } else { 425 });
        assert_eq!(Datagram::decode(&wire).unwrap(), datagram);
        for len in 0..wire.len() {
            assert!(Datagram::decode(&wire[..len]).is_err());
        }
        let mut invalid = wire;
        invalid[22] = 7;
        assert!(Datagram::decode(&invalid).is_err());
    }
    s.push(Report::new(20_000, &[1]).unwrap()).unwrap();
    assert!(!s.must_flush(20_999));
    assert!(s.must_flush(21_000));
    s.high_jitter = true;
    assert!(!s.must_flush(22_499));
    assert!(s.must_flush(22_500));
    assert!(s.must_flush(110_000));
}

#[test]
fn v3_reorders_before_decoder_and_future_epochs_wait_for_reliable_state() {
    let mut rx = MotionReceiver::default();
    rx.v3 = true;
    rx.stats.jitter_us = 6_000;
    let mut got = Vec::new();
    let mut emit = |batch: Batch, arrival| got.push((batch.seq, arrival));
    rx.receive(batch(0, 0), None, 40_000, &mut emit);
    rx.receive(batch(2, 0), None, 44_000, &mut emit);
    rx.receive(batch(1, 0), None, 45_000, &mut emit);
    rx.receive(batch(4, 0), Some(batch(3, 0)), 48_000, &mut emit);
    rx.receive(batch(3, 0), None, 49_000, &mut emit);
    rx.receive(batch(5, 1), None, 50_000, &mut emit);
    assert_eq!(rx.stats.delivered, 5);
    rx.apply(1, 51_000);
    rx.drain(51_000, &mut emit);
    rx.receive(batch(6, 0), None, 52_000, &mut emit);
    rx.receive(batch(7, 2), None, 53_000, &mut emit);
    rx.drain(103_000, &mut emit);
    rx.apply(2, 110_000);
    rx.drain(110_000, &mut emit);
    assert_eq!(
        got,
        [
            (0, 40000),
            (1, 45000),
            (2, 44000),
            (3, 48000),
            (4, 48000),
            (5, 50000)
        ]
    );
    assert_eq!(rx.stats.lost, 0);
    assert_eq!(rx.stats.recovered, 1);
}

#[test]
fn v2_deduplicates_only_inside_the_32_batch_window_and_v3_bounds_wait() {
    let mut rx = MotionReceiver::default();
    let mut got = Vec::new();
    for seq in [0, 35, 1, 4, 4, 5, 35] {
        rx.receive(batch(seq, 0), None, 200_000, |b, _| got.push(b.seq));
    }
    assert_eq!(got, [0, 35, 4, 5]);
    rx.v3 = true;
    rx.stats.jitter_us = 30_000;
    rx.receive(batch(38, 0), None, 240_000, |_, _| panic!());
    rx.drain(254_999, |_, _| panic!());
    rx.drain(255_000, |b, _| got.push(b.seq));
    assert_eq!(got.last(), Some(&38));
    for seq in 39..=70 {
        rx.receive(batch(seq, 0), None, 270_000, |_, _| {});
    }
    assert_eq!(rx.stats.bursts, 3);
}

#[test]
fn min_rtt_sync_drops_stale_before_clamp_and_restarts_after_migration() {
    let mut sync = ClockSync::default();
    for i in 0..5 {
        let now = i * 100_000;
        let Datagram::Ping { id, t1 } = sync.probe(now).unwrap() else {
            panic!()
        };
        let up = if i == 1 { 12_000 } else { 2_000 };
        sync.observe(id, t1, t1 + 50_000 + up, t1 + 50_500 + up, t1 + up + 2_500);
        assert_eq!(sync.pose_us(350_000, 310_000), (i >= 2).then_some(300_000));
    }
    assert_eq!(sync.rtt_us(), Some(4000));
    assert_eq!(sync.next_probe(), 900_000);
    assert!(sync.stale(350_000, 700_000));
    assert!(!sync.stale(350_000, 500_000));
    assert_eq!(sync.pose_us(400_000, 310_000), Some(310_000));
    for now in [900_000, 1_400_000] {
        let Datagram::Ping { id, t1 } = sync.probe(now).unwrap() else {
            panic!()
        };
        sync.observe(id, t1, t1 + 100_000, t1 + 100_000, t1 + 100_000);
    }
    assert_eq!(sync.pose_us(350_000, 700_000), None);
    sync.reset();
    assert_eq!(sync.rtt_us(), None);
}

#[test]
fn epoch_changes_do_not_invent_network_loss_or_revive_expired_poses() {
    let mut rx = MotionReceiver::default();
    let mut got = Vec::new();
    let mut emit = |batch: Batch, _| got.push(batch.seq);
    rx.receive(batch(0, 1), None, 0, &mut emit);
    // The stream beat the timer callback, but the 50 ms hold still expired.
    rx.apply(1, 50_000);
    rx.drain(50_000, &mut emit);
    rx.receive(batch(2, 1), None, 52_000, &mut emit);
    rx.receive(batch(1, 2), None, 53_000, &mut emit);
    rx.apply(2, 53_001);
    rx.receive(batch(3, 1), None, 54_000, &mut emit);
    for seq in 4..=63 {
        rx.receive(batch(seq, 2), None, 70_000, &mut emit);
    }
    assert_eq!(&got[..3], &[2, 4, 5]);
    assert_eq!(rx.stats.observed, 32);
    assert_eq!(rx.stats.missing, 0);
    assert_eq!(rx.stats.lost, 0);
}

#[test]
fn loss_feedback_distinguishes_recovered_copies_and_unrepaired_bursts() {
    let mut rx = MotionReceiver::default();
    for seq in 0..132 {
        if !matches!(seq, 5 | 23 | 24) {
            rx.receive(
                batch(seq, 0),
                (seq == 6).then(|| batch(5, 0)),
                10_000,
                |_, _| (),
            );
        }
    }
    assert_eq!(rx.stats.observed, 100);
    assert_eq!(rx.stats.recovered, 1);
    assert_eq!(rx.stats.lost, 2);
    assert_eq!(rx.stats.bursts, 1);
    assert_eq!(rx.stats.loss_permille(), 30);
    rx.receive(batch(u32::MAX / 2, 0), None, 20_000, |_, _| ());
    assert!(rx.stats.observed > 2_000_000_000);
}

#[test]
fn usb_waking_a_newer_driver_tick_keeps_a_burst_together() {
    let mut batch = BatchSender::default();
    batch.push(Report::new(501, &[1; 16]).unwrap()).unwrap();
    assert!(!batch.due(500));
    assert!(batch.must_flush(499));
    assert!(batch.due(1_501));
}

#[test]
fn legacy_info_changes_epoch_only_on_metadata_change_and_v3_sequences_fence_epochs() {
    let mut c = Classifier::default();
    c.set_mode(LegacyV2);
    let mut info = [0u8; 64];
    info[1] = 3;
    info[5] = 7;
    info[16] = 1;
    info[32] = 1;
    info[48] = 1;
    assert_eq!(
        c.classify(&info),
        Delivery::Reliable {
            changes_state: true
        }
    );
    // Changing battery/temp/RSSI alone keeps Reliable without bumping the epoch.
    info[2] = 80;
    info[4] = 42;
    info[15] = 55;
    assert_eq!(
        c.classify(&info),
        Delivery::Reliable {
            changes_state: false
        }
    );
    info[12] = 2;
    assert_eq!(
        c.classify(&info),
        Delivery::Reliable {
            changes_state: true
        }
    );

    c.set_mode(V3);
    let mut state = [0u8; 64];
    state[0] = 1;
    state[1] = 18;
    assert_eq!(
        c.classify(&state),
        Delivery::Reliable {
            changes_state: true
        }
    );
    // Subsequent v3 state packet also fences motion so sequence numbers stay ordered.
    state[0] = 2;
    assert_eq!(
        c.classify(&state),
        Delivery::Reliable {
            changes_state: true
        }
    );
}

#[test]
fn lower_rtt_recovery_keeps_clock_converged_and_replaces_anchor() {
    let mut sync = ClockSync::default();
    for i in 0..3 {
        let now = i * 100_000;
        let Datagram::Ping { id, t1 } = sync.probe(now).unwrap() else {
            panic!()
        };
        sync.observe(id, t1, t1 + 50_000, t1 + 50_000, t1 + 80_000);
    }
    assert_eq!(sync.rtt_us(), Some(80_000));
    assert!(sync.pose_us(350_000, 400_000).is_some());

    // Switching to a faster route updates min RTT immediately without dropping pose_us to None.
    let Datagram::Ping { id, t1 } = sync.probe(300_000).unwrap() else {
        panic!()
    };
    sync.observe(id, t1, t1 + 52_000, t1 + 52_000, t1 + 4_000);
    assert_eq!(sync.rtt_us(), Some(4_000));
    assert_eq!(sync.pose_us(350_000, 400_000), Some(300_000));
    assert_eq!(sync.next_probe(), 304_000);
}

#[test]
fn v3_epoch_advance_skips_stale_gap_wait_and_future_epochs_do_not_drop_current_motion() {
    let mut rx = MotionReceiver::default();
    rx.v3 = true;
    rx.stats.jitter_us = 10_000;
    let mut got = Vec::new();
    rx.receive(batch(0, 0), None, 10_000, |b, _| got.push(b.seq));
    // Batch 1 (epoch 0) is lost; epoch advances to 1 and batch 2 arrives immediately.
    rx.apply(1, 12_000);
    rx.receive(batch(2, 1), None, 12_000, |b, _| got.push(b.seq));
    assert_eq!(got, [0, 2]);

    // Filling the 16-slot queue with future-epoch batches must not discard a current-epoch batch.
    for seq in 4..20 {
        rx.receive(batch(seq, 2), None, 20_000 + u64::from(seq), |b, _| {
            got.push(b.seq)
        });
    }
    rx.receive(batch(3, 1), None, 20_100, |b, _| got.push(b.seq));
    assert_eq!(got, [0, 2, 3]);
}

#[test]
fn batch_sender_and_wire_reject_non_monotonic_intra_batch_timestamps() {
    let mut sender = BatchSender::default();
    sender.push(Report::new(1_000, &[1]).unwrap()).unwrap();
    sender.push(Report::new(1_500, &[1]).unwrap()).unwrap();
    assert!(sender.must_flush(1_200));
    assert!(sender.push(Report::new(1_200, &[1]).unwrap()).is_err());

    let bad = Datagram::Motion {
        generation: 1,
        primary: Batch {
            epoch: 0,
            seq: 0,
            reports: vec![
                Report::new(1_000, &[1]).unwrap(),
                Report::new(1_500, &[1]).unwrap(),
                Report::new(1_200, &[1]).unwrap(),
            ],
        },
        copy: None,
    };
    assert!(bad.encode().is_err());
}

#[test]
fn replaceable_motion_classifier_excludes_stateful_and_detecting_reports() {
    use crate::hid::HidProtocolVersion;

    let mut v2_motion = [0u8; 64];
    for chunk in v2_motion.as_chunks_mut::<16>().0 {
        chunk[0] = 1;
    }
    let mut v2_reg = v2_motion;
    v2_reg[0] = 255;

    assert!(!Classifier::is_replaceable_motion(
        HidProtocolVersion::DetectingFirstReport,
        &v2_motion
    ));
    assert!(Classifier::is_replaceable_motion(
        HidProtocolVersion::LegacyV2,
        &v2_motion
    ));
    assert!(!Classifier::is_replaceable_motion(
        HidProtocolVersion::LegacyV2,
        &v2_reg
    ));

    let mut v3_motion = [0u8; 64];
    v3_motion[0] = 16; // packet len 16
    v3_motion[1] = 8; // motion packet type
    let mut v3_state = [0u8; 64];
    v3_state[0] = 16;
    v3_state[1] = 0; // state packet type
    assert!(Classifier::is_replaceable_motion(
        HidProtocolVersion::V3,
        &v3_motion
    ));
    assert!(!Classifier::is_replaceable_motion(
        HidProtocolVersion::V3,
        &v3_state
    ));
}

#[test]
fn descriptor_supports_misconfigured_slimenrf_receiver_pids() {
    fn legacy_host_accepts(d: &Descriptor, direct_enabled: bool) -> bool {
        matches!((d.vid, d.pid), (0x1209, 0x7690) | (0x4e76, 0xd200..=0xd2ff))
            || (direct_enabled && (d.vid, d.pid) == (0x1209, 0x7692))
    }

    for pid in [0x7690, 0x7691, 0x7693] {
        let d = Descriptor {
            vid: 0x1209,
            pid,
            serial: Some("SN".into()),
            product: None,
            manufacturer: None,
        };
        assert!(d.supported(false));
        assert!(!d.direct());
        assert!(!d.is_direct_tracker());
        let wire = d.normalized_for_wire();
        assert_eq!(wire.pid, 0x7690);
        assert!(!wire.direct());
        assert!(legacy_host_accepts(&wire, false));
        let encoded = Frame::Attach {
            generation: 1,
            descriptor: wire.clone(),
        }
        .encode()
        .unwrap();
        assert_eq!(
            Frame::decode(&encoded).unwrap(),
            Some((
                Frame::Attach {
                    generation: 1,
                    descriptor: wire,
                },
                encoded.len()
            ))
        );
    }

    for tracker_name in [
        "SlimeNRF Tracker ProMicro",
        "SlimeNRF Tracker nRF52840 Dongle",
    ] {
        let tracker = Descriptor {
            vid: 0x1209,
            pid: 0x7692,
            serial: None,
            product: Some(tracker_name.into()),
            manufacturer: None,
        };
        assert!(tracker.direct());
        assert!(tracker.is_direct_tracker());
        assert!(!tracker.supported(false));
        assert!(tracker.supported(true));
        let wire = tracker.normalized_for_wire();
        assert_eq!(wire.pid, 0x7692);
        assert!(wire.direct());
        assert!(!legacy_host_accepts(&wire, false));
        assert!(legacy_host_accepts(&wire, true));
    }

    for receiver_name in [
        "SlimeNRF Receiver Custom",
        "SlimeNRF Receiver nRF52840 Dongle",
        "Dawn Tracker nRF Receiver 2",
        "FoxDongle",
    ] {
        let receiver_on_7692 = Descriptor {
            vid: 0x1209,
            pid: 0x7692,
            serial: None,
            product: Some(receiver_name.into()),
            manufacturer: None,
        };
        assert!(receiver_on_7692.direct());
        assert!(!receiver_on_7692.is_direct_tracker());
        assert!(receiver_on_7692.supported(false));
        let wire = receiver_on_7692.normalized_for_wire();
        assert_eq!(wire.pid, 0x7690);
        assert!(!wire.direct());
        assert!(legacy_host_accepts(&wire, false));
    }
}
