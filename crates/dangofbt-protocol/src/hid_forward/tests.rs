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
