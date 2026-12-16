use super::*;
use dangofbt_solver::StepMountingStatus;
use std::ffi::OsString;
use std::path::PathBuf;

#[derive(Clone, Copy, Debug)]
pub(super) enum Variation {
    Baseline,
    HeadOffset(i64),
    AccelScale(f32),
}

impl Variation {
    pub(super) fn time(self, ns: u64, head: bool) -> MonoTime {
        // Shift the epoch for negative offsets instead of clamping early samples to zero.
        let shift = match self {
            Self::HeadOffset(ms) if head == (ms > 0) => ms.unsigned_abs(),
            _ => 0,
        };
        MonoTime::from_elapsed(Duration::from_nanos(ns) + Duration::from_millis(shift))
    }
}

pub(super) struct Outcome {
    pub selected: Vec<Bone>,
    pub step: StepMounting,
    pub incomplete: Option<&'static str>,
    pub elapsed: Duration,
    pub extra: usize,
}

pub(super) fn active(status: StepMountingStatus) -> bool {
    use StepMountingStatus::*;
    matches!(
        status,
        WaitingForMovement | Recording | NeedMoreMovement | Processing
    )
}

impl Outcome {
    pub(super) fn correction(&self, bone: Bone) -> Option<f32> {
        let [_, y, _, w] = self.step.result(bone)?.heading_alignment.xyzw();
        Some((2.0 * y.atan2(w)).to_degrees())
    }

    fn status(&self, bone: Bone) -> String {
        let status = self.step.status();
        if let Some(reason) = self.incomplete {
            format!("Incomplete:{reason}")
        } else if active(status) {
            format!("Incomplete:{status:?}")
        } else if self.step.result(bone).is_none() {
            format!("Failed:{status:?}")
        } else {
            format!("{status:?}")
        }
    }
}

const HEADER: &str = "recording\tfit\tbone\tcorrection_deg";
const USAGE: &str = "usage: replay_step --batch runs.tsv --threshold-deg 15 [--head-offset-ms -30] [--accel-scale 0.7]";

struct Reference<'a> {
    fit: &'a str,
    angles: BTreeMap<&'a str, Option<f64>>,
}

fn manifest(text: &str) -> Result<BTreeMap<&str, Reference<'_>>> {
    let mut lines = text.lines();
    if lines.next() != Some(HEADER) {
        return Err(format!("expected header: {HEADER}").into());
    }
    let mut files = BTreeMap::new();
    for (i, line) in lines.enumerate() {
        let mut fields = line.split('\t');
        let [Some(path), Some(fit), Some(bone), Some(angle)] =
            std::array::from_fn(|_| fields.next())
        else {
            return Err(format!("expected four fields on manifest line {}", i + 2).into());
        };
        if fields.next().is_some() || path.is_empty() || fit.is_empty() || bone.is_empty() {
            return Err(format!("invalid manifest line {}", i + 2).into());
        }
        let angle = if angle.is_empty() {
            None
        } else {
            let degrees: f64 = angle.parse()?;
            if !degrees.is_finite() {
                return Err(format!("invalid reference for {path} {bone}").into());
            }
            Some(degrees)
        };
        let file = files.entry(path).or_insert_with(|| Reference {
            fit,
            angles: BTreeMap::new(),
        });
        if file.fit != fit || file.angles.insert(bone, angle).is_some() {
            return Err(format!("conflicting fit or duplicate bone for {path} {bone}").into());
        }
    }
    if files.is_empty() {
        return Err("manifest has no recordings".into());
    }
    Ok(files)
}

fn wrap(deg: f64) -> f64 {
    (deg + 180.0).rem_euclid(360.0) - 180.0
}

fn value(number: Option<f64>) -> String {
    number.map_or_else(|| "N/A".into(), |v| format!("{v:.4}"))
}

#[derive(Default)]
struct Summary<'a> {
    attempts: usize,
    accepted: usize,
    errors: Vec<f64>,
    fits: BTreeMap<&'a str, Vec<f64>>,
}

impl<'a> Summary<'a> {
    fn add(
        &mut self,
        fit: &'a str,
        correction: Option<f64>,
        reference: Option<f64>,
    ) -> Option<f64> {
        self.attempts += 1;
        self.accepted += usize::from(correction.is_some());
        let residuals = self.fits.entry(fit).or_default();
        let error = wrap(correction? - reference?);
        residuals.push(error);
        self.errors.push(error.abs());
        Some(error.abs())
    }

    fn metrics(&mut self, threshold: f64) -> String {
        let n = self.errors.len();
        if n == 0 {
            return "N/A\tN/A\tN/A".into();
        }
        self.errors.sort_unstable_by(f64::total_cmp);
        let median = (self.errors[(n - 1) / 2] + self.errors[n / 2]) / 2.0;
        let p95 = self.errors[(95 * n).div_ceil(100) - 1];
        let false_successes = self.errors.iter().filter(|&&e| e > threshold).count();
        format!("{false_successes}\t{median:.4}\t{p95:.4}")
    }
}

fn spread(residuals: &[f64]) -> Option<f64> {
    residuals
        .iter()
        .enumerate()
        .flat_map(|(i, &a)| residuals[..i].iter().map(move |&b| wrap(a - b).abs()))
        .reduce(f64::max)
}

pub(super) fn run(mut args: impl Iterator<Item = OsString>, mut out: impl Write) -> Result<()> {
    let path = PathBuf::from(args.next().ok_or(USAGE)?);
    let mut threshold = None;
    let mut offset = None;
    let mut scale = None;
    while let Some(flag) = args.next() {
        let arg = args.next().ok_or(USAGE)?;
        let arg = arg.to_str().ok_or(USAGE)?;
        match flag.to_str() {
            Some("--threshold-deg") if threshold.is_none() => threshold = Some(arg.parse::<f64>()?),
            Some("--head-offset-ms") if offset.is_none() => offset = Some(arg.parse::<i64>()?),
            Some("--accel-scale") if scale.is_none() => scale = Some(arg.parse::<f32>()?),
            _ => return Err(USAGE.into()),
        }
    }
    let threshold = threshold.ok_or(USAGE)?;
    if !(0.0..=180.0).contains(&threshold) {
        return Err("threshold must be 0 to 180 degrees".into());
    }
    if scale.is_some_and(|s| !s.is_finite() || s < 0.0) {
        return Err("acceleration scale must be finite and nonnegative".into());
    }
    let variations = [
        Some(Variation::Baseline),
        offset.map(Variation::HeadOffset),
        scale.map(Variation::AccelScale),
    ];
    let text = std::fs::read_to_string(&path)?;
    let files = manifest(&text)?;
    let mut summaries = BTreeMap::new();
    writeln!(
        out,
        "row\tmode\tvariation\tbone\tthreshold_deg\trecording\tfit\tstatus\textra_prompts\telapsed_s\treference_deg\tcorrection_deg\tabs_error_deg\tattempts\taccepted\tscored\tfalse_successes\tmedian_deg\tp95_deg\tspread_deg"
    )?;
    for (file, reference) in files {
        let data = std::fs::read(path.with_file_name(file)).map_err(|e| format!("{file}: {e}"))?;
        for variation in variations.into_iter().flatten() {
            for (mode, algorithm) in [
                ("Classic", StepMountingAlgorithm::Classic),
                ("Quick", StepMountingAlgorithm::Quick),
                ("Guided", StepMountingAlgorithm::Enhanced),
            ] {
                let result = simulate(&data[..], io::sink(), Some(algorithm), variation, None)
                    .map_err(|e| format!("{file}: {e}"))?;
                if result.selected.len() != reference.angles.len() {
                    return Err(
                        format!("{file}: expected one reference row per selected bone").into(),
                    );
                }
                for &bone in &result.selected {
                    let name = format!("{bone:?}");
                    let angle = *reference
                        .angles
                        .get(name.as_str())
                        .ok_or_else(|| format!("{file}: missing reference row for {name}"))?;
                    let key = format!("{mode}\t{variation:?}\t{name}\t{threshold}");
                    let entry = summaries.entry(key);
                    let key = entry.key().as_str();
                    write!(out, "run\t{key}\t{file}\t")?;
                    let summary = entry.or_insert_with(Summary::default);
                    let correction = result
                        .incomplete
                        .is_none()
                        .then(|| result.correction(bone))
                        .flatten()
                        .map(f64::from);
                    let error = summary.add(reference.fit, correction, angle);
                    writeln!(
                        out,
                        "{}\t{}\t{}\t{:.6}\t{}\t{}\t{}\t\t\t\t{}\t\t\t",
                        reference.fit,
                        result.status(bone),
                        result.extra,
                        result.elapsed.as_secs_f64(),
                        value(angle),
                        value(correction),
                        value(error),
                        error.map_or("N/A", |e| if e > threshold { "1" } else { "0" })
                    )?;
                }
            }
        }
    }
    for (key, mut summary) in summaries {
        let metrics = summary.metrics(threshold);
        writeln!(
            out,
            "summary\t{key}\t\t\t\t\t\t\t\t\t{}\t{}\t{}\t{metrics}\t",
            summary.attempts,
            summary.accepted,
            summary.errors.len()
        )?;
        for (fit, residuals) in summary.fits {
            writeln!(
                out,
                "fit\t{key}\t\t{fit}\t\t\t\t\t\t\t\t\t{}\t\t\t\t{}",
                residuals.len(),
                value(spread(&residuals))
            )?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn errors_wrap_across_the_seam_and_exclude_unscored_trials() {
        let mut summary = Summary::default();
        assert_eq!(summary.add("a", Some(179.), Some(-179.)), Some(2.));
        assert_eq!(summary.add("a", Some(-177.), Some(179.)), Some(4.));
        assert_eq!(summary.add("b", Some(180.), Some(-180.)), Some(0.));
        assert_eq!(summary.add("b", Some(42.), None), None);
        assert_eq!(summary.add("b", None, Some(42.)), None);
        assert_eq!(summary.metrics(2.), "1\t2.0000\t4.0000");
        assert_eq!(spread(&summary.fits["a"]), Some(6.));
        assert_eq!(spread(&summary.fits["b"]), None);
        assert_eq!(spread(&[179., -179.]), Some(2.));
        assert_eq!(summary.accepted, 4);
        assert_eq!(summary.attempts, 5);
    }

    #[test]
    fn empty_reference_is_not_zero_or_a_false_success() {
        let text = format!("{HEADER}\nrun.tsv\tfit1\tUpperChest\t\n");
        let files = manifest(&text).unwrap();
        let mut summary = Summary::default();
        summary.add("fit1", Some(30.), files["run.tsv"].angles["UpperChest"]);
        assert_eq!(summary.metrics(10.), "N/A\tN/A\tN/A");
        assert_eq!(spread(&summary.fits["fit1"]), None);
        assert!(manifest(&format!("{text}run.tsv\tfit1\tUpperChest\t0\n")).is_err());
        assert!(manifest(&format!("{HEADER}\nrun.tsv\tfit1\tUpperChest\tNaN")).is_err());
    }

    #[test]
    fn canceled_unlabelled_batch_keeps_all_report_columns() {
        let dir = std::env::temp_dir().join(format!("step-canceled-{}", std::process::id()));
        std::fs::create_dir(&dir).unwrap();
        let manifest = dir.join("runs.tsv");
        std::fs::write(&manifest, format!("{HEADER}\nrun.tsv\tA\tUpperChest\t\n")).unwrap();
        std::fs::write(
            dir.join("run.tsv"),
            "step-v1\t0\tQuick\t1\tUpperChest\nadvance\t100000000\nend\tcomplete\tNone\n",
        )
        .unwrap();
        let mut out = Vec::new();
        let args = [
            manifest.into_os_string(),
            "--threshold-deg".into(),
            "15".into(),
        ];
        let result = run(args.into_iter(), &mut out);
        std::fs::remove_dir_all(dir).unwrap();
        result.unwrap();
        let report = String::from_utf8(out).unwrap();
        let mut counts = [0; 3];
        for line in report.lines() {
            let cols: Vec<_> = line.split('\t').collect();
            assert_eq!(cols.len(), 20, "{line}");
            match cols[0] {
                "row" => continue,
                "run" => {
                    counts[0] += 1;
                    assert_eq!(cols[7], "Incomplete:Canceled");
                    assert_eq!(&cols[10..13], &["N/A", "N/A", "N/A"]);
                    assert_eq!(cols[16], "N/A");
                }
                "summary" => {
                    counts[1] += 1;
                    assert_eq!(&cols[13..19], &["1", "0", "0", "N/A", "N/A", "N/A"]);
                }
                "fit" => {
                    counts[2] += 1;
                    assert_eq!(cols[6], "A");
                    assert_eq!(cols[15], "0");
                    assert_eq!(cols[19], "N/A");
                }
                _ => panic!("{line}"),
            }
        }
        assert_eq!(counts, [3, 3, 3]);
    }

    #[test]
    fn replay_stops_at_last_event_and_changes_only_the_requested_clock() {
        let data = "step-v1\t0\tQuick\t1\tUpperChest\n\
                    head\t0\t0\t1.7\t0\t0\t0\t0\t1\n\
                    advance\t180000000\n";
        let replay = |suffix: &str, variation| {
            simulate(
                format!("{data}{suffix}").as_bytes(),
                io::sink(),
                Some(StepMountingAlgorithm::Enhanced),
                variation,
                None,
            )
            .unwrap()
        };
        let done = "end\tcomplete\tDone\n";
        for variation in [Variation::Baseline, Variation::AccelScale(0.5)] {
            let result = replay(done, variation);
            assert!(result.status(Bone::UpperChest).starts_with("Incomplete:"));
            assert_eq!(result.elapsed, Duration::from_millis(180));
            assert_eq!(result.correction(Bone::UpperChest), None);
        }
        let shifted = replay(done, Variation::HeadOffset(-30));
        assert_eq!(shifted.status(Bone::UpperChest), "Failed:ErrorHeadTracking");
        assert_eq!(shifted.elapsed, Duration::from_millis(180));
        assert_eq!(
            replay("", Variation::Baseline).incomplete,
            Some("MissingEnd")
        );
        assert_eq!(
            replay("end\ttruncated\tDone\n", Variation::Baseline).incomplete,
            Some("Truncated")
        );
    }
}
