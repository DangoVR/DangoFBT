use std::num::NonZeroU64;
use std::path::Path;

use dangofbt_domain::{
    BONE_COUNT, Bone, BoneState, CaptureTime, ChannelIndex, Command, HardwareTrackerId,
    LiveChannel, Point, PoseFrame, PoseTime, RawRotation, RawSample, ResetKind, Rotation,
    SessionId, TrackerHardwareMeta, TrackerIdentity, TransportOrigin, WorldSpace,
};
use dangofbt_engine::{AdmissionRing, EngineEffect, EngineSink};
use dangofbt_solver::SkeletonSolver;

use super::*;

const RECORDED_AT_MS: u64 = 1_765_432_109_876;
const HEAD_SERIAL: &str = "private-head-serial";
const HAND_SERIAL: &str = "left-controller";
const PRIVATE_AVATAR: &str = "avtr_confidential_walk";

fn ms(t: u64) -> MonoTime {
    MonoTime::from_elapsed(Duration::from_millis(t))
}

#[derive(Default)]
struct Live {
    frame: Option<PoseFrame>,
    observed: Vec<Observation>,
}

impl EngineSink for Live {
    fn on_pose_solved(&mut self, frame: &PoseFrame) {
        self.frame = Some(*frame);
        self.observed.push(Observation::Solved(frame.solved_at.0));
    }
    fn on_reset(&mut self, at: MonoTime, kind: dangofbt_state::ResetFeedbackKind) {
        self.observed.push(Observation::reset(at, kind));
    }
    fn on_effect(&mut self, e: EngineEffect) {
        self.observed.extend(Observation::effect(&e));
    }
}

fn record(path: &Path) -> PoseFrame {
    let mut core = TrackingCore::new(SkeletonSolver::new([BoneState::DEFAULT; BONE_COUNT]));
    let mut live = Live::default();
    let mut ring = AdmissionRing::new(32, 8);
    let ch = LiveChannel {
        session: SessionId(NonZeroU64::MIN),
        channel: ChannelIndex(0),
    };
    let open = || {
        WorldInput::Ingress(IngressEvent::SessionOpened {
            session: ch.session,
            origin: TransportOrigin::Driver,
        })
    };
    let register = || {
        WorldInput::Ingress(IngressEvent::TrackerRegistered {
            channel: ch,
            identity: TrackerIdentity::Persistent(HardwareTrackerId::Driver {
                hardware_id: HEAD_SERIAL.into(),
            }),
            meta: TrackerHardwareMeta {
                intended_role: Some(Bone::UpperChest),
                ..Default::default()
            },
        })
    };
    let command = |ticket, command| WorldInput::Command {
        ticket_id: NonZeroU64::new(ticket).unwrap(),
        command,
    };
    let sample = |at, yaw| {
        WorldInput::Ingress(IngressEvent::Sample {
            channel: ch,
            sample: RawSample {
                captured_at: CaptureTime(ms(at)),
                pose_time: PoseTime(ms(at)),
                rotation: Some(RawRotation::from_wire_xyzw(
                    Rotation::<WorldSpace, WorldSpace>::from_euler_yxz(0.0, yaw, 0.0).xyzw(),
                )),
                position: None,
                accel_mps2: None,
                mag_ut: None,
            },
        })
    };
    for e in [open(), register(), sample(0, 0.1)] {
        ring.admit(ms(0), e).unwrap();
    }
    core.advance(ring.seal(ms(0)), &mut live);
    let (epoch, offsets) = core.game_offsets();
    let avatar = |leg_percent| Command::SetAvatarGameOffsets {
        epoch,
        avatar_id: PRIVATE_AVATAR.into(),
        offsets: dangofbt_domain::GameOffsets {
            leg_percent,
            ..offsets
        },
        remove: false,
    };
    for e in [
        sample(2, 0.2),
        command(1, Command::StartHeightCalibration),
        command(5, avatar(104)),
    ] {
        ring.admit(ms(2), e).unwrap();
    }
    core.advance(ring.seal(ms(2)), &mut live);
    assert_eq!(
        core.game_avatars().0[PRIVATE_AVATAR]
            .proportions
            .leg_percent,
        104
    );
    let mut writer = TakeWriter::new(
        File::create_new(path).unwrap(),
        core.recording_checkpoint(),
        ms(2),
        "test-build".into(),
        RECORDED_AT_MS,
    )
    .unwrap();
    let mut run = |at, inputs: Vec<WorldInput>, checkpoint| {
        for e in inputs {
            ring.admit(ms(at), e).unwrap();
        }
        let sealed = ring.seal(ms(at));
        live.observed.clear();
        let batch = ReplayBatch {
            horizon: sealed.horizon,
            events: sealed.events.to_vec(),
        };
        core.advance(sealed, &mut live);
        let mut record = Record {
            batch,
            observed: std::mem::take(&mut live.observed),
        };
        writer.write(&mut record).unwrap();
        if checkpoint {
            writer.checkpoint(core.recording_checkpoint()).unwrap();
        }
        live.frame.unwrap()
    };
    let hand = LiveChannel {
        channel: ChannelIndex(1),
        ..ch
    };
    run(
        4,
        vec![
            command(2, Command::CancelHeightCalibration),
            WorldInput::Ingress(IngressEvent::TrackerRegistered {
                channel: hand,
                identity: TrackerIdentity::Persistent(HardwareTrackerId::Driver {
                    hardware_id: HAND_SERIAL.into(),
                }),
                meta: TrackerHardwareMeta {
                    intended_role: Some(Bone::LeftHand),
                    ..Default::default()
                },
            }),
            WorldInput::Ingress(IngressEvent::Sample {
                channel: hand,
                sample: RawSample {
                    captured_at: CaptureTime(ms(4)),
                    pose_time: PoseTime(ms(4)),
                    position: Some(Point::new(-0.4, 1.2, -0.3)),
                    rotation: Some(RawRotation::from_wire_xyzw([0.0, 0.0, 0.0, 1.0])),
                    accel_mps2: None,
                    mag_ut: None,
                },
            }),
            command(
                3,
                Command::SetEngineSetting {
                    key: "smoothingStrength".into(),
                    json: "0.65".into(),
                },
            ),
            sample(3, 0.4),
        ],
        false,
    );
    run(
        6,
        vec![
            command(4, Command::Reset(ResetKind::Full)),
            sample(5, 0.7),
            command(6, avatar(107)),
        ],
        false,
    );
    run(16, vec![], true);
    run(
        18,
        vec![WorldInput::Ingress(IngressEvent::SessionClosed {
            session: ch.session,
        })],
        false,
    );
    run(20, vec![open(), register(), sample(20, 0.9)], false);
    let frame = run(
        22,
        vec![
            WorldInput::AsyncCompleted(AsyncOutcome::ConfigSaved {
                durable_revision: dangofbt_domain::Revision(1),
                ok: true,
            }),
            sample(22, 1.1),
        ],
        false,
    );
    run(24, vec![sample(24, 1.2)], false);
    writer.finish().unwrap();
    frame
}

fn with_take(test: fn(&Path, PoseFrame)) {
    std::thread::Builder::new()
        .stack_size(32 << 20)
        .spawn(move || {
            let dir = std::env::temp_dir().join(format!(
                "dango-play-{}-{:?}",
                std::process::id(),
                std::thread::current().id()
            ));
            std::fs::create_dir(&dir).unwrap();
            let path = dir.join("source.dangofbt_rec");
            let expected = record(&path);
            test(&path, expected);
            std::fs::remove_dir_all(dir).unwrap();
        })
        .unwrap()
        .join()
        .unwrap();
}

fn same_pose(actual: &PoseFrame, expected: &PoseFrame) {
    assert_eq!(actual.solved_at, PoseTime(ms(22)));
    assert_eq!(
        bincode::encode_to_vec(actual, CODEC).unwrap(),
        bincode::encode_to_vec(expected, CODEC).unwrap()
    );
}

#[test]
fn recording_replays_in_a_fresh_process() {
    const SOURCE: &str = "DANGOFBT_TEST_TAKE";
    if let Some(path) = std::env::var_os(SOURCE) {
        let path = std::path::PathBuf::from(path);
        let mut player = TakePlayer::open(&path).unwrap();
        player.seek(20).unwrap();
        assert!(!player.diagnostics().contains("outcomes differ"));
        std::fs::write(
            path.with_extension("pose"),
            bincode::encode_to_vec(player.pose().unwrap(), CODEC).unwrap(),
        )
        .unwrap();
        return;
    }
    with_take(|path, expected| {
        let result = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "recording::tests::recording_replays_in_a_fresh_process",
            ])
            .env(SOURCE, path)
            .env("RUST_MIN_STACK", (32 << 20).to_string())
            .output()
            .unwrap();
        assert!(
            result.status.success(),
            "{} {}",
            String::from_utf8_lossy(&result.stdout),
            String::from_utf8_lossy(&result.stderr)
        );
        assert_eq!(
            std::fs::read(path.with_extension("pose")).unwrap(),
            bincode::encode_to_vec(expected, CODEC).unwrap()
        );
    });
}

#[test]
fn recording_replays_mid_motion_controls_gaps_and_excerpts() {
    with_take(|path, expected| {
        let mut replay = TakePlayer::open(path).unwrap();
        assert_eq!(replay.build(), "test-build");
        assert_eq!(replay.recording_time_ms(0), RECORDED_AT_MS);
        assert_eq!(replay.tracker_count(), 1);
        assert_eq!(replay.duration_ms(), 22);
        assert!(
            replay
                .events()
                .iter()
                .any(|e| e.ms == 2 && e.label.contains("CancelHeightCalibration"))
        );
        assert!(
            replay
                .events()
                .iter()
                .any(|e| e.ms == 4 && e.label.contains("Full reset"))
        );
        assert!(
            replay
                .events()
                .iter()
                .any(|e| e.ms == 14 && e.label.contains("Skipped"))
        );
        replay.step(true).unwrap();
        assert_eq!(replay.position_ms(), 2);
        assert!(replay.diagnostics().contains("smoothing 0.65"));
        replay.step(true).unwrap();
        assert_eq!(replay.position_ms(), 4);
        replay.step(true).unwrap();
        assert_eq!(replay.position_ms(), 14);
        replay.seek(20).unwrap();
        same_pose(replay.pose().unwrap(), &expected);
        assert!(!replay.diagnostics().contains("outcomes differ"));
        replay.seek(22).unwrap();
        replay.step(false).unwrap();
        same_pose(replay.pose().unwrap(), &expected);
        let gap = path.with_extension("gap.dangofbt_rec");
        replay.excerpt(&gap, 5, 8).unwrap();
        let mut still = TakePlayer::open(&gap).unwrap();
        still.seek(3).unwrap();
        assert_eq!(still.pose().unwrap().solved_at, PoseTime(ms(6)));
        assert_eq!(still.duration_ms(), 3);
        let clip = path.with_extension("clip.dangofbt_rec");
        replay.excerpt(&clip, 3, 21).unwrap();
        assert!(replay.excerpt(path, 0, 20).is_err());
        let mut cut = TakePlayer::open(&clip).unwrap();
        assert_eq!(cut.duration_ms(), 18);
        assert_eq!(cut.recording_time_ms(0), RECORDED_AT_MS + 3);
        let nested = path.with_extension("nested.dangofbt_rec");
        cut.excerpt(&nested, 2, 5).unwrap();
        assert_eq!(
            TakePlayer::open(&nested).unwrap().recording_time_ms(0),
            RECORDED_AT_MS + 5
        );
        cut.seek(17).unwrap();
        same_pose(cut.pose().unwrap(), &expected);
        assert!(
            !cut.events()
                .iter()
                .any(|e| e.label.contains("CancelHeightCalibration"))
        );
        assert!(!cut.diagnostics().contains("outcomes differ"));
        for take in [path, clip.as_path(), nested.as_path()] {
            let mut file = File::open(take).unwrap();
            file.seek(SeekFrom::Start(MAGIC.len() as u64)).unwrap();
            loop {
                let (kind, data) = read_block(&mut file).unwrap();
                for id in [HEAD_SERIAL, HAND_SERIAL, PRIVATE_AVATAR] {
                    assert!(
                        !data.windows(id.len()).any(|part| part == id.as_bytes()),
                        "unredacted {id} in {take:?}, block {kind}"
                    );
                }
                if kind == INDEX {
                    break;
                }
            }
        }
    });
}

#[test]
fn replay_game_inputs_follow_controller_loss_seek_and_clip_origin() {
    with_take(|path, _| {
        let mut player = TakePlayer::open(path).unwrap();
        assert_eq!(player.game_inputs().0, [None; 2]);
        player.step(true).unwrap();
        let (wrists, support) = player.game_inputs();
        let wrist = wrists[0].unwrap();
        assert_eq!(wrist.at, player.pose().unwrap().solved_at);
        assert_eq!(wrist.position, Point::new(-0.4, 1.2, -0.3));
        assert!(wrists[1].is_none());

        player.seek(20).unwrap();
        assert_eq!(player.game_inputs().0, [None; 2]);
        player.seek(2).unwrap();
        assert_eq!(player.game_inputs(), (wrists, support));
        let clip = path.with_extension("hands.dangofbt_rec");
        player.excerpt(&clip, 2, 20).unwrap();
        let replay = TakePlayer::open(&clip).unwrap();
        assert_eq!(replay.game_inputs(), (wrists, support));
        assert_eq!(replay.pose(), player.pose());
    });
}

#[test]
fn visit_poses_preserves_solve_order_and_excerpt_boundaries() {
    with_take(|path, expected| {
        let mut solves = Vec::new();
        TakePlayer::visit_poses(path, |frame| {
            solves.push((frame.sequence, frame.solved_at.0));
            if frame.solved_at == expected.solved_at {
                same_pose(frame, &expected);
            }
            Ok(())
        })
        .unwrap();
        assert_eq!(
            solves,
            [
                (3, ms(4)),
                (4, ms(6)),
                (5, ms(16)),
                (6, ms(20)),
                (7, ms(22)),
                (8, ms(24)),
            ]
        );

        let player = TakePlayer::open(path).unwrap();
        let clip = path.with_extension("clip.dangofbt_rec");
        player.excerpt(&clip, 4, 18).unwrap();
        solves.clear();
        TakePlayer::visit_poses(&clip, |frame| {
            solves.push((frame.sequence, frame.solved_at.0));
            Ok(())
        })
        .unwrap();
        assert_eq!(solves, [(5, ms(16)), (6, ms(20))]);

        let gap = path.with_extension("gap.dangofbt_rec");
        player.excerpt(&gap, 5, 8).unwrap();
        TakePlayer::visit_poses(&gap, |_| panic!("checkpoint pose in an empty clip")).unwrap();
    });
}

#[test]
fn visit_poses_stops_at_the_first_visitor_error() {
    with_take(|path, _| {
        let mut visited = Vec::new();
        let err = TakePlayer::visit_poses(path, |frame| {
            visited.push(frame.sequence);
            if frame.solved_at == PoseTime(ms(6)) {
                return Err(io::ErrorKind::BrokenPipe.into());
            }
            Ok(())
        })
        .unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::BrokenPipe);
        assert_eq!(visited, [3, 4]);
    });
}

fn rewrite_first_batch(path: &Path, output: &Path, edit: impl FnOnce(&mut Header, &mut Record)) {
    let mut source = File::open(path).unwrap();
    source.seek(SeekFrom::Start(MAGIC.len() as u64)).unwrap();
    let mut header = read(&mut source, HEADER).unwrap();
    let core = read(&mut source, CHECKPOINT).unwrap();
    let (_, bytes) = read_block(&mut source).unwrap();
    let (mut record, _): (Record, _) = bincode::decode_from_slice(&bytes, CODEC).unwrap();
    edit(&mut header, &mut record);
    let mut writer = TakeWriter::begin(File::create_new(output).unwrap(), core, header).unwrap();
    writer.write(&mut record).unwrap();
    writer.finish().unwrap();
}

#[test]
fn visit_poses_filters_by_solve_time_not_sealed_horizon() {
    with_take(|path, _| {
        let clip = path.with_extension("warmup.dangofbt_rec");
        rewrite_first_batch(path, &clip, |header, record| {
            header.origin = MonoTime::from_elapsed(Duration::from_micros(4_100));
            header.clip_end = Some(ms(5));
            record.batch.horizon = MonoTime::from_elapsed(Duration::from_micros(4_250));
        });
        let mut player = TakePlayer::open(&clip).unwrap();
        player.seek(1).unwrap();
        assert_eq!(player.pose().unwrap().solved_at, PoseTime(ms(4)));
        assert!(!player.diagnostics().contains("outcomes differ"));
        TakePlayer::visit_poses(&clip, |_| panic!("pre-clip solve")).unwrap();
    });
}

#[test]
fn visit_poses_rejects_mismatched_outcomes_before_delivery() {
    with_take(|path, _| {
        let broken = path.with_extension("mismatch.dangofbt_rec");
        rewrite_first_batch(path, &broken, |_, record| record.observed.clear());

        let err = TakePlayer::visit_poses(&broken, |_| panic!("unverified pose")).unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::InvalidData);
    });
}

#[test]
fn recording_rejects_an_excerpt_ending_beyond_the_calendar_range() {
    with_take(|path, _| {
        let mut source = File::open(path).unwrap();
        source.seek(SeekFrom::Start(MAGIC.len() as u64)).unwrap();
        let mut header: Header = read(&mut source, HEADER).unwrap();
        let core = read(&mut source, CHECKPOINT).unwrap();
        header.recorded_at_ms = MAX_UNIX_MS;
        header.clip_end = Some(ms(3));
        let broken = path.with_extension("late.dangofbt_rec");
        TakeWriter::begin(File::create_new(&broken).unwrap(), core, header)
            .unwrap()
            .finish()
            .unwrap();
        assert_eq!(
            TakePlayer::open(&broken).unwrap_err().kind(),
            io::ErrorKind::InvalidData
        );
    });
}

#[test]
fn recording_rejects_events_older_than_their_checkpoint() {
    with_take(|path, _| {
        let broken = path.with_extension("invalid.dangofbt_rec");
        rewrite_first_batch(path, &broken, |_, record| {
            record.batch.events[0].stamp.at = ms(1);
        });
        let mut player = TakePlayer::open(&broken).unwrap();
        assert_eq!(
            player.seek(2).unwrap_err().kind(),
            io::ErrorKind::InvalidData
        );
        assert_eq!(player.pose().unwrap().solved_at, PoseTime(ms(2)));
    });
}

#[test]
fn recording_recovers_complete_blocks_but_rejects_an_unknown_format() {
    with_take(|path, expected| {
        let mut file = File::options().write(true).open(path).unwrap();
        file.set_len(file.metadata().unwrap().len() - 19).unwrap();
        let mut player = TakePlayer::open(path).unwrap();
        assert!(player.incomplete());
        assert_eq!(player.recording_time_ms(0), RECORDED_AT_MS);
        player.seek(20).unwrap();
        same_pose(player.pose().unwrap(), &expected);
        file.write_all(b"DANGO\x07\r\n").unwrap();
        assert_eq!(
            TakePlayer::open(path).unwrap_err().kind(),
            io::ErrorKind::InvalidData
        );
    });
}

#[test]
fn export_neutral_inputs_writes_header_and_sample_jsonl_and_validates_ordering() {
    with_take(|path, _| {
        let mut buf = Vec::new();
        let count = TakePlayer::export_neutral_inputs(path, &mut buf).unwrap();
        assert_eq!(count, 6, "fixture take should export all 6 sample rows");
        let text = String::from_utf8(buf).unwrap();
        let lines: Vec<serde_json::Value> = text
            .lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect();
        assert_eq!(lines.len(), 7);
        assert_eq!(lines[0]["kind"], "header");
        assert_eq!(lines[0]["version"], 1);
        assert_eq!(lines[0]["incomplete"], false);
        assert!(lines[0]["end_ns"].as_u64().unwrap() > lines[0]["origin_ns"].as_u64().unwrap());
        assert!(lines[0]["proportions"]["upper_leg"].as_f64().unwrap() > 0.1);
        assert!(lines[1..].iter().all(|v| v["kind"] == "sample"));
        assert!(
            lines[1..]
                .iter()
                .all(|v| v["observed_xyzw"].is_array() == v["rot_xyzw"].is_array())
        );
        assert!(lines[1..].iter().any(|v| v["pos"].is_array()));

        // Excerpt with preroll preserves clip_end_ns and flags preroll events.
        let clip = path.with_extension("neutral_clip.dangofbt_rec");
        rewrite_first_batch(path, &clip, |header, record| {
            header.origin = MonoTime::from_elapsed(Duration::from_micros(4_100));
            header.clip_end = Some(ms(5));
            record.batch.horizon = MonoTime::from_elapsed(Duration::from_micros(4_250));
        });
        let mut clip_buf = Vec::new();
        TakePlayer::export_neutral_inputs(&clip, &mut clip_buf).unwrap();
        let clip_lines: Vec<serde_json::Value> = String::from_utf8(clip_buf)
            .unwrap()
            .lines()
            .map(|l| serde_json::from_str(l).unwrap())
            .collect();
        assert_eq!(clip_lines[0]["clip_end_ns"], 5_000_000);
        assert!(clip_lines[1..].iter().any(|v| v["preroll"] == true));

        // Corrupted recording with out-of-order stamp must be rejected by export.
        let broken = path.with_extension("neutral_broken.dangofbt_rec");
        rewrite_first_batch(path, &broken, |_, record| {
            record.batch.events[0].stamp.at = ms(1);
        });
        let err = TakePlayer::export_neutral_inputs(&broken, Vec::new()).unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::InvalidData);
    });
}
