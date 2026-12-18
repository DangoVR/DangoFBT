//! Replay captured `step-*.tsv` mounting calibration logs offline.
//!
//! Modes:
//! - Single run: `cargo run -p dangofbt-host --example replay_step -- <recording.tsv>`
//! - Guided per-window diagnosis:
//!   `cargo run -p dangofbt-host --example replay_step -- --guided-windows <recording.tsv>`
//! - Batch comparison across Classic, Quick, and Guided:
//!   `cargo run -p dangofbt-host --example replay_step -- --batch runs.tsv --threshold-deg 15 [--head-offset-ms -30] [--accel-scale 0.7]`
//!
//! Batch manifests are tab-separated with header `recording\tfit\tbone\tcorrection_deg`.
//! Paths are relative to the manifest, `fit` groups recordings from one strap placement,
//! and `correction_deg` is the signed turn from that run's starting alignment to an
//! independent reference (leave empty while keeping the trailing tab for unlabelled runs).
use std::collections::BTreeMap;
use std::fs::File;
use std::io::{self, BufRead, BufReader, Write};
use std::time::Duration;

use dangofbt_domain::{BONE_COUNT, Bone, BoneSpace, MonoTime, Point, Rotation, Vector, WorldSpace};
use dangofbt_solver::{AccelerationSample, StepMounting, StepMountingAlgorithm};

#[path = "replay_step/batch.rs"]
mod batch;
#[path = "replay_step/guided.rs"]
mod guided;
use batch::{Outcome, Variation};

type Result<T, E = Box<dyn std::error::Error>> = std::result::Result<T, E>;

fn rotation(q: [&str; 4]) -> Result<Rotation<BoneSpace, WorldSpace>> {
    Ok(Rotation::try_from_xyzw([
        q[0].parse()?,
        q[1].parse()?,
        q[2].parse()?,
        q[3].parse()?,
    ])?)
}

#[derive(Default, Clone, Copy)]
struct Counts {
    rotations: usize,
    accelerations: usize,
    poses: usize,
    paired: usize,
    gaps: usize,
    last_rotation: Option<u64>,
    longest_interval: u64,
    max_age: u64,
}

fn replay(input: impl BufRead, out: impl Write) -> Result<()> {
    simulate(input, out, None, Variation::Baseline, None).map(drop)
}

fn simulate(
    mut input: impl BufRead,
    mut out: impl Write,
    mode: Option<StepMountingAlgorithm>,
    variation: Variation,
    mut guided: Option<&mut guided::Report>,
) -> Result<Outcome> {
    let names: BTreeMap<_, _> = Bone::ALL
        .into_iter()
        .map(|b| (format!("{b:?}"), b))
        .collect();
    let bone = |name: &str| names.get(name).copied().ok_or("unknown body part");
    let mut line = String::new();
    input.read_line(&mut line)?;
    let mut columns = line.trim_end().split('\t');
    if columns.next() != Some("step-v1") {
        return Err("expected a step-v1 recording".into());
    }
    let start: u64 = columns.next().ok_or("missing start")?.parse()?;
    let algorithm = match columns.next() {
        Some("Enhanced") => StepMountingAlgorithm::Enhanced,
        Some("Quick") => StepMountingAlgorithm::Quick,
        Some("Classic") => StepMountingAlgorithm::Classic,
        _ => return Err("unknown step algorithm".into()),
    };
    let attempt: u64 = columns.next().ok_or("missing attempt")?.parse()?;
    let selected = columns
        .map(bone)
        .collect::<std::result::Result<Vec<_>, _>>()?;
    if selected.is_empty() {
        return Err("missing selected trackers".into());
    }
    if let Some(report) = &mut guided {
        report.algorithm = algorithm;
    }
    let algorithm = mode.unwrap_or(algorithm);
    let mut step = StepMounting::default();
    step.start_with_trackers(
        variation.time(start, false),
        algorithm,
        selected.iter().map(|&b| (b, b as u64)),
    );
    writeln!(out, "Attempt {attempt} · {algorithm:?} · elapsed seconds")?;
    let mut stats = [Counts::default(); BONE_COUNT];
    let mut ended = false;
    let mut incomplete = Some("MissingEnd");
    let mut elapsed = 0;
    let mut extra = 0;
    let mut row = 1;
    let mut head_admission = None;
    let mut prev = (step.status(), step.progress());
    if let Some(report) = &mut guided {
        report.free(start, prev.0, prev.1);
    }
    loop {
        line.clear();
        if input.read_line(&mut line)? == 0 {
            break;
        }
        row += 1;
        if ended {
            return Err("unexpected data after end".into());
        }
        let mut columns = line.trim_end_matches(['\r', '\n']).split('\t');
        let kind = columns.next().unwrap_or_default();
        let second = columns.next().ok_or("missing event time or result")?;
        let mut next = || columns.next().ok_or("missing field");
        match kind {
            "#raw" => continue,
            "end" => {
                incomplete = match second {
                    "complete" => None,
                    "truncated" if mode.is_some() => Some("Truncated"),
                    _ => return Err("truncated recording: no complete replay possible".into()),
                };
                let live = next()?;
                if live == "None" {
                    incomplete = incomplete.or(Some("Canceled"));
                    if guided.is_none() {
                        step.cancel();
                    }
                }
                if let Some(report) = &mut guided {
                    report.terminal = Some(guided::status(live)?);
                }
                writeln!(
                    out,
                    "Live result: {} {}",
                    if live == "None" { "Canceled" } else { live },
                    columns.collect::<Vec<_>>().join(" ")
                )?;
                ended = true;
                continue;
            }
            "applied_deg" => {
                writeln!(
                    out,
                    "Live {second}: {:.2}° applied",
                    next()?.parse::<f32>()?
                )?;
                continue;
            }
            _ => {}
        }
        let ns: u64 = second.parse()?;
        let at = variation.time(ns, kind == "head");
        let seconds = (i128::from(ns) - i128::from(start)) as f64 * 1e-9;
        match kind {
            "raw" => {
                let b = bone(next()?)?;
                let s = &mut stats[b.index()];
                let _captured: u64 = next()?.parse()?;
                let pose: u64 = next()?.parse()?;
                if guided.is_some() && b == Bone::Head {
                    head_admission = Some((pose, ns));
                }
                s.max_age = s.max_age.max(ns.saturating_sub(pose));
                if !next()?.is_empty() {
                    s.rotations += 1;
                    if let Some(last) = s.last_rotation.replace(pose) {
                        s.longest_interval = s.longest_interval.max(pose.saturating_sub(last));
                    }
                }
                if !columns.nth(6).ok_or("incomplete raw sample")?.is_empty() {
                    s.accelerations += 1;
                }
                continue;
            }
            "live" => {
                if let Some(report) = &mut guided {
                    report.live(ns, [next()?, next()?, next()?, next()?], &step, &selected)?;
                    continue;
                }
                writeln!(
                    out,
                    "{seconds:7.3} live    {}",
                    columns.collect::<Vec<_>>().join(" ")
                )?;
                continue;
            }
            "head" => {
                let p = Point::new(next()?.parse()?, next()?.parse()?, next()?.parse()?);
                step.observe_head_pose(at, p, rotation([next()?, next()?, next()?, next()?])?);
                stats[Bone::Head.index()].poses += 1;
            }
            "pose" => {
                let b = bone(next()?)?;
                let q = rotation([next()?, next()?, next()?, next()?])?;
                step.observe_tracker_pose(b as u64, at, q);
                if let Some(report) = &mut guided {
                    report.observe(b, at, q);
                }
                stats[b.index()].poses += 1;
            }
            "accel" => {
                let b = bone(next()?)?;
                let acceleration =
                    Vector::new(next()?.parse()?, next()?.parse()?, next()?.parse()?);
                let acceleration = match variation {
                    Variation::AccelScale(scale) => acceleration.scale(scale),
                    _ => acceleration,
                };
                step.observe_tracker_acceleration(
                    b as u64,
                    AccelerationSample { at, acceleration },
                );
                stats[b.index()].paired += 1;
            }
            "gap" => {
                let b = bone(next()?)?;
                step.tracker_gap(b as u64);
                if let Some(report) = &mut guided {
                    report.gap(b);
                }
                let s = &mut stats[b.index()];
                s.gaps += 1;
                let reason = next()?;
                if s.gaps <= 5 {
                    writeln!(out, "{seconds:7.3} {b:?} gap: {reason}")?;
                }
            }
            "invalid_head" => {
                writeln!(out, "{seconds:7.3} head invalid: {}", next()?)?;
                step.invalidate_head();
            }
            "advance" => step.advance(at),
            "resume" => {
                step.resume_motion(at);
            }
            "repeat" => {
                let cue = step.progress();
                step.repeat_motion(at, cue.motion, cue.retry);
            }
            _ => return Err(format!("unknown event on line {row}: {kind}").into()),
        }
        let now = (step.status(), step.progress());
        if batch::active(prev.0) {
            elapsed = elapsed.max(ns.saturating_sub(start));
            if now.0 == dangofbt_solver::StepMountingStatus::NeedMoreMovement
                && (prev.1.motion, prev.1.retry) != (now.1.motion, now.1.retry)
            {
                extra += 1;
            }
        }
        if now != prev {
            let (status, p) = now;
            if let Some(report) = &mut guided {
                let transition = match head_admission {
                    Some((pose, admitted)) if kind == "head" && pose == ns => admitted,
                    _ => ns,
                };
                report.free(transition, status, p);
                prev = now;
                continue;
            }
            write!(
                out,
                "{seconds:7.3} replay  {status:?} {:?} {} {}",
                p.motion, p.retry, p.prepare_seconds
            )?;
            for b in &selected {
                if let Some(issue) = p.bones[b.index()] {
                    write!(out, " {b:?}={issue:?}")?;
                }
                if p.reversed[b.index()] {
                    write!(out, " reversed={b:?}")?;
                }
            }
            writeln!(out)?;
            prev = now;
        }
    }
    let outcome = Outcome {
        selected,
        step,
        incomplete,
        elapsed: Duration::from_nanos(elapsed),
        extra,
    };
    if mode.is_some() {
        return Ok(outcome);
    }
    let step = &outcome.step;
    if !ended {
        return Err("incomplete recording: missing end row".into());
    }
    writeln!(
        out,
        "Replay fit: {:?} (before live device availability checks)",
        step.status()
    )?;
    for b in std::iter::once(Bone::Head).chain(outcome.selected.iter().copied()) {
        let s = stats[b.index()];
        write!(
            out,
            "{b:?}: raw q/a={}/{} solver pose/a={}/{} gaps={} max rotation interval={:.1}ms max pose age={:.1}ms",
            s.rotations,
            s.accelerations,
            s.poses,
            s.paired,
            s.gaps,
            s.longest_interval as f64 / 1e6,
            s.max_age as f64 / 1e6
        )?;
        if let Some(angle) = outcome.correction(b) {
            write!(out, " correction={angle:.2}°")?;
        } else if let Some(issue) = step.progress().bones[b.index()] {
            write!(out, " {issue:?}")?;
        }
        writeln!(out)?;
    }
    Ok(outcome)
}

#[cfg(test)]
#[test]
fn rejected_head_stream_replays_from_the_host_file() {
    use dangofbt_domain::{
        ChannelIndex, Command, HardwareTrackerId, IngressEvent, LiveChannel, PoseTime, RawRotation,
        RawSample, ResetKind, TrackerHardwareMeta, TrackerIdentity, TransportOrigin,
    };
    use dangofbt_host::{HostOptions, RunningServer};
    use std::fs;
    let dir = std::env::temp_dir().join(format!(
        "dangofbt-replay-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let server = RunningServer::start(HostOptions {
        udp_tracker_port: 0,
        solarxr_ws_port: None,
        enable_desktop_ipc: false,
        enable_hid: false,
        bindings_provider_auto_start: false,
        bind_loopback_only: true,
        ..HostOptions::desktop_default(dir.clone())
    })
    .unwrap();
    let handle = server.handle();
    let head = server.mint_ingress(TransportOrigin::Driver);
    let chest = server.mint_ingress(TransportOrigin::HidV3);
    let register = |port: &dangofbt_host::IngressPort, id, role| {
        let channel = LiveChannel {
            session: port.open_session().unwrap(),
            channel: ChannelIndex(0),
        };
        port.push_lifecycle(IngressEvent::TrackerRegistered {
            channel,
            identity: TrackerIdentity::Persistent(id),
            meta: TrackerHardwareMeta {
                intended_role: Some(role),
                reliable_reference: role == Bone::Head,
                ..Default::default()
            },
        })
        .unwrap();
        channel
    };
    let h = register(
        &head,
        HardwareTrackerId::Driver {
            hardware_id: "replay-private-id".into(),
        },
        Bone::Head,
    );
    let c = register(
        &chest,
        HardwareTrackerId::HidRadioV3 {
            hardware_id: [22; 8],
        },
        Bone::UpperChest,
    );
    let deadline = std::time::Instant::now() + Duration::from_secs(2);
    let chest_key = loop {
        if let Some(row) = handle.overview_snapshot().trackers.iter().find(|row| {
            matches!(
                row.identity,
                TrackerIdentity::Persistent(HardwareTrackerId::HidRadioV3 { .. })
            )
        }) {
            break row.key;
        }
        assert!(std::time::Instant::now() < deadline);
        std::thread::yield_now();
    };
    handle
        .submit_command(Command::AssignTracker {
            tracker: chest_key,
            epoch: handle.overview_snapshot().profile_epoch,
            bone: Some(Bone::UpperChest),
        })
        .unwrap()
        .wait_blocking()
        .unwrap();
    let frame = || {
        for (port, ch) in [(&head, h), (&chest, c)] {
            let stamp = port.now();
            port.try_push_sample(
                ch,
                RawSample {
                    captured_at: stamp,
                    pose_time: PoseTime(stamp.0),
                    rotation: Some(RawRotation::from_wire_xyzw([0., 0., 0., -2.])),
                    position: (ch == h).then(|| Point::new(0., 1.7, 0.)),
                    accel_mps2: (ch == c).then_some(Vector::Y),
                    mag_ut: (ch == c).then(|| Vector::new(13., 24., 35.)),
                },
            )
            .unwrap();
        }
    };
    frame();
    let reset = |kind| {
        handle
            .submit_command(Command::Reset(kind))
            .unwrap()
            .wait_blocking()
            .unwrap();
    };
    handle
        .submit_command(Command::SetEngineSetting {
            key: "stepMountingAlgorithm".into(),
            json: r#""quick""#.into(),
        })
        .unwrap()
        .wait_blocking()
        .unwrap();
    reset(ResetKind::Full);
    reset(ResetKind::MountingStep);
    frame();
    head.push_lifecycle(IngressEvent::ContinuityGap {
        session: h.session,
        channel: Some(h),
        dropped_packets: std::num::NonZeroU16::MIN,
    })
    .unwrap();
    let deadline = std::time::Instant::now() + Duration::from_secs(2);
    while handle.calibration_status().step_mounting_lifecycle
        == dangofbt_solver::ResetLifecycle::Running
    {
        assert!(std::time::Instant::now() < deadline);
        std::thread::yield_now();
    }
    assert_eq!(handle.step_attempt_id(), 1);
    server.shutdown().unwrap();
    let path = fs::read_dir(dir.join("logs"))
        .unwrap()
        .flatten()
        .map(|e| e.path())
        .find(|p| p.extension().is_some_and(|ext| ext == "tsv"))
        .unwrap();
    let data = fs::read_to_string(path).unwrap();
    fs::remove_dir_all(dir).unwrap();
    assert!(!data.contains("replay-private-id"));
    assert!(data.contains("\t-2\t\t\t\t0\t1\t0\t13\t24\t35\n"));
    let mut report = Vec::new();
    replay(data.as_bytes(), &mut report).unwrap();
    let report = String::from_utf8(report).unwrap();
    assert!(report.contains("· Quick ·"), "{report}");
    assert!(report.contains("head invalid: Source"), "{report}");
    assert!(
        report.contains("Live result: ErrorHeadTracking"),
        "{report}"
    );
    assert!(report.contains("Replay fit: ErrorHeadTracking"), "{report}");
    assert!(
        report.contains("UpperChest: raw q/a=1/1 solver pose/a=1/1"),
        "{report}"
    );
    assert!(replay(data.split("\nend\t").next().unwrap().as_bytes(), io::sink()).is_err());
    assert!(
        replay(
            data.replace("end\tcomplete", "end\ttruncated").as_bytes(),
            io::sink()
        )
        .is_err()
    );
}

const USAGE: &str = "\
usage:
  replay_step <recording.tsv>
  replay_step --guided-windows <recording.tsv>
  replay_step --batch <runs.tsv> --threshold-deg <deg> [--head-offset-ms <ms>] [--accel-scale <factor>]

batch manifest (TSV, paths relative to manifest):
  recording\\tfit\\tbone\\tcorrection_deg
  Leave correction_deg empty (keep the trailing tab) for unlabelled runs.";

fn main() -> Result<()> {
    let mut args = std::env::args_os().skip(1);
    let path = args.next().ok_or(USAGE)?;
    if path == "-h" || path == "--help" {
        writeln!(io::stdout().lock(), "{USAGE}")?;
        return Ok(());
    }
    if path == "--guided-windows" {
        let usage = "usage: replay_step --guided-windows <recording.tsv>";
        let file = args.next().ok_or(usage)?;
        if args.next().is_some() {
            return Err(usage.into());
        }
        return guided::run(BufReader::new(File::open(file)?), io::stdout().lock());
    }
    if path == "--batch" {
        return batch::run(args, io::stdout().lock());
    }
    replay(BufReader::new(File::open(path)?), io::stdout().lock())
}
