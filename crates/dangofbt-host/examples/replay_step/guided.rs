use super::*;
use dangofbt_solver::{StepMotion, StepMotionWindow, StepMountingStatus as Status, StepProgress};

#[derive(Clone, Copy, PartialEq, Eq)]
struct Cue {
    status: Status,
    motion: StepMotion,
    retry: u8,
    prepare: u8,
}

pub(super) fn status(status: &str) -> Result<Status> {
    Ok(match status {
        "None" => Status::None,
        "WaitingForMovement" => Status::WaitingForMovement,
        "Recording" => Status::Recording,
        "NeedMoreMovement" => Status::NeedMoreMovement,
        "Processing" => Status::Processing,
        "Done" => Status::Done,
        "Partial" => Status::Partial,
        "ErrorHeadTracking" => Status::ErrorHeadTracking,
        "ErrorNoData" => Status::ErrorNoData,
        "ErrorThresholdExceeded" => Status::ErrorThresholdExceeded,
        "ErrorTimeout" => Status::ErrorTimeout,
        _ => return Err(format!("unknown live status: {status}").into()),
    })
}

impl Cue {
    fn parse([state, motion, retry, prepare]: [&str; 4]) -> Result<Self> {
        let status = status(state)?;
        let motion = match motion {
            "Stand" => StepMotion::Stand,
            "Step" => StepMotion::Step,
            "Bend" => StepMotion::Bend,
            "Heels" => StepMotion::Heels,
            "Lean" => StepMotion::Lean,
            "Arms" => StepMotion::Arms,
            _ => return Err(format!("unknown live motion: {motion}").into()),
        };
        Ok(Self {
            status,
            motion,
            retry: retry.parse()?,
            prepare: prepare.parse()?,
        })
    }

    fn action(self) -> Option<(StepMotion, u8)> {
        (self.status == Status::NeedMoreMovement
            && !matches!(self.motion, StepMotion::Stand | StepMotion::Step))
        .then_some((self.motion, self.retry))
    }
}

#[derive(Default)]
struct Track {
    window: StepMotionWindow,
    gaps: usize,
}

struct Action {
    start: u64,
    begin: Option<u64>,
    tracks: [Track; BONE_COUNT],
}

impl Action {
    fn finish(
        &self,
        out: &mut impl Write,
        step: &StepMounting,
        selected: &[Bone],
        (motion, retry): (StepMotion, u8),
        at: MonoTime,
    ) -> Result<()> {
        let Some(begin) = self.begin else {
            return Ok(());
        };
        let end = at.as_duration().as_nanos();
        for &bone in selected {
            let track = &self.tracks[bone.index()];
            let Some(r) = track.window.analyze(step, bone, motion, at) else {
                continue;
            };
            write!(
                out,
                "{bone:?}\t{motion:?}\t{retry}\t{}\t{begin}\t{end}\t{:?}\t{}",
                self.start, r.issue, r.reason
            )?;
            for v in [
                r.correction_deg,
                r.purity,
                r.twist_deg,
                r.closure_deg,
                r.rest_rms_deg,
            ] {
                match v {
                    Some(v) => write!(out, "\t{v:.4}")?,
                    None => write!(out, "\t-")?,
                }
            }
            writeln!(out, "\t{}", track.gaps)?;
        }
        Ok(())
    }
}

#[derive(Default)]
pub(super) struct Report {
    pub algorithm: StepMountingAlgorithm,
    pub terminal: Option<Status>,
    live: Vec<(u64, Cue)>,
    free: Vec<(u64, Cue)>,
    action: Option<Action>,
    rows: Vec<u8>,
    missing_actions: usize,
    gaps: usize,
}

impl Report {
    pub(super) fn free(&mut self, ns: u64, status: Status, p: StepProgress) {
        let cue = Cue {
            status,
            motion: p.motion,
            retry: p.retry,
            prepare: p.prepare_seconds,
        };
        if self.free.last().is_none_or(|&(_, prev)| prev != cue) {
            self.free.push((ns, cue));
        }
    }

    pub(super) fn observe(&mut self, bone: Bone, at: MonoTime, q: Rotation<BoneSpace, WorldSpace>) {
        if let Some(action) = &mut self.action {
            action.tracks[bone.index()].window.observe(at, q);
        }
    }

    pub(super) fn gap(&mut self, bone: Bone) {
        self.gaps += 1;
        if let Some(action) = &mut self.action {
            let track = &mut action.tracks[bone.index()];
            track.gaps += 1;
            track.window.gap();
        }
    }

    pub(super) fn live(
        &mut self,
        ns: u64,
        fields: [&str; 4],
        step: &StepMounting,
        selected: &[Bone],
    ) -> Result<()> {
        let cue = Cue::parse(fields)?;
        let prev = self.live.last().map(|&(_, cue)| cue);
        if prev == Some(cue) {
            return Ok(());
        }
        self.live.push((ns, cue));
        let at = MonoTime::from_elapsed(Duration::from_nanos(ns));
        let old = prev.and_then(Cue::action);
        if old != cue.action() {
            if let (Some(key), Some(action)) = (old, &self.action) {
                self.missing_actions += usize::from(action.begin.is_none());
                action.finish(&mut self.rows, step, selected, key, at)?;
            }
            self.action = None;
            if cue.action().is_some() && self.algorithm == StepMountingAlgorithm::Enhanced {
                self.action = Some(Action {
                    start: ns,
                    begin: None,
                    tracks: std::array::from_fn(|_| Track::default()),
                });
            }
        }
        if cue.prepare == 0
            && let Some(action) = &mut self.action
            && action.begin.is_none()
        {
            action.begin = Some(ns);
            for bone in selected {
                action.tracks[bone.index()].window.begin_action(at);
            }
        }
        Ok(())
    }

    fn coverage(&self, incomplete: Option<&'static str>) -> Option<&'static str> {
        if incomplete.is_some() {
            return incomplete;
        }
        match self.algorithm {
            StepMountingAlgorithm::Quick => return Some("QuickOnly"),
            StepMountingAlgorithm::Classic => return Some("ClassicOnly"),
            StepMountingAlgorithm::Enhanced => {}
        }
        let Some((_, last)) = self.live.last() else {
            return Some("MissingLive");
        };
        if batch::active(last.status) || Some(last.status) != self.terminal {
            return Some("MissingLiveTerminal");
        }
        self.rows.is_empty().then_some("NoDirectedWindows")
    }

    fn compare(&self, mut out: impl Write) -> Result<()> {
        let mut first = None;
        writeln!(
            out,
            "#transition\tindex\tdifference\tlive_ns\tlive_prompt\tfree_ns\tfree_prompt"
        )?;
        for i in 0..self.live.len().max(self.free.len()) {
            let live = self.live.get(i);
            let free = self.free.get(i);
            let difference = match (live, free) {
                (None, _) => "missing_live",
                (_, None) => "missing_free",
                (Some((_, a)), Some((_, b))) if a != b => "prompt",
                _ if live != free => "time",
                _ => "same",
            };
            if difference != "same" {
                first.get_or_insert((i, difference));
            }
            write!(out, "#transition\t{i}\t{difference}")?;
            for event in [live, free] {
                if let Some((ns, cue)) = event {
                    write!(
                        out,
                        "\t{ns}\t{:?}/{:?}/{}/{}",
                        cue.status, cue.motion, cue.retry, cue.prepare
                    )?;
                } else {
                    write!(out, "\t-\t-")?;
                }
            }
            writeln!(out)?;
        }
        match first {
            Some((i, reason)) => writeln!(out, "#first_divergence\t{i}\t{reason}")?,
            None => writeln!(out, "#first_divergence\tnone")?,
        }
        for (source, other, missing) in [
            (&self.free, &self.live, "live"),
            (&self.live, &self.free, "free"),
        ] {
            for &(ns, cue) in source {
                if let Some((motion, retry)) = cue.action()
                    && cue.prepare == 0
                    && !other.iter().any(|&(_, c)| c == cue)
                {
                    writeln!(out, "#missing_{missing}_action\t{motion:?}\t{retry}\t{ns}")?;
                }
            }
        }
        Ok(())
    }
}

pub(super) fn run(input: impl BufRead, mut out: impl Write) -> Result<()> {
    let mut report = Report::default();
    let outcome = simulate(
        input,
        io::sink(),
        Some(StepMountingAlgorithm::Enhanced),
        Variation::Baseline,
        Some(&mut report),
    )?;
    let status = outcome.step.status();
    writeln!(out, "#recorded_algorithm\t{:?}", report.algorithm)?;
    match report.terminal {
        Some(Status::None) => writeln!(out, "#live_terminal\tCanceled")?,
        Some(live) => writeln!(out, "#live_terminal\t{live:?}")?,
        None => writeln!(out, "#live_terminal\tMissingEnd")?,
    }
    if batch::active(status) {
        writeln!(out, "#free_terminal\tIncomplete:{status:?}")?;
    } else {
        writeln!(out, "#free_terminal\t{status:?}")?;
    }
    let skipped = report.coverage(outcome.incomplete);
    writeln!(
        out,
        "#coverage\t{}\n#gaps\t{}\n#missing_action_start\t{}",
        skipped.unwrap_or("RecordedWindows"),
        report.gaps,
        report.missing_actions
    )?;
    report.compare(&mut out)?;
    writeln!(
        out,
        "bone\tmotion\tretry\tlive_start_ns\taction_start_ns\tlive_end_ns\tissue\treason\tcandidate_deg\tpurity\ttwist_deg\tclosure_deg\trest_rms_deg\tgaps"
    )?;
    if skipped.is_none() {
        out.write_all(&report.rows)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fmt::Write as _;

    const START: &str = "step-v1\t0\tEnhanced\t1\tLeftUpperLeg\tLeftFoot\n\
        live\t0\tWaitingForMovement\tStand\t0\t0\n";
    const HEAD: &str = "head\t0\t0\t1.7\t0\t0\t0\t0\t1\n\
        head\t150000000\t0\t1.7\t0\t0\t0\t0\t1\n\
        head\t300000000\t0\t1.7\t0\t0\t0\t0\t1\n";
    const END: &str = "live\t2500000000\tPartial\tBend\t1\t0\nend\tcomplete\tPartial\n";

    fn report(data: &str) -> String {
        let mut out = Vec::new();
        run(data.as_bytes(), &mut out).unwrap();
        String::from_utf8(out).unwrap()
    }

    #[test]
    fn live_retry_uses_original_boundaries_even_when_free_never_prompts() {
        let mut data = format!("{START}{HEAD}live\t300000000\tNeedMoreMovement\tBend\t0\t1\n");
        for i in 0..=100 {
            let ns = 300_000_000_u64 + 20_000_000 * i;
            let angle = (1.0 - ((i as f32 - 55.0) / 25.0).abs()).max(0.0) * 0.3;
            writeln!(
                data,
                "pose\t{ns}\tLeftUpperLeg\t{}\t0\t0\t{}",
                angle.sin(),
                angle.cos()
            )
            .unwrap();
            if i == 25 || i == 65 {
                writeln!(data, "live\t{ns}\tNeedMoreMovement\tBend\t0\t0").unwrap();
            }
        }
        data.push_str(
            "live\t2300000000\tNeedMoreMovement\tBend\t1\t0\n\
            gap\t2400000000\tLeftUpperLeg\tSource\n",
        );
        data.push_str(END);
        let output = report(&data);
        assert!(output.contains("#first_divergence\t1\tprompt"), "{output}");
        assert!(
            output
                .contains("#live_terminal\tPartial\n#free_terminal\tIncomplete:WaitingForMovement"),
            "{output}"
        );
        let mut rows = output.lines().filter(|line| line.starts_with("Left"));
        let first = rows.next().unwrap();
        assert!(
            first.starts_with("LeftUpperLeg\tBend\t0\t300000000\t800000000\t2300000000\tReady\t"),
            "{output}"
        );
        assert!(
            first
                .split('\t')
                .nth(8)
                .unwrap()
                .parse::<f32>()
                .unwrap()
                .abs()
                < 0.01
        );
        assert_eq!(
            rows.next(),
            Some(
                "LeftUpperLeg\tBend\t1\t2300000000\t2300000000\t2500000000\tGap\ttracker_gap\t-\t-\t-\t-\t-\t1"
            )
        );
        assert!(rows.next().is_none());
    }

    #[test]
    fn retiming_and_missing_reference_are_not_a_changed_prompt_or_zero_angle() {
        let admitted = HEAD.replace("head\t300000000", "raw\t310000000\tHead\t300000000\t300000000\t0\t0\t0\t1\t0\t1.7\t0\t\t\t\nhead\t300000000");
        let output = report(&format!(
            "{START}{admitted}live\t310000000\tWaitingForMovement\tStep\t0\t0\n{END}"
        ));
        assert!(
            output.contains("#first_divergence\t2\tmissing_free"),
            "{output}"
        );
        let output = report(&format!(
            "{START}{HEAD}live\t310000000\tWaitingForMovement\tStep\t0\t0\n{END}"
        ));
        assert!(output.contains("#first_divergence\t1\ttime"), "{output}");
        let output = report(&format!(
            "{START}live\t100\tNeedMoreMovement\tBend\t1\t0\n{END}"
        ));
        assert!(
            output.contains("Missing\tno_head_reference\t-\t-\t-\t-\t-\t0"),
            "{output}"
        );
        assert!(output.contains("#first_divergence\t1\tmissing_free"));
    }

    #[test]
    fn skipped_recordings_do_not_publish_window_results() {
        let data = format!("{START}live\t100\tNeedMoreMovement\tBend\t1\t0\n{END}");
        for (input, reason) in [
            (data.replace("Enhanced", "Quick"), "QuickOnly"),
            (
                data.replace("complete\tPartial", "complete\tNone"),
                "Canceled",
            ),
            (data.replace("complete", "truncated"), "Truncated"),
            (
                data.split("end\tcomplete").next().unwrap().to_owned(),
                "MissingEnd",
            ),
            (format!("{START}{END}"), "NoDirectedWindows"),
        ] {
            let output = report(&input);
            assert!(
                output.contains(&format!("#coverage\t{reason}\n")),
                "{output}"
            );
            assert!(output.ends_with("\trest_rms_deg\tgaps\n"), "{output}");
        }
    }
}
