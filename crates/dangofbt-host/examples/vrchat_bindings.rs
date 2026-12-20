use std::env;
use std::fs::File;
use std::io::{self, BufWriter, Write};
use std::path::Path;
use std::thread;
use std::time::Duration;

use dangofbt_domain::{
    BONE_COUNT, BindingOffset, Command, GameOffsets, Metres, ROUTE_VRCHAT, ResetKind,
};
use dangofbt_host::recording::TakePlayer;
use dangofbt_host::vrchat_trial::{HeadPosition, Offsets, Sample, Trial, encode_sample};
use dangofbt_host::{HostOptions, RunningServer};
use dangofbt_protocol::osc::vrchat::{TRACKER_COUNT, tracker_bones};
use dangofbt_state::ConfigStore;

type Result<T, E = Box<dyn std::error::Error + Send + Sync>> = std::result::Result<T, E>;

const HELP: &str =
    "vrchat_bindings replay TAKE.dangofbt_rec OUT.tsv SLOTS [SLOT:UP_CM:FORWARD_CM ...]
vrchat_bindings live CONFIG_DIR OUT.tsv off|pulse|continuous [SLOT:UP_CM:FORWARD_CM ...]

Slots: 1 hip, 2/3 feet, 4/5 knees, 6 chest, 7/8 elbows (left before right).
Example: replay walk.dangofbt_rec walk.tsv 1,2,3,4,5 4:4:0
Each axis accepts -15 to +15 cm. Up and forward turn with the segment.
Positive up moves a knee point toward the hip or an elbow point toward the
shoulder. Omitted offsets are zero.
Replay simulates the listed slots with candidate offsets and head position
on every solve. It does not replay live switches or send packets.

Live starts a headless server. Stop the desktop app first. Use a copy of a
calibrated profile with VRChat OSC trackers enabled. Live uses its routes and
destination. Use automatic networking (OSCQuery) and enable head and wrist
sharing in VRChat. Build with --features hid for USB receivers.
Keep head position mode and physical calibration fixed across comparisons.

Enter one command per line:
  s                 Check incoming trackers, assignments and OSC status.
  reset             Full DangoFBT reset after 3 seconds. Stand facing forward.
                    Do this before the trial, not between a and b. This sends yaw.
  a                 Physical points (initial). Calibrate FBT and perform the motion.
  b                 Candidate points. Recalibrate FBT before repeating the motion.
  p                 Send one head position in pulse mode.
  record PATH       Save a physical .dangofbt_rec from now until exit.
  q                 Finish and flush the log. End of input also stops the server.
For the calibration control, switch from a to b after calibration without
recalibrating. Restore a and recalibrate afterward. TSV coordinates are in
DangoFBT world meters before Unity conversion. A UDP send does not confirm binding.";

fn slot(text: &str) -> Result<usize> {
    let n = text.parse::<usize>()?;
    if !(1..=TRACKER_COUNT).contains(&n) {
        return Err(format!("slot {n} outside 1..={TRACKER_COUNT}").into());
    }
    Ok(n - 1)
}

fn centimetres(text: &str) -> Result<Metres> {
    let cm = text.parse::<f32>()?;
    let limit = GameOffsets::LIMIT_CM;
    if !(-limit..=limit).contains(&cm) {
        return Err(format!("offset {text} outside -{limit}..={limit} cm").into());
    }
    Ok(Metres(cm / 100.0))
}

fn offsets(specs: &[String]) -> Result<Offsets> {
    let mut seen = [false; TRACKER_COUNT];
    let mut values = Offsets::default();
    for spec in specs {
        let mut parts = spec.split(':');
        let (Some(id), Some(up), Some(forward), None) =
            (parts.next(), parts.next(), parts.next(), parts.next())
        else {
            return Err(format!("expected SLOT:UP_CM:FORWARD_CM, got {spec}").into());
        };
        let index = slot(id)?;
        if seen[index] {
            return Err(format!("duplicate offset for slot {id}").into());
        }
        seen[index] = true;
        values[index] = BindingOffset {
            up: centimetres(up)?,
            forward: centimetres(forward)?,
        };
    }
    Ok(values)
}

fn log(path: &Path) -> io::Result<BufWriter<File>> {
    let mut out = BufWriter::new(File::create_new(path)?);
    writeln!(
        out,
        "sequence\tsolved_ns\tsent_ms\ttarget\ttopology\tmode\thead_position\tslot\tbone\tup_cm\tforward_cm\traw_x\traw_y\traw_z\tout_x\tout_y\tout_z"
    )?;
    Ok(out)
}

fn write_sample(
    out: &mut impl Write,
    sample: &Sample,
    offsets: &Offsets,
    delivery: Option<(f64, std::net::SocketAddr)>,
) -> io::Result<usize> {
    let mode = if sample.candidate {
        "candidate"
    } else {
        "physical"
    };
    let mut count = 0;
    for (index, bone) in tracker_bones().enumerate() {
        let Some(point) = sample.points[index] else {
            continue;
        };
        let offset = if sample.candidate {
            offsets[index]
        } else {
            BindingOffset::default()
        };
        let [x, y, z] = point.original.0;
        let [u, v, w] = point.output.0;
        write!(
            out,
            "{}\t{}\t",
            sample.sequence,
            sample.solved_at.0.as_duration().as_nanos()
        )?;
        if let Some((ms, target)) = delivery {
            write!(out, "{ms:.6}\t{target}")?;
        } else {
            write!(out, "\t")?;
        }
        writeln!(
            out,
            "\t{}\t{mode}\t{}\t{}\t{bone:?}\t{:.3}\t{:.3}\t{x}\t{y}\t{z}\t{u}\t{v}\t{w}",
            sample.topology.0,
            sample.head_position,
            index + 1,
            offset.up.0 * 100.0,
            offset.forward.0 * 100.0
        )?;
        count += 1;
    }
    Ok(count)
}

fn replay(path: &Path, output: &Path, slots: &str, offsets: &Offsets) -> Result<usize> {
    let mut routes = [0; BONE_COUNT];
    for id in slots.split(',') {
        let bone = tracker_bones().nth(slot(id)?).unwrap();
        routes[bone.index()] = ROUTE_VRCHAT;
    }
    let mut out = log(output)?;
    let mut bytes = Vec::with_capacity(8192);
    let mut points = 0;
    TakePlayer::visit_poses(path, |frame| {
        bytes.clear();
        let sample = encode_sample(frame, &routes, Some(offsets), true, &mut bytes)?;
        points += write_sample(&mut out, &sample, offsets, None)?;
        Ok(())
    })?;
    out.flush()?;
    Ok(points)
}

fn live(dir: &Path, output: &Path, head: HeadPosition, offsets: Offsets) -> Result<usize> {
    if !dir.is_dir() {
        return Err(format!("missing configuration directory: {}", dir.display()).into());
    }
    if !ConfigStore::new(dir)
        .load()?
        .settings()
        .vrchat_osc_enabled()
    {
        return Err("enable VRChat OSC trackers in the isolated profile first".into());
    }
    let mut out = log(output)?;
    let (trial, samples) = Trial::new(offsets, head);
    let options = HostOptions {
        enable_desktop_ipc: false,
        bindings_provider_auto_start: false,
        solarxr_ws_port: None,
        solarxr_ws_compat_port: None,
        ..HostOptions::desktop_default(dir.to_owned())
    };
    let server = RunningServer::start_with_binding_trial(options, Some(trial.clone()))?;
    let engine = server.handle();
    if let Some(error) = engine.vrchat_osc_status().input_error {
        return Err(error.into());
    }
    let writer = thread::spawn(move || -> io::Result<usize> {
        let mut points = 0;
        let mut last = None;
        for sent in samples {
            let sample = sent.sample;
            points += write_sample(
                &mut out,
                &sample,
                &offsets,
                Some((sent.sent_ms, sent.target)),
            )?;
            let state = (
                sample.candidate,
                sample.points.map(|p| p.is_some()),
                sent.target,
            );
            if last != Some(state) {
                let mode = if sample.candidate {
                    "candidate"
                } else {
                    "physical"
                };
                eprint!("{mode} to {} | slots:", sent.target);
                for (index, present) in state.1.iter().enumerate() {
                    if *present {
                        eprint!(" {}", index + 1);
                    }
                }
                eprintln!();
                last = Some(state);
            }
        }
        out.flush()?;
        Ok(points)
    });
    eprintln!(
        "Waiting for OSC output. [s] inputs  [reset] full reset in 3 s  [a] physical  [b] candidate  [p] pulse  [record PATH] capture  [q] finish"
    );
    let mut recording = false;
    let mut read_error = None;
    for line in io::stdin().lines() {
        let line = match line {
            Ok(line) => line,
            Err(error) => {
                read_error = Some(error);
                break;
            }
        };
        match line.trim() {
            "s" => {
                let osc = engine.vrchat_osc_status();
                eprintln!(
                    "OSCQuery: {} | tracking input: {:?} | output: {}",
                    osc.oscquery_state, osc.tracking_data_state, osc.output_state
                );
                let overview = engine.overview_snapshot();
                if overview.trackers.is_empty() {
                    eprintln!("No tracker inputs.");
                }
                for row in &overview.trackers {
                    match row.assigned_bone {
                        Some(bone) => eprint!("{bone:?}"),
                        None => eprint!("Unassigned"),
                    }
                    let fallback = if row.fallback_active {
                        " (fallback)"
                    } else {
                        ""
                    };
                    eprintln!(": {:?}{fallback}, {} samples/s", row.status, row.tps);
                }
            }
            "reset" => {
                eprintln!("Face forward and stand still. Full reset in 3 seconds.");
                thread::sleep(Duration::from_secs(3));
                match engine
                    .submit(Command::Reset(ResetKind::Full))
                    .and_then(|ticket| ticket.wait_blocking())
                {
                    Ok(_) => eprintln!("Full reset applied."),
                    Err(error) => eprintln!("Full reset failed: {error}"),
                }
            }
            "a" => trial.use_candidate(false),
            "b" => trial.use_candidate(true),
            "p" if head == HeadPosition::Pulse => trial.pulse_head_position(),
            "p" => eprintln!("Restart in pulse mode to send a single head position."),
            "q" => break,
            line if line.starts_with("record ") => {
                let path = line[7..].trim();
                match engine.start_capture(path.into(), env!("CARGO_PKG_VERSION").into()) {
                    Ok(()) => {
                        recording = true;
                        eprintln!("Recording to {path}");
                    }
                    Err(error) => eprintln!("{error}"),
                }
            }
            _ => eprintln!("Expected s, reset, a, b, p, record PATH or q."),
        }
    }
    let shutdown = server.shutdown();
    let capture = engine.capture_status();
    drop(engine);
    let dropped = trial.dropped_samples();
    drop(trial);
    let points = writer.join().map_err(|_| "sample writer panicked")??;
    shutdown?;
    if let Some(error) = read_error {
        return Err(error.into());
    }
    if recording && capture.phase != "saved" {
        return Err(capture.error.unwrap_or_else(|| capture.phase.into()).into());
    }
    if dropped != 0 {
        return Err(format!("incomplete log: {dropped} sent frames lost by the writer").into());
    }
    Ok(points)
}

fn main() -> Result<()> {
    let args: Vec<_> = env::args().skip(1).collect();
    if args.is_empty() || matches!(args[0].as_str(), "--help" | "-h") {
        println!("{HELP}");
        return Ok(());
    }
    let [mode, source, output, option, rest @ ..] = args.as_slice() else {
        return Err(HELP.into());
    };
    let offsets = offsets(rest)?;
    let input = Path::new(source);
    let path = Path::new(output);
    let points = match mode.as_str() {
        "replay" => thread::scope(|scope| {
            thread::Builder::new()
                .stack_size(32 * 1024 * 1024)
                .spawn_scoped(scope, || replay(input, path, option, &offsets))?
                .join()
                .map_err(|_| "replay worker panicked")?
        })?,
        "live" => {
            let head = match option.as_str() {
                "off" => HeadPosition::Off,
                "pulse" => HeadPosition::Pulse,
                "continuous" => HeadPosition::Continuous,
                _ => return Err("expected head position mode off, pulse or continuous".into()),
            };
            live(input, path, head, offsets)?
        }
        _ => return Err(HELP.into()),
    };
    if points == 0 {
        return Err(
            "no numbered points logged; check the recording, active routes and OSC target".into(),
        );
    }
    eprintln!("Wrote {points} numbered positions to {output}");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signed_centimetres_select_only_the_requested_slots() {
        let values = offsets(&["4:4:-1.5".into(), "8:-15:15".into()]).unwrap();
        assert_eq!(values[3].up, Metres(0.04));
        assert_eq!(values[3].forward, Metres(-0.015));
        assert_eq!(values[4], BindingOffset::default());
        assert_eq!(values[7].up, Metres(-0.15));
        assert_eq!(values[7].forward, Metres(0.15));
        for bad in [
            "0:1:0",
            "9:0:0",
            "1:NaN:0",
            "4:0:inf",
            "4:-15.1:0",
            "4:0:15.1",
            "3:2",
            "3:2:0:1",
        ] {
            assert!(offsets(&[bad.into()]).is_err(), "{bad}");
        }
        assert!(offsets(&["4:0:0".into(), "4:1:2".into()]).is_err());
    }
}
