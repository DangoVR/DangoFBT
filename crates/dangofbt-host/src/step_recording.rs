use std::fs::{self, File};
use std::io::{self, BufWriter, Write};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use dangofbt_domain::{Bone, MonoTime};
use dangofbt_engine::{StepEvent, StepRecording};
use dangofbt_solver::{StepMountingStatus, StepProgress};

use dangofbt_host_core::server_logs::{ServerLogBuffer, format_utc_filename_stamp};

const KEEP: usize = 8;

fn ns(at: MonoTime) -> u128 {
    at.as_duration().as_nanos()
}

fn fields<const N: usize>(out: &mut impl Write, values: Option<[f32; N]>) -> io::Result<()> {
    for i in 0..N {
        out.write_all(b"\t")?;
        if let Some(values) = &values {
            write!(out, "{}", values[i])?;
        }
    }
    Ok(())
}

fn progress(out: &mut impl Write, status: StepMountingStatus, p: &StepProgress) -> io::Result<()> {
    write!(
        out,
        "\t{status:?}\t{:?}\t{}\t{}",
        p.motion, p.retry, p.prepare_seconds
    )?;
    for (bone, issue) in Bone::ALL.into_iter().zip(p.bones) {
        if let Some(issue) = issue {
            write!(out, "\t{bone:?}={issue:?}")?;
            if p.reversed[bone.index()] {
                write!(out, "\treversed={bone:?}")?;
            }
        }
    }
    writeln!(out)
}

fn encode(out: &mut impl Write, run: &StepRecording) -> io::Result<()> {
    write!(
        out,
        "step-v1\t{}\t{:?}\t{}",
        ns(run.started),
        run.algorithm,
        run.attempt
    )?;
    for bone in &run.selected {
        write!(out, "\t{bone:?}")?;
    }
    writeln!(out)?;
    writeln!(
        out,
        "#raw\tadmitted_ns\tbone\tcaptured_ns\tpose_ns\tqx\tqy\tqz\tqw\tx_m\ty_m\tz_m\tax_mps2\tay_mps2\taz_mps2\tmx_ut\tmy_ut\tmz_ut"
    )?;
    for event in &run.events {
        match event {
            StepEvent::Raw(at, bone, s) => {
                write!(
                    out,
                    "raw\t{}\t{bone:?}\t{}\t{}",
                    ns(*at),
                    ns(s.captured_at.0),
                    ns(s.pose_time.0)
                )?;
                fields(out, s.rotation.map(|q| q.observed_xyzw()))?;
                fields(out, s.position.map(|p| p.0))?;
                fields(out, s.accel_mps2.map(|v| v.0))?;
                fields(out, s.mag_ut.map(|v| v.0))?;
                writeln!(out)?;
            }
            StepEvent::Head(at, p, q) => {
                write!(out, "head\t{}", ns(*at))?;
                fields(out, Some(p.0))?;
                fields(out, Some(q.xyzw()))?;
                writeln!(out)?;
            }
            StepEvent::Pose(at, bone, q) => {
                write!(out, "pose\t{}\t{bone:?}", ns(*at))?;
                fields(out, Some(q.xyzw()))?;
                writeln!(out)?;
            }
            StepEvent::Accel(at, bone, v) => {
                write!(out, "accel\t{}\t{bone:?}", ns(*at))?;
                fields(out, Some(v.0))?;
                writeln!(out)?;
            }
            StepEvent::Gap(at, bone, reason) => {
                writeln!(out, "gap\t{}\t{bone:?}\t{reason:?}", ns(*at))?
            }
            StepEvent::InvalidHead(at, reason) => {
                writeln!(out, "invalid_head\t{}\t{reason:?}", ns(*at))?
            }
            StepEvent::Advance(at) => writeln!(out, "advance\t{}", ns(*at))?,
            StepEvent::Repeat(at) => writeln!(out, "repeat\t{}", ns(*at))?,
            StepEvent::Resume(at) => writeln!(out, "resume\t{}", ns(*at))?,
            StepEvent::Progress(at, status, p) => {
                write!(out, "live\t{}", ns(*at))?;
                progress(out, *status, p)?;
            }
        }
    }
    for (bone, yaw) in Bone::ALL.into_iter().zip(run.applied_yaw_deg) {
        if let Some(yaw) = yaw {
            writeln!(out, "applied_deg\t{bone:?}\t{yaw}")?;
        }
    }
    write!(
        out,
        "end\t{}",
        if run.truncated {
            "truncated"
        } else {
            "complete"
        }
    )?;
    progress(out, run.status, &run.progress)?;
    out.flush()
}

fn persist(dir: &Path, run: &StepRecording) -> io::Result<PathBuf> {
    fs::create_dir_all(dir)?;
    let now = SystemTime::now();
    let stamp = format_utc_filename_stamp(now);
    let subsec = now
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap_or_default()
        .subsec_nanos();
    let name = format!("step-{stamp}-{subsec:09}-{:04}", run.attempt);
    let path = dir.join(format!("{name}.tsv"));
    let temp = path.with_extension("tsv.part");
    let mut options = File::options();
    options.create_new(true).write(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    let file = options.open(&temp)?;
    if let Err(error) =
        encode(&mut BufWriter::new(file), run).and_then(|()| fs::rename(&temp, &path))
    {
        let _ = fs::remove_file(temp);
        return Err(error);
    }
    Ok(path)
}

fn prune(dir: &Path, newest: &Path) -> io::Result<()> {
    let mut previous = Vec::new();
    for entry in fs::read_dir(dir)? {
        let path = entry?.path();
        let Some(name) = path.file_name().and_then(|v| v.to_str()) else {
            continue;
        };
        let Some(id) = name
            .strip_prefix("step-")
            .and_then(|n| n.strip_suffix(".tsv"))
        else {
            continue;
        };
        if path != newest
            && id.split('-').map(str::len).eq([8, 6, 9, 4])
            && id.bytes().all(|b| b.is_ascii_digit() || b == b'-')
        {
            previous.push(path);
        }
    }
    previous.sort_unstable();
    for old in previous.iter().rev().skip(KEEP - 1) {
        fs::remove_file(old)?;
    }
    Ok(())
}

#[cfg(test)]
#[test]
fn rotation_only_removes_old_step_recordings() {
    let dir = std::env::temp_dir().join(format!("dangofbt-rotation-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let recording = |i| dir.join(format!("step-20260605-111213-000000000-{i:04}.tsv"));
    let other = dir.join("step-analysis.tsv");
    File::create(&other).unwrap();
    for i in 0..=KEEP {
        File::create(recording(i)).unwrap();
    }
    prune(&dir, &recording(KEEP)).unwrap();
    assert!(!recording(0).exists());
    assert!((1..=KEEP).all(|i| recording(i).exists()));
    assert!(other.exists());
    fs::remove_dir_all(dir).unwrap();
}

pub(crate) fn save(config: &Path, run: &StepRecording, logs: &ServerLogBuffer) {
    let dir = config.join("logs");
    match persist(&dir, run) {
        Ok(path) => {
            let message = format!("Step recording: {}", path.display());
            if run.truncated {
                logs.warn(
                    "calibration",
                    format!("{message} (incomplete: event limit reached)"),
                );
            } else {
                logs.info("calibration", message);
            }
            if let Err(err) = prune(&dir, &path) {
                logs.warn(
                    "calibration",
                    format!("Could not remove old step recordings: {err}"),
                );
            }
        }
        Err(err) => logs.warn(
            "calibration",
            format!("Could not save step recording in {}: {err}", dir.display()),
        ),
    }
}
