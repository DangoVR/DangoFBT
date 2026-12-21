use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use dangofbt_domain::{
    FallbackFrameMeta, GameSupport, GameWrist, PoseFrame, SkeletonProportions, TrackerKey,
};
use dangofbt_engine::{EngineEffect, EngineSink, TrackerImuSample};
use dangofbt_state::ResetFeedbackKind;

use super::*;

#[derive(Debug, Default)]
struct Offline {
    pose: Option<PoseFrame>,
    game_inputs: ([Option<GameWrist>; 2], [GameSupport; 2]),
    batch_poses: Option<Vec<PoseFrame>>,
    imu: BTreeMap<TrackerKey, TrackerImuSample>,
    observations: Vec<Observation>,
    bvh: Vec<bool>,
    mismatch: Option<MonoTime>,
}

impl Offline {
    fn from_checkpoint(core: &TrackingCore) -> Self {
        Self {
            pose: core.recording_pose(),
            game_inputs: core.recording_game_inputs(),
            ..Self::default()
        }
    }
}

impl EngineSink for Offline {
    fn on_pose_solved_with_fallback(&mut self, frame: &PoseFrame, meta: &FallbackFrameMeta) {
        if self.batch_poses.is_none() {
            self.game_inputs = (meta.game_wrists, meta.game_support);
        }
        self.on_pose_solved(frame);
    }

    fn on_pose_solved(&mut self, frame: &PoseFrame) {
        if let Some(poses) = &mut self.batch_poses {
            poses.push(*frame);
        } else {
            self.pose = Some(*frame);
        }
        self.observations
            .push(Observation::Solved(frame.solved_at.0));
    }

    fn on_tracker_imu(&mut self, sample: TrackerImuSample) {
        self.imu.insert(sample.key, sample);
    }

    fn on_reset(&mut self, at: MonoTime, kind: ResetFeedbackKind) {
        self.observations.push(Observation::reset(at, kind));
    }

    fn on_effect(&mut self, effect: EngineEffect) {
        if let Some(observation) = Observation::effect(&effect) {
            self.observations.push(observation);
        }
    }

    fn on_bvh_start(&mut self, _: &Path, _: SkeletonProportions) -> Result<(), &'static str> {
        let ok = self.bvh.pop().unwrap_or(false);
        self.observations.push(Observation::BvhStart(ok));
        if ok {
            Ok(())
        } else {
            Err("failed to open BVH output file")
        }
    }
}

fn restore(file: &mut File, cp: &Checkpoint) -> io::Result<Box<TrackingCore>> {
    file.seek(SeekFrom::Start(cp.offset))?;
    let core: Box<TrackingCore> = read(file, CHECKPOINT)?;
    core.validate_recording().map_err(invalid)?;
    if core.recording_origin() > cp.at {
        return Err(invalid("Checkpoint is ahead of recording time"));
    }
    Ok(core)
}

/// Offline solver. All side effects terminate in a comparison sink, including device jobs and saves.
#[derive(Debug)]
pub struct TakePlayer {
    path: PathBuf,
    file: File,
    header: Header,
    index: Index,
    incomplete: bool,
    position: u64,
    core: Box<TrackingCore>,
    sink: Offline,
    bytes: Vec<u8>,
    cursor: usize,
    pending: Option<Record>,
    eof: bool,
}

impl TakePlayer {
    pub fn open(path: &Path) -> io::Result<Self> {
        let mut player = Self::load(path)?;
        player.advance_to(player.header.origin, |_, _| Ok(()))?;
        Ok(player)
    }

    /// Visits new solves in recording order, with their original timestamps.
    /// A batch whose outcomes differ from the recording fails before delivery.
    pub fn visit_poses(
        path: &Path,
        mut visit: impl FnMut(&PoseFrame) -> io::Result<()>,
    ) -> io::Result<()> {
        let mut player = Self::load(path)?;
        player.sink.batch_poses = Some(Vec::new());
        player.advance_to(player.index.end, |player, _| {
            if let Some(at) = player.sink.mismatch {
                return Err(invalid(format_args!(
                    "Recorded outcomes differ at {} ms",
                    elapsed_ms(at, player.header.origin)
                )));
            }
            let poses = player.sink.batch_poses.as_mut().unwrap();
            for frame in poses.iter() {
                if frame.solved_at.0 >= player.header.origin {
                    visit(frame)?;
                }
            }
            poses.clear();
            Ok(())
        })
    }

    fn load(path: &Path) -> io::Result<Self> {
        let mut file = File::open(path)?;
        let mut magic = [0; 8];
        file.read_exact(&mut magic)?;
        if &magic != MAGIC {
            return Err(invalid("Unsupported DangoFBT recording format or version"));
        }
        let header: Header = read(&mut file, HEADER)?;
        if header.active_tick != dangofbt_engine::ACTIVE_TICK
            || header.idle_tick != dangofbt_engine::IDLE_TICK
        {
            return Err(invalid("Incompatible solver clock"));
        }
        let (index, incomplete) = read_index(&mut file, header.origin)?;
        let end = header.clip_end.unwrap_or(index.end);
        if end < index.end {
            return Err(invalid("Excerpt exceeds selected interval"));
        }
        if header
            .recorded_at_ms
            .saturating_add(elapsed_ms(end, header.origin))
            > MAX_UNIX_MS
        {
            return Err(invalid("Recording date out of range"));
        }
        let core = restore(&mut file, &index.checkpoints[0])?;
        let sink = Offline::from_checkpoint(&core);
        Ok(Self {
            path: path.to_owned(),
            file,
            header,
            index,
            incomplete,
            position: 0,
            core,
            sink,
            bytes: Vec::new(),
            cursor: 0,
            pending: None,
            eof: false,
        })
    }

    pub fn duration_ms(&self) -> u64 {
        let end = if self.incomplete {
            self.index.end
        } else {
            self.header.clip_end.unwrap_or(self.index.end)
        };
        elapsed_ms(end, self.header.origin)
    }
    pub fn position_ms(&self) -> u64 {
        self.position
    }
    /// Unix milliseconds at an offset within this take.
    pub fn recording_time_ms(&self, offset_ms: u64) -> u64 {
        self.header.recorded_at_ms + offset_ms
    }
    pub fn build(&self) -> &str {
        &self.header.build
    }
    pub fn platform(&self) -> &str {
        &self.header.platform
    }
    pub fn incomplete(&self) -> bool {
        self.incomplete
    }
    pub fn tracker_count(&self) -> usize {
        self.core.project_overview().trackers.len()
    }
    pub fn events(&self) -> &[Marker] {
        &self.index.events
    }
    pub fn pose(&self) -> Option<&PoseFrame> {
        self.sink.pose.as_ref()
    }

    /// Independent controller targets and physical support paired with `pose()`.
    pub fn game_inputs(&self) -> ([Option<GameWrist>; 2], [GameSupport; 2]) {
        self.sink.game_inputs
    }

    pub fn diagnostics(&self) -> String {
        let mut result = self.core.recording_diagnostics();
        if let Some(at) = self.sink.mismatch {
            let _ = write!(
                result,
                "\nRecorded outcomes differ at {} ms",
                elapsed_ms(at, self.header.origin)
            );
        }
        for (key, sample) in &self.sink.imu {
            let _ = write!(
                result,
                "\n{:?} @ {:?} raw ° {:.2?} → {:.2?} · m/s² {:.2?}",
                key,
                sample.captured_at.0.as_duration(),
                sample.raw_rotation_deg,
                sample.adjusted_rotation_deg,
                sample.raw_accel_mps2
            );
        }
        result
    }

    fn time(&self, ms: u64) -> MonoTime {
        let end = self.header.clip_end.unwrap_or(self.index.end);
        MonoTime::from_elapsed(
            self.header
                .origin
                .as_duration()
                .saturating_add(Duration::from_millis(ms)),
        )
        .min(end)
    }

    pub fn seek(&mut self, ms: u64) -> io::Result<()> {
        let ms = ms.min(self.duration_ms());
        let target = self.time(ms);
        let nearest = self.index.checkpoints.partition_point(|cp| cp.at <= target) - 1;
        let cp = &self.index.checkpoints[nearest];
        if ms < self.position || cp.at > self.time(self.position) && ms - self.position > 1000 {
            self.core = restore(&mut self.file, cp)?;
            self.sink = Offline::from_checkpoint(&self.core);
            self.bytes.clear();
            self.cursor = 0;
            self.pending = None;
            self.eof = false;
        }
        self.advance_to(target, |_, _| Ok(()))?;
        self.position = ms;
        Ok(())
    }

    pub fn step(&mut self, forward: bool) -> io::Result<()> {
        let frames = &self.index.frames;
        let ms = if forward {
            frames
                .get(frames.partition_point(|&t| t <= self.position))
                .copied()
                .unwrap_or(self.duration_ms())
        } else {
            frames[..frames.partition_point(|&t| t < self.position)]
                .last()
                .copied()
                .unwrap_or(0)
        };
        self.seek(ms)
    }

    fn next(&mut self) -> io::Result<Option<Record>> {
        if self.eof {
            return Ok(None);
        }
        if let Some(record) = self.pending.take() {
            return Ok(Some(record));
        }
        while self.cursor == self.bytes.len() {
            match read_block(&mut self.file) {
                Ok((EVENTS, data)) => {
                    self.bytes = data;
                    self.cursor = 0;
                }
                Ok((CHECKPOINT, _)) => continue,
                Ok((INDEX, _)) => {
                    self.eof = true;
                    return Ok(None);
                }
                Ok(_) => return Err(invalid("Invalid recording block order")),
                Err(err) if self.incomplete && err.kind() == io::ErrorKind::UnexpectedEof => {
                    return Ok(None);
                }
                Err(err) => return Err(err),
            }
        }
        let (record, used) =
            bincode::decode_from_slice(&self.bytes[self.cursor..], CODEC).map_err(invalid)?;
        self.cursor += used;
        Ok(Some(record))
    }

    fn advance_to(
        &mut self,
        target: MonoTime,
        mut after_batch: impl FnMut(&mut Self, &mut Record) -> io::Result<()>,
    ) -> io::Result<()> {
        while let Some(mut record) = self.next()? {
            let batch = &record.batch;
            let at = batch.horizon;
            let last = self.core.recording_horizon();
            if at > self.index.end || last.is_some_and(|prev| at < prev) {
                return Err(invalid("Non-monotonic recording horizon"));
            }
            if at > target {
                self.pending = Some(record);
                return Ok(());
            }
            let mut stamp = self.core.recording_stamp();
            for event in &batch.events {
                if event.stamp.at > at
                    || last.is_some_and(|prev| event.stamp.at <= prev)
                    || stamp.is_some_and(|prev| event.stamp <= prev || event.stamp.seq <= prev.seq)
                {
                    return Err(invalid("Unordered event or event outside its sealed batch"));
                }
                stamp = Some(event.stamp);
            }
            self.sink.observations.clear();
            self.sink.bvh.clear();
            self.sink.bvh.extend(
                record
                    .observed
                    .iter()
                    .rev()
                    .filter_map(Observation::bvh_outcome),
            );
            self.core.advance(batch.as_advance(), &mut self.sink);
            while self.core.take_step_recording().is_some() {}
            if self.sink.observations != record.observed {
                self.sink.mismatch.get_or_insert(at);
            }
            after_batch(self, &mut record)?;
        }
        if self.core.recording_origin().max(self.header.origin) < self.index.end {
            return Err(invalid("Recording ended before its last sealed batch"));
        }
        Ok(())
    }

    /// Rebase display time only. Deadlines, admission stamps and the absolute grid stay unchanged.
    pub fn excerpt(&self, path: &Path, start_ms: u64, end_ms: u64) -> io::Result<()> {
        if start_ms >= end_ms || end_ms > self.duration_ms() {
            return Err(invalid("Select an interval within the recording"));
        }
        let mut source = Self::open(&self.path)?;
        source.seek(start_ms)?;
        let start = source.time(start_ms);
        let end = source.time(end_ms);
        let header = Header {
            origin: start,
            recorded_at_ms: source.recording_time_ms(start_ms),
            build: self.header.build.clone(),
            platform: self.header.platform.clone(),
            active_tick: self.header.active_tick,
            idle_tick: self.header.idle_tick,
            clip_end: Some(end),
        };
        let mut writer = TakeWriter::begin(
            File::create_new(path)?,
            source.core.recording_checkpoint(),
            header,
        )?;
        source.advance_to(end, |source, record| {
            writer.write(record)?;
            if record
                .batch
                .horizon
                .checked_since(writer.index.checkpoints.last().unwrap().at)
                .is_some_and(|dt| dt >= Duration::from_secs(15))
            {
                writer.checkpoint(source.core.recording_checkpoint())?;
            }
            Ok(())
        })?;
        writer.finish()
    }
}
