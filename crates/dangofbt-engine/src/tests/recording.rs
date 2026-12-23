use super::*;
use crate::{AsyncOutcome, HostChecklistFacts, ReplayBatch};
use dangofbt_domain::RecordingAliases;

#[test]
fn game_offset_edits_after_checkpoint_replay_the_same_saves_and_receipts() {
    use super::profile_controls::{reply, saved};

    std::thread::Builder::new()
        .stack_size(32 * 1024 * 1024)
        .spawn(|| {
            let mut core = engine();
            let mut ring = AdmissionRing::new(16, 4);
            let (epoch, mut offsets) = core.game_offsets();
            offsets.enabled = true;
            offsets.arm_percent = 92;
            offsets.leg_percent = 94;
            offsets.shoulder_percent = 108;
            offsets.hip_percent = 96;
            offsets.chest_shift.0 = -0.1;
            offsets.elbow_shift.0 = -0.1;
            offsets.knee_shift.0 = 0.1;
            offsets.points_enabled = false;
            offsets.points[0].up.0 = -0.15;
            offsets.points[0].forward.0 = 0.15;
            let edit = Command::SetGameOffsets { offsets, epoch };
            admit(&mut ring, 0, command(1, edit.clone()));
            let avatar = Command::SetAvatarGameOffsets {
                epoch,
                avatar_id: "avtr_sensitive".into(),
                offsets: dangofbt_domain::GameOffsets {
                    leg_percent: 106,
                    ..offsets
                },
                remove: false,
            };
            admit(&mut ring, 0, command(4, avatar.clone()));
            core.advance(ring.seal(ms(0)), &mut Collect::default());

            let config = bincode::config::standard();
            let mut aliases = RecordingAliases::default();
            let mut checkpoint = core.recording_checkpoint();
            checkpoint.redact_recording(&mut aliases);
            let bytes = bincode::encode_to_vec(checkpoint, config).unwrap();
            let (mut restored, _) =
                bincode::decode_from_slice::<TrackingCore, _>(&bytes, config).unwrap();

            assert!(!bytes.windows(14).any(|s| s == b"avtr_sensitive"));
            assert_eq!(restored.game_offsets().1, offsets);
            assert_eq!(
                restored
                    .game_avatars()
                    .0
                    .values()
                    .next()
                    .unwrap()
                    .leg_percent,
                106
            );
            admit(&mut ring, 1, command(2, edit));
            admit(&mut ring, 1, command(5, avatar));
            let reset = Command::SetGameOffsets {
                offsets: Default::default(),
                epoch,
            };
            admit(&mut ring, 1, command(3, reset));
            let sealed = ring.seal(ms(1));
            let mut batch = ReplayBatch {
                horizon: sealed.horizon,
                events: sealed.events.to_vec(),
            };
            let mut live = Collect::default();
            core.advance(sealed, &mut live);
            batch.redact_recording(&mut aliases);
            let bytes = bincode::encode_to_vec(batch, config).unwrap();
            assert!(!bytes.windows(14).any(|s| s == b"avtr_sensitive"));
            let (batch, _) = bincode::decode_from_slice::<ReplayBatch, _>(&bytes, config).unwrap();
            let mut replay = Collect::default();
            restored.advance(batch.as_advance(), &mut replay);
            assert!(matches!(
                reply(&live, 5),
                Ok(CommandReceipt::Unchanged { .. })
            ));
            assert_eq!(reply(&live, 5), reply(&replay, 5));
            assert_eq!(reply(&live, 2), reply(&replay, 2));
            assert_eq!(reply(&live, 3), reply(&replay, 3));
            assert_eq!(saved(&live).revision(), saved(&replay).revision());
            assert_eq!(restored.game_offsets().1, Default::default());
        })
        .unwrap()
        .join()
        .unwrap();
}

#[test]
fn mount_position_checkpoint_replays_an_unchanged_measurement_without_moving_the_pose() {
    use super::profile_controls::reply;

    std::thread::Builder::new()
        .stack_size(32 * 1024 * 1024)
        .spawn(|| {
            let mut core = engine();
            let mut ring = AdmissionRing::new(16, 4);
            let ch = channel(1, 0);
            let bone = Bone::Hip;
            let id = HardwareTrackerId::Udp {
                device_mac_or_host: "private-sensor".into(),
                sensor_index: 0,
            };
            admit(&mut ring, 0, open(ch, TransportOrigin::Udp));
            admit(&mut ring, 0, registered(ch, id, Some(bone)));
            admit(&mut ring, 0, sample(ch, 0, 0.25));
            core.advance(ring.seal(ms(0)), &mut Collect::default());
            let overview = core.project_overview();
            let edit = Command::SetMountPosition {
                tracker: overview.trackers[0].key,
                epoch: overview.profile_epoch,
                bone,
                position: Some([0.01, -0.04, 0.14]),
            };
            let mut unmeasured = core.recording_checkpoint();
            admit(&mut ring, 2, command(1, edit.clone()));
            let mut live = Collect::default();
            core.advance(ring.seal(ms(2)), &mut live);
            let mut baseline = Collect::default();
            unmeasured.advance(
                SealedAdvance {
                    horizon: ms(2),
                    events: &[],
                },
                &mut baseline,
            );
            assert_frame_bits(live.poses.last().unwrap(), baseline.poses.last().unwrap());

            let mut checkpoint = core.recording_checkpoint();
            checkpoint.redact_recording(&mut RecordingAliases::default());
            let config = bincode::config::standard();
            let bytes = bincode::encode_to_vec(checkpoint, config).unwrap();
            assert!(!bytes.windows(14).any(|window| window == b"private-sensor"));
            let (mut restored, _) =
                bincode::decode_from_slice::<TrackingCore, _>(&bytes, config).unwrap();
            admit(&mut ring, 4, command(2, edit));
            let mut replay = Collect::default();
            restored.advance(ring.seal(ms(4)), &mut replay);
            assert!(matches!(
                reply(&replay, 2),
                Ok(CommandReceipt::Unchanged { .. })
            ));
        })
        .unwrap()
        .join()
        .unwrap();
}

#[test]
fn checkpoint_keeps_pending_profile_and_live_channels_without_private_names() {
    std::thread::Builder::new().stack_size(32 * 1024 * 1024).spawn(|| {
        let mut core = engine();
        let mut ring = AdmissionRing::new(32, 8);
        let mut out = Collect::default();
        let ch = channel(1, 0);
        let profile = "private-profile";
        admit(&mut ring, 0, open(ch, TransportOrigin::HidLegacy));
        admit(&mut ring, 0, WorldInput::Ingress(IngressEvent::DongleAttached {
            session: ch.session,
            dongle: DongleId("private-receiver".into()),
            meta: Default::default(),
        }));
        admit(&mut ring, 0, registered(ch, HardwareTrackerId::HidRadio { wireless_addr: [7;6] }, Some(Bone::UpperChest)));
        admit(&mut ring, 0, sample(ch, 0, 0.3));
        admit(&mut ring, 0, WorldInput::AsyncCompleted(AsyncOutcome::HostChecklistUpdated(HostChecklistFacts {
            public_networks: Some(Box::new([Some("private-network".into())])),
            ..HostChecklistFacts::default()
        })));
        admit(&mut ring, 0, command(1, Command::CreateProfile { user: false, name: profile.into() }));
        core.advance(ring.seal(ms(0)), &mut out);
        let mut aliases = RecordingAliases::default();
        let mut checkpoint = core.recording_checkpoint();
        checkpoint.redact_recording(&mut aliases);
        let config = bincode::config::standard();
        let bytes = bincode::encode_to_vec(&checkpoint, config).unwrap();
        assert!(!bytes.windows(8).any(|w| w == b"private-"));
        let (mut restored, _): (TrackingCore, _) = bincode::decode_from_slice(&bytes,config).unwrap();
        restored.validate_recording().unwrap();
        assert_eq!(restored.recording_horizon(), Some(ms(0)));
        assert_frame_bits(out.poses.last().unwrap(), &restored.recording_pose().unwrap());

        admit(&mut ring, 2, WorldInput::AsyncCompleted(AsyncOutcome::ProfileEdited {
            ticket_id: NonZeroU64::MIN, result: Ok(()),
        }));
        admit(&mut ring, 2, command(2, Command::SwitchSettingsProfile(profile.into())));
        admit(&mut ring, 2, sample(ch, 2, 0.5));
        let sealed = ring.seal(ms(2));
        let mut batch = ReplayBatch { horizon: sealed.horizon, events: sealed.events.to_vec() };
        core.advance(sealed, &mut out);
        batch.redact_recording(&mut aliases);
        let bytes = bincode::encode_to_vec(&batch, config).unwrap();
        assert!(!bytes.windows(8).any(|w| w == b"private-"));
        let (batch, _): (ReplayBatch, _) = bincode::decode_from_slice(&bytes, config).unwrap();
        let mut replay = Collect::default();
        restored.advance(batch.as_advance(), &mut replay);
        assert!(replay.effects.iter().any(|effect| matches!(effect, EngineEffect::CommandReply { ticket_id, result: Ok(_) } if ticket_id.get() == 2)));
        let next = ring.seal(ms(100));
        core.advance(SealedAdvance { horizon: next.horizon, events: next.events }, &mut out);
        restored.advance(next, &mut replay);
        assert_eq!(replay.poses.last().unwrap().solved_at, PoseTime(ms(100)));
        assert_frame_bits(out.poses.last().unwrap(), replay.poses.last().unwrap());
    }).unwrap().join().unwrap();
}

#[test]
fn hid_clock_changes_and_late_samples_replay_identically_after_seek() {
    std::thread::Builder::new()
        .stack_size(32 * 1024 * 1024)
        .spawn(|| {
            let mut core = engine();
            let mut out = Collect::default();
            let mut ring = AdmissionRing::new(64, 8);
            let ch = channel(1, 0);
            admit(&mut ring, 0, open(ch, TransportOrigin::HidV3));
            admit(
                &mut ring,
                0,
                registered(
                    ch,
                    HardwareTrackerId::HidRadioV3 {
                        hardware_id: [5; 8],
                    },
                    Some(Bone::Hip),
                ),
            );
            admit(&mut ring, 0, sample(ch, 0, 0.01));
            core.advance(ring.seal(ms(0)), &mut out);
            let snapshot = core.project_overview();
            admit(
                &mut ring,
                1,
                command(
                    1,
                    Command::AssignTracker {
                        tracker: snapshot.trackers[0].key,
                        epoch: snapshot.profile_epoch,
                        bone: Some(Bone::Hip),
                    },
                ),
            );
            let delayed = |arrival: u64, pose| {
                let mut event = sample(ch, pose, pose as f32 * 0.002);
                if let WorldInput::Ingress(IngressEvent::Sample { sample, .. }) = &mut event {
                    sample.captured_at = CaptureTime(ms(arrival));
                }
                event
            };
            for t in (20..=300).step_by(20) {
                admit(&mut ring, t, delayed(t, t - 10));
                core.advance(ring.seal(ms(t)), &mut out);
            }
            let mut checkpoint = core.recording_checkpoint();
            let mut aliases = RecordingAliases::default();
            checkpoint.redact_recording(&mut aliases);
            let cfg = bincode::config::standard();
            let bytes = bincode::encode_to_vec(checkpoint, cfg).unwrap();
            let (mut restored, _) =
                bincode::decode_from_slice::<TrackingCore, _>(&bytes, cfg).unwrap();
            restored.validate_recording().unwrap();
            let mut replay = Collect::default();
            for t in (320..=1_000).step_by(20) {
                let lag = if t < 740 { 125 } else { 7 };
                admit(&mut ring, t, delayed(t, t - lag));
                if t % 80 == 0 {
                    admit(&mut ring, t, delayed(t, t - lag - 53));
                }
                let sealed = ring.seal(ms(t));
                let mut batch = ReplayBatch {
                    horizon: sealed.horizon,
                    events: sealed.events.to_vec(),
                };
                out.poses.clear();
                replay.poses.clear();
                core.advance(sealed, &mut out);
                batch.redact_recording(&mut aliases);
                restored.advance(batch.as_advance(), &mut replay);
                assert_eq!(out.poses.len(), replay.poses.len());
                assert_frame_bits(out.poses.last().unwrap(), replay.poses.last().unwrap());
            }
        })
        .unwrap()
        .join()
        .unwrap();
}
